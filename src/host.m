// AppKit host. The only input events observed are mouse and wheel events.
// All event handling, scheduling and Core Animation updates run on the main thread.
#include "host.h"
#ifdef INK_PROBE
#include <libproc.h>
#include <sys/resource.h>
#include <unistd.h>
#endif
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#include "../assets/menu-icon.inc"

@interface InkOverlay : NSPanel
@end
@implementation InkOverlay
- (BOOL)canBecomeKeyWindow {
    return NO;
}
- (BOOL)canBecomeMainWindow {
    return NO;
}
- (NSRect)constrainFrameRect:(NSRect)frame toScreen:(NSScreen *)screen {
    // The Rust bounds calculation already protects the menu bar and Dock.
    return frame;
}
@end

static const NSEventMask MouseMask =
    NSEventMaskMouseMoved | NSEventMaskLeftMouseDown | NSEventMaskLeftMouseUp |
    NSEventMaskRightMouseDown | NSEventMaskRightMouseUp | NSEventMaskOtherMouseDown |
    NSEventMaskOtherMouseUp | NSEventMaskLeftMouseDragged | NSEventMaskRightMouseDragged |
    NSEventMaskOtherMouseDragged | NSEventMaskScrollWheel;
static double clockNow(void) { return CACurrentMediaTime(); }

// The provider must outlive the Rust LRU entry. An owned immutable copy also
// lets Core Animation retain the previous frame until the commit completes.
static CGImageRef copySprite(void *pet, uint32_t sprite, uint32_t side) {
    const uint8_t *data = ink_image(pet, sprite, side);
    CFDataRef pixels = CFDataCreate(NULL, data, side * side * 4);
    CGDataProviderRef source = CGDataProviderCreateWithCFData(pixels);
    CGColorSpaceRef rgb = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGImageRef image = CGImageCreate(side, side, 8, 32, side * 4, rgb,
                                     kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little,
                                     source, NULL, true, kCGRenderingIntentDefault);
    CFRelease(rgb);
    CFRelease(source);
    CFRelease(pixels);
    return image;
}

@interface InkHost : NSObject <NSApplicationDelegate, NSMenuDelegate> {
  @public
    void *_pet;
    InkOverlay *_window;
    CALayer *_layer;
    NSStatusItem *_status;
    NSMenu *_menu;
    id _global, _local, _motion;
    BOOL _reconcilePending;
    NSRect _workArea;
    double _areaExpires;
    NSTimer *_timer;
    double _due, _lastInput, _lastScroll;
    NSScreen *_display;
    uint32_t _size, _flags, _lastPixelSide, _lastSprite;
    BOOL _dragging, _menuOpen, _asleep, _excluded, _preview, _blockedBySpace;
    NSString *_activeApp, *_activeName;
    NSMutableSet<NSString *> *_exclusions;
    NSUInteger _ticks, _moves, _images, _events, _hidden, _shown;
#ifdef INK_PROBE
    id _bench;
    BOOL _runningTrace, _offscreen;
    double _soakStart, _soakDuration;
    NSUInteger _soakFrames, _soakErrors;
#endif
}
- (void)setupMenu;
- (void)refreshIcon;
- (void)openMenu;
- (void)tick:(uint32_t)command event:(NSEvent *)event;
- (void)present:(InkOutput)o screen:(NSScreen *)screen;
- (void)schedule:(uint32_t)ms;
- (void)hide;
- (void)listen:(BOOL)on;
- (void)frontAppChanged:(NSNotification *)notification;
- (void)refreshEnvironment:(NSNotification *)notification;
#ifdef INK_PROBE
- (BOOL)beginProbe;
- (void)startSoak;
- (void)reportInput:(InkInput)i result:(InkOutput)o event:(NSEvent *)e;
#endif
@end

@implementation InkHost
#include "menu.inc"

- (void)applicationDidFinishLaunching:(NSNotification *)note {
    NSUserDefaults *defaults = NSUserDefaults.standardUserDefaults;
    [defaults registerDefaults:@{@"size" : @1, @"playful" : @NO, @"excludedApps" : @[]}];
    _size = (uint32_t)MIN(MAX([defaults integerForKey:@"size"], 0), 2);
    _flags = [defaults boolForKey:@"playful"] ? Playful : 0;
    _exclusions = [NSMutableSet setWithArray:[defaults stringArrayForKey:@"excludedApps"] ?: @[]];
    _window = [[InkOverlay alloc]
        initWithContentRect:NSMakeRect(0, 0, 76, 76)
                  styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
                    backing:NSBackingStoreBuffered
                      defer:NO];
    _window.colorSpace = NSColorSpace.sRGBColorSpace;
    _window.opaque = NO;
    _window.backgroundColor = NSColor.clearColor;
    _window.hasShadow = NO;
    _window.ignoresMouseEvents = YES;
    _window.hidesOnDeactivate = NO;
    _window.animationBehavior = NSWindowAnimationBehaviorNone;
    _window.level = NSFloatingWindowLevel + 1;
    _window.collectionBehavior =
        NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenNone |
        NSWindowCollectionBehaviorIgnoresCycle | NSWindowCollectionBehaviorTransient;
    _window.contentView.layer = [CALayer layer];
    _window.contentView.wantsLayer = YES;
    _layer = [CALayer layer];
    _layer.opaque = NO;
    _layer.minificationFilter = kCAFilterTrilinear;
    [_window.contentView.layer addSublayer:_layer];
#ifdef INK_PROBE
    // This opt-in test exercises the actual host and atlas off screen. It
    // never creates a status item or registers for real pointer input.
    if (getenv("INK_PROBE") && strcmp(getenv("INK_PROBE"), "soak") == 0) {
        _offscreen = YES;
        [self startSoak];
        return;
    }
#endif
    [self setupMenu];
#ifdef INK_PROBE
    if ([self beginProbe])
        return;
#endif
    NSNotificationCenter *wc = NSWorkspace.sharedWorkspace.notificationCenter;
    [wc addObserver:self
           selector:@selector(frontAppChanged:)
               name:NSWorkspaceDidActivateApplicationNotification
             object:nil];
    [wc addObserver:self
           selector:@selector(refreshEnvironment:)
               name:NSWorkspaceActiveSpaceDidChangeNotification
             object:nil];
    [wc addObserver:self
           selector:@selector(suspend:)
               name:NSWorkspaceScreensDidSleepNotification
             object:nil];
    [wc addObserver:self
           selector:@selector(suspend:)
               name:NSWorkspaceSessionDidResignActiveNotification
             object:nil];
    [wc addObserver:self
           selector:@selector(resume:)
               name:NSWorkspaceScreensDidWakeNotification
             object:nil];
    [wc addObserver:self
           selector:@selector(resume:)
               name:NSWorkspaceSessionDidBecomeActiveNotification
             object:nil];
    [NSNotificationCenter.defaultCenter addObserver:self
                                           selector:@selector(refreshEnvironment:)
                                               name:NSApplicationDidChangeScreenParametersNotification
                                             object:nil];
    [self frontAppChanged:nil];
    [self listen:YES];
    [self tick:0 event:nil];
}
- (void)applicationWillTerminate:(NSNotification *)note {
    [self listen:NO];
    [self hide];
    [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:self];
    [NSNotificationCenter.defaultCenter removeObserver:self];
    if (_status)
        [NSStatusBar.systemStatusBar removeStatusItem:_status];
}
- (BOOL)applicationShouldHandleReopen:(NSApplication *)sender hasVisibleWindows:(BOOL)visible {
    [self openMenu];
    return NO;
}
- (void)listen:(BOOL)on {
    if (!on || _blockedBySpace) {
        if (_motion)
            [NSEvent removeMonitor:_motion];
        _motion = nil;
        if (_global)
            [NSEvent removeMonitor:_global];
        if (_local)
            [NSEvent removeMonitor:_local];
        _dragging = NO;
        _global = nil;
        _local = nil;
        [self schedule:0];
    } else if (!_global && !_local && !_asleep && !(_flags & Paused) && !_excluded) {
        __weak InkHost *weakSelf = self;
        _global = [NSEvent addGlobalMonitorForEventsMatchingMask:(MouseMask & ~NSEventMaskMouseMoved)
                                                         handler:^(NSEvent *e) {
                                                             [weakSelf observeMouse:e];
                                                         }];
        _local = [NSEvent addLocalMonitorForEventsMatchingMask:MouseMask
                                                       handler:^NSEvent *(NSEvent *e) {
                                                           [weakSelf observeMouse:e];
                                                           return e;
                                                       }];
        [self reconcileMotion];
    }
}
// While the animation clock is running it already samples the actual cursor
// position. Temporarily unsubscribe from the unbounded raw motion stream.
// Button, drag and wheel edges remain connected. At rest the event wakes us
// immediately, without a repeating timer.
- (void)reconcileMotion {
    BOOL want = _global != nil && (!_timer || _due - clockNow() > 0.033);
    if (want && !_motion) {
        __weak InkHost *weakSelf = self;
        _motion = [NSEvent addGlobalMonitorForEventsMatchingMask:NSEventMaskMouseMoved
                                                         handler:^(NSEvent *e) {
                                                             [weakSelf observeMouse:e];
                                                         }];
    } else if (!want && _motion) {
        [NSEvent removeMonitor:_motion];
        _motion = nil;
    }
}
- (void)updateWakeForDelay:(uint32_t)ms {
    if (!_global || _reconcilePending || ((_motion != nil) == (ms == 0 || ms > 33)))
        return;
    // Do not remove a monitor from inside its own callback.
    _reconcilePending = YES;
    dispatch_async(dispatch_get_main_queue(), ^{
        self->_reconcilePending = NO;
        [self reconcileMotion];
    });
}
- (void)observeMouse:(NSEvent *)event {
#ifdef INK_PROBE
    if (_bench) {
        _events++;
        return;
    } // Controlled motion comes from the internal trajectory.
#endif
    if (_menuOpen || _asleep || (_flags & Paused) || _excluded || _blockedBySpace)
        return;
    _events++;
    BOOL dragging = event.type == NSEventTypeLeftMouseDragged ||
                    event.type == NSEventTypeRightMouseDragged ||
                    event.type == NSEventTypeOtherMouseDragged;
    // Hide immediately on the first drag. A held mouse requires no more
    // sampling until the button edge. Never discard button up/down.
    if (dragging && _dragging)
        return;
    _dragging = dragging;
    if (event.type == NSEventTypeScrollWheel) {
        double t = clockNow();
        // A momentum edge cancels any pending short-wheel reaction, even
        // when it falls inside the throttling window.
        if (!(event.momentumPhase & NSEventPhaseBegan) && t - _lastScroll < 0.023)
            return;
        _lastScroll = t;
    }
    if (event.type == NSEventTypeMouseMoved) {
        double age = clockNow() - _lastInput;
        if (age < 1. / 60.) {
            [self schedule:(uint32_t)ceil(1000. * (1. / 60. - age))];
            return;
        }
    }
    [self tick:0 event:event];
}
- (void)schedule:(uint32_t)ms {
    if (!ms) {
        [_timer invalidate];
        _timer = nil;
        _due = 0;
        [self updateWakeForDelay:0];
        return;
    }
    double now = clockNow();
    double due = now + ms / 1000.;
    if (_timer && _due <= due + 0.0004)
        return;
    _due = due;
    [self updateWakeForDelay:ms];
    if (_timer) {
        _timer.fireDate = [NSDate dateWithTimeIntervalSinceNow:ms / 1000.];
        return;
    }
    _timer = [NSTimer timerWithTimeInterval:ms / 1000.
                                     target:self
                                   selector:@selector(fire:)
                                   userInfo:nil
                                    repeats:NO];
    [NSRunLoop.mainRunLoop addTimer:_timer forMode:NSRunLoopCommonModes];
}
- (void)fire:(NSTimer *)timer {
    _timer = nil;
    _due = 0;
    [self tick:0 event:nil];
}
- (void)hide {
    if (_window.visible) {
        [_window orderOut:nil];
        _hidden++;
    }
}
- (void)suspend:(NSNotification *)note {
    _asleep = YES;
    [self listen:NO];
    [self hide];
    [self tick:Cancel event:nil];
}
- (void)resume:(NSNotification *)note {
    _asleep = NO;
    [self frontAppChanged:nil];
    [self listen:YES];
}
- (void)refreshEnvironment:(NSNotification *)note {
    _display = nil;
    _dragging = NO;
    BOOL wasBlocked = _blockedBySpace;
    _blockedBySpace =
        (NSApp.currentSystemPresentationOptions & NSApplicationPresentationFullScreen) != 0;
    if (note) {
        [self hide];
        [self schedule:0];
        InkInput stop = {.flags = Inhibited, .scale = 1, .right = 1000, .bottom = 1000};
        InkOutput ignored;
        ink_tick(_pet, &stop, &ignored);
        _preview = NO;
    }
    // App and Space notifications keep working even with no mouse monitors.
    if (wasBlocked != _blockedBySpace)
        [self listen:!_blockedBySpace];
}
- (void)frontAppChanged:(NSNotification *)notification {
    NSRunningApplication *app = NSWorkspace.sharedWorkspace.frontmostApplication;
    if (app.processIdentifier != NSRunningApplication.currentApplication.processIdentifier) {
        _activeApp = app.bundleIdentifier;
        _activeName = app.localizedName;
    }
    _excluded = _activeApp && [_exclusions containsObject:_activeApp];
    [self refreshEnvironment:notification];
    [self listen:!_excluded];
}
- (void)tick:(uint32_t)command event:(NSEvent *)event {
    if (_menuOpen)
        return;
    NSPoint p = NSEvent.mouseLocation;
    if (!_display || !NSPointInRect(p, _display.frame)) {
        _areaExpires = 0.;
        _display = nil;
        for (NSScreen *s in NSScreen.screens) {
            if (NSPointInRect(p, s.frame)) {
                _display = s;
                break;
            }
        }
    }
    NSScreen *screen = _display ?: NSScreen.mainScreen;
    if (!screen) {
        [self hide];
        [self schedule:0];
        return;
    }
    double instant = clockNow();
    if (instant >= _areaExpires) {
        _workArea = screen.visibleFrame;
        _areaExpires = instant + 0.4;
    }
    NSRect v = _workArea;
    uint32_t flags = _flags;
    if (_blockedBySpace || _asleep || _excluded ||
        (!NSPointInRect(p, v) && !_preview && command != Preview))
        flags |= Inhibited;
    uint32_t buttons = (uint32_t)(NSEvent.pressedMouseButtons & 7);
    double scroll = 0;
    if (event) {
        if (event.type == NSEventTypeLeftMouseDragged || event.type == NSEventTypeRightMouseDragged ||
            event.type == NSEventTypeOtherMouseDragged)
            flags |= Dragging;
        // Preserve down/up edges even for a very fast click between two ticks.
        switch (event.type) {
        case NSEventTypeLeftMouseDown:
        case NSEventTypeLeftMouseDragged:
            buttons |= 1;
            break;
        case NSEventTypeLeftMouseUp:
            buttons &= ~1u;
            break;
        case NSEventTypeRightMouseDown:
        case NSEventTypeRightMouseDragged:
            buttons |= 2;
            break;
        case NSEventTypeRightMouseUp:
            buttons &= ~2u;
            break;
        case NSEventTypeOtherMouseDown:
        case NSEventTypeOtherMouseDragged:
            if (event.buttonNumber == 2)
                buttons |= 4;
            break;
        case NSEventTypeOtherMouseUp:
            if (event.buttonNumber == 2)
                buttons &= ~4u;
            break;
        case NSEventTypeScrollWheel:
            if (event.momentumPhase != NSEventPhaseNone)
                flags |= Momentum;
            scroll = fabs(event.scrollingDeltaY) > fabs(event.scrollingDeltaX) ? event.scrollingDeltaY
                                                                               : event.scrollingDeltaX;
            break;
        default:
            break;
        }
    }
    _lastInput = clockNow();
    InkInput i = {.now = _lastInput,
                  .x = p.x,
                  .y = -p.y,
                  .left = NSMinX(v),
                  .top = -NSMaxY(v),
                  .right = NSMaxX(v),
                  .bottom = -NSMinY(v),
                  .scale = 1.,
                  .buttons = buttons,
                  .scroll = scroll,
                  .size = _size,
                  .flags = flags,
                  .command = command};
    InkOutput o;
    ink_tick(_pet, &i, &o);
    _ticks++;
    _preview = o.preview;
    [self present:o screen:screen];
    [self schedule:o.next_ms];
#ifdef INK_PROBE
    [self reportInput:i result:o event:event];
#endif
}
- (void)present:(InkOutput)o screen:(NSScreen *)screen {
    if (!o.alpha || !o.side) {
        [self hide];
        return;
    }
    NSRect sprite = NSMakeRect(o.x, -o.y - o.side, o.side, o.side);
    NSRect panel = _window.frame;

    // Moving a window through the window server is much more expensive than
    // moving one layer. Keep a small, local transparent margin for the stride.
    if (!NSContainsRect(panel, sprite) || !NSContainsRect(screen.frame, panel)) {
        NSRect visible = screen.visibleFrame;
        CGFloat w = MIN(visible.size.width, 324.), h = MIN(visible.size.height, 250.);
        CGFloat cx = round(NSMidX(sprite) - w / 2.), cy = round(NSMidY(sprite) - h / 2.);
        panel = NSMakeRect(MIN(MAX(cx, NSMinX(visible)), NSMaxX(visible) - w),
                           MIN(MAX(cy, NSMinY(visible)), NSMaxY(visible) - h), w, h);
        [_window setFrame:panel display:NO];
        _moves++;
    }
    NSRect frame = NSOffsetRect(sprite, -panel.origin.x, -panel.origin.y);
    float opacity = o.alpha / 255.f;
    BOOL presented = _window.visible;
#ifdef INK_PROBE
    presented |= _offscreen && _layer.contents != nil;
#endif
    if (presented && _lastSprite == o.sprite && NSEqualRects(_layer.frame, frame) &&
        _layer.opacity == opacity)
        return;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    _layer.frame = frame;
    _layer.opacity = opacity;
    // Keep the source at its authored resolution. Let the compositor sample
    // directly into the layer's logical size, including on mixed-DPI screens.
    const uint32_t px = 160;
    if (_lastPixelSide != px || _lastSprite != o.sprite) {
        CGImageRef cg = copySprite(_pet, o.sprite, px);
        _layer.contents = (__bridge id)cg;
        CGImageRelease(cg);
        _lastPixelSide = px;
        _lastSprite = o.sprite;
        _images++;
    }
    [CATransaction commit];
#ifdef INK_PROBE
    if (_offscreen)
        return;
#endif
    if (!_window.visible) {
        [_window orderFrontRegardless];
        _shown++;
    }
}
#ifdef INK_PROBE
#include "probe.inc"
#endif
@end

void ink_run(void *pet) {
    @autoreleasepool {
        NSApplication *app = NSApplication.sharedApplication;
        [app setActivationPolicy:NSApplicationActivationPolicyAccessory];
        // AppKit's delegate is weak. Keep the owner alive through the run loop.
        __attribute__((objc_precise_lifetime)) InkHost *host = [InkHost new];
        host->_pet = pet;
        app.delegate = host;
        [app run];
    }
}
