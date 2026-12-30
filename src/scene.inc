// Shared drawing helpers for the native preferences window. All coordinates
// here are in logical points. The system provides Retina backing and focus.
static NSColor *rgb(unsigned v) {
    return [NSColor colorWithSRGBRed:(v >> 16) / 255.
                               green:((v >> 8) & 255) / 255.
                                blue:(v & 255) / 255.
                               alpha:1];
}
static NSColor *tone(unsigned light, unsigned dark) {
    NSString *match = [NSAppearance.currentDrawingAppearance
        bestMatchFromAppearancesWithNames:@[ NSAppearanceNameAqua, NSAppearanceNameDarkAqua ]];
    return rgb([match isEqual:NSAppearanceNameDarkAqua] ? dark : light);
}
static void fillBox(NSRect box, double radius, NSColor *color) {
    [color setFill];
    [[NSBezierPath bezierPathWithRoundedRect:box xRadius:radius yRadius:radius] fill];
}
static void caption(NSString *s, NSRect r, CGFloat pt, CGFloat weight, NSColor *color,
                    NSTextAlignment align) {
    NSMutableParagraphStyle *style = [NSMutableParagraphStyle new];
    style.alignment = align;
    style.lineBreakMode = NSLineBreakByTruncatingTail;
    [s drawInRect:r
        withAttributes:@{
            NSFontAttributeName : [NSFont systemFontOfSize:pt weight:weight],
            NSForegroundColorAttributeName : color,
            NSParagraphStyleAttributeName : style
        }];
}
static NSString *actionText(uint32_t index, BOOL hint) {
    size_t n;
    const uint8_t *p = ink_label(index, hint, &n);
    return [[NSString alloc] initWithBytes:p length:n encoding:NSUTF8StringEncoding];
}
static NSImage *portrait(void *pet, uint32_t sprite) {
    CGImageRef pixels = copySprite(pet, sprite, 160);
    NSImage *image = [[NSImage alloc] initWithCGImage:pixels size:NSMakeSize(160, 160)];
    CGImageRelease(pixels);
    return image;
}
#include "../assets/window.inc"

@interface InkPane : NSView
@end
@implementation InkPane
- (BOOL)isFlipped {
    return YES;
}
- (BOOL)mouseDownCanMoveWindow {
    return YES;
}
- (void)drawRect:(NSRect)rect {
    [tone(0xf9f8f6, 0x202028) setFill];
    NSRectFill(self.bounds);
}
@end

// Keep real NSButton behavior (keyboard, hit testing and VoiceOver) even
// where a card or thumbnail needs its own content layout.
typedef NS_ENUM(NSInteger, KeyStyle) { Tab, Card, Tile, Round, Link, Pick };
@interface InkKey : NSButton
@property KeyStyle kind;
@property BOOL chosen;
@property BOOL hovering;
@property(copy) NSString *detail;
@property(copy) NSString *symbol;
@property(strong) NSTrackingArea *tracking;
@end
@implementation InkKey
- (BOOL)isFlipped {
    return YES;
}
- (BOOL)acceptsFirstResponder {
    return self.enabled;
}
- (void)updateTrackingAreas {
    if (self.tracking)
        [self removeTrackingArea:self.tracking];
    self.tracking =
        [[NSTrackingArea alloc] initWithRect:self.bounds
                                     options:NSTrackingMouseEnteredAndExited |
                                             NSTrackingActiveInKeyWindow | NSTrackingInVisibleRect
                                       owner:self
                                    userInfo:nil];
    [self addTrackingArea:self.tracking];
    [super updateTrackingAreas];
}
- (void)mouseEntered:(NSEvent *)e {
    self.hovering = YES;
    self.needsDisplay = YES;
}
- (void)mouseExited:(NSEvent *)e {
    self.hovering = NO;
    self.needsDisplay = YES;
}
- (void)drawRect:(NSRect)dirty {
    CGFloat w = NSWidth(self.bounds), h = NSHeight(self.bounds);
    BOOL on = self.chosen, over = self.enabled && (self.hovering || self.highlighted);
    NSColor *accent = tone(0xac4a27, 0xffbc93), *fg = tone(0x2c2b38, 0xfaf7f6),
            *sub = tone(0x696773, 0xbab8c5);
    NSColor *base = tone(0xf0eeed, 0x2d2d37), *pop = tone(0xffeadc, 0x53382e);
    if (self.kind == Round) {
        fg = self.tag == 21 ? rgb(0x222139) : NSColor.whiteColor;
        fillBox(self.bounds, h / 2.,
                [NSColor.whiteColor
                    colorWithAlphaComponent:self.tag == 21 ? (over ? .95 : .66) : (over ? .28 : .11)]);
    } else if (self.kind == Card || self.kind == Tile) {
        fillBox(self.bounds, 12, on ? pop : (over ? tone(0xeae7e5, 0x40404d) : base));
        if (on) {
            [tone(0xdf8657, 0xe79b70) setStroke];
            NSBezierPath *p = [NSBezierPath bezierPathWithRoundedRect:NSInsetRect(self.bounds, .75, .75)
                                                              xRadius:11
                                                              yRadius:11];
            p.lineWidth = 1.5;
            [p stroke];
        }
    } else if (self.kind == Tab) {
        fg = on ? fg : sub;
        if (on)
            fillBox(NSMakeRect(8, h - 3, w - 16, 3), 1.5, tone(0xda7140, 0xffb387));
        if (over)
            fg = accent;
    } else if (self.kind == Pick) {
        if (on || over)
            fillBox(NSInsetRect(self.bounds, 2, 2), 8,
                    on ? tone(0xffffff, 0x52525e) : [sub colorWithAlphaComponent:.12]);
        fg = on ? accent : sub;
    } else
        fg = over ? accent : sub;
    if (!self.enabled)
        fg = [fg colorWithAlphaComponent:.42];
    if (self.symbol) {
        double sz = self.kind == Card ? 22 : 16;
        NSImageSymbolConfiguration *conf =
            [NSImageSymbolConfiguration configurationWithPointSize:sz weight:NSFontWeightMedium];
        conf = [conf
            configurationByApplyingConfiguration:[NSImageSymbolConfiguration
                                                     configurationWithPaletteColors:@[
                                                         self.kind == Card ? (on ? accent : sub) : fg
                                                     ]]];
        NSImage *im = [[NSImage imageWithSystemSymbolName:self.symbol
                                 accessibilityDescription:nil] imageWithSymbolConfiguration:conf];
        NSRect box = NSMakeRect(self.kind == Card ? 16 : (w - im.size.width) / 2.,
                                (h - im.size.height) / 2., im.size.width, im.size.height);
        [im drawInRect:box
                  fromRect:NSZeroRect
                 operation:NSCompositingOperationSourceOver
                  fraction:1
            respectFlipped:YES
                     hints:nil];
    }
    if (self.kind == Round)
        return;
    if (self.kind == Tile) {
        [self.image drawInRect:NSMakeRect((w - 56) / 2., 3, 56, 56)
                      fromRect:NSZeroRect
                     operation:NSCompositingOperationSourceOver
                      fraction:1
                respectFlipped:YES
                         hints:nil];
        caption(self.title, NSMakeRect(0, 59, w, 20), 12,
                on ? NSFontWeightSemibold : NSFontWeightRegular, on ? accent : fg,
                NSTextAlignmentCenter);
    } else if (self.kind == Card) {
        caption(self.title, NSMakeRect(53, 15, w - 57, 24), 16, NSFontWeightSemibold, on ? accent : fg,
                NSTextAlignmentLeft);
        caption(self.detail, NSMakeRect(53, 40, w - 57, 21), 12, NSFontWeightRegular, on ? accent : sub,
                NSTextAlignmentLeft);
    } else {
        CGFloat sz = self.kind == Tab ? 15 : self.kind == Link ? 12 : 13;
        caption(self.title, NSMakeRect(0, floor((h - sz * 1.42) / 2.), w, h), sz,
                on ? NSFontWeightSemibold : NSFontWeightMedium, fg, NSTextAlignmentCenter);
    }
}
@end

@interface InkPortrait : NSButton
@end
@implementation InkPortrait
- (void)drawRect:(NSRect)rect {
    [NSGraphicsContext saveGraphicsState];
    NSGraphicsContext.currentContext.imageInterpolation = NSImageInterpolationHigh;
    [self.image drawInRect:self.bounds
                  fromRect:NSZeroRect
                 operation:NSCompositingOperationSourceOver
                  fraction:1
            respectFlipped:YES
                     hints:nil];
    [NSGraphicsContext restoreGraphicsState];
}
@end

@interface InkScene : InkPane
@property BOOL night;
@property uint32_t index;
@property uint32_t sizeIndex;
@property uint32_t options;
@property void *pet;
@property(strong) NSButton *cat;
@property(strong) NSTimer *pulse;
@property(strong) NSTrackingArea *tracking;
- (void)rest;
- (void)replay;
- (void)follow:(double)x;
- (void)cuddle;
@end
@implementation InkScene {
    double _x, _goal, _velocity, _start, _last, _travel;
    uint32_t _sprite;
    BOOL _walking, _cuddling;
    NSImageView *_heart;
}
- (instancetype)initWithFrame:(NSRect)frame {
    if ((self = [super initWithFrame:frame])) {
        _sprite = UINT32_MAX;
        _x = 153;
        _cat = [[InkPortrait alloc] initWithFrame:NSZeroRect];
        _cat.bordered = NO;
        _cat.title = @"";
        _cat.accessibilityLabel = @"摸摸小貓";
        _cat.toolTip = @"點一下，摸摸牠";
        _heart = [NSImageView imageViewWithImage:[NSImage imageWithSystemSymbolName:@"heart.fill"
                                                           accessibilityDescription:nil]];
        _heart.symbolConfiguration =
            [NSImageSymbolConfiguration configurationWithPointSize:22 weight:NSFontWeightMedium];
        _heart.contentTintColor = rgb(0xff6e7d);
        _heart.hidden = YES;
        _heart.wantsLayer = YES;
        [self addSubview:_heart];
        self.wantsLayer = YES;
        self.layer.masksToBounds = YES;
        [self addSubview:_cat];
        self.tracking =
            [[NSTrackingArea alloc] initWithRect:NSMakeRect(0, 155, 320, 235)
                                         options:NSTrackingMouseMoved | NSTrackingActiveInKeyWindow
                                           owner:self
                                        userInfo:nil];
        [self addTrackingArea:self.tracking];
    }
    return self;
}
- (void)drawRect:(NSRect)dirty {
    inkLandscape(_night);
    NSColor *ink = rgb(_night ? 0xfff4df : 0x292a45);
    [@"Inkstep" drawAtPoint:NSMakePoint(27, 52)
             withAttributes:@{
                 NSFontAttributeName : [NSFont fontWithName:@"AvenirNext-Bold" size:35]
                     ?: [NSFont boldSystemFontOfSize:35],
                 NSForegroundColorAttributeName : ink,
                 NSKernAttributeName : @(-1.2)
             }];
    caption(@"左右移動逗逗牠，點一下摸摸頭", NSMakeRect(29, 103, 275, 24), 13, NSFontWeightMedium, ink,
            NSTextAlignmentLeft);
    caption(actionText(_index, NO), NSMakeRect(27, 420, 195, 35), 21, NSFontWeightSemibold,
            rgb(0xfff7ee), NSTextAlignmentLeft);
    NSString *number = [NSString stringWithFormat:@"%02u   /   %02u", _index + 1, ink_action_count()];
    caption(number, NSMakeRect(195, 426, 96, 26), 13, NSFontWeightMedium, rgb(0xffc498),
            NSTextAlignmentRight);
    caption(actionText(_index, YES), NSMakeRect(28, 458, 269, 24), 14, NSFontWeightRegular,
            rgb(0xd4d1e6), NSTextAlignmentLeft);
}
- (void)show:(uint32_t)sprite {
    if (_sprite != sprite) {
        _cat.image = portrait(_pet, sprite);
        _sprite = sprite;
    }
    double side = 120 + _sizeIndex * 26;
    _cat.frame = NSMakeRect(round(_x - side / 2), round(379 - side * .91), side, side);
}
- (void)rest {
    [_pulse invalidate];
    _pulse = nil;
    _walking = _cuddling = NO;
    _heart.hidden = YES;
    _velocity = 0;
    _x = MIN(247, MAX(66, _x));
    [self show:ink_stride(-1, false)];
}
- (void)start {
    if (_pulse)
        return;
    _pulse = [NSTimer timerWithTimeInterval:1. / 60.
                                     target:self
                                   selector:@selector(advance:)
                                   userInfo:nil
                                    repeats:YES];
    [NSRunLoop.mainRunLoop addTimer:_pulse forMode:NSRunLoopCommonModes];
}
- (void)cuddle {
    _cuddling = YES;
    _walking = NO;
    self.index = 0;
    _start = clockNow();
    self.needsDisplay = YES;
    [self show:ink_action(0, 0)];
    [self start];
}
- (void)replay {
    _heart.hidden = YES;
    _walking = _cuddling = NO;
    _start = clockNow();
    _x = (_index == 5 ? 60 + _sizeIndex * 13 : 153);
    [self show:ink_action(_index, 0)];
    [self start];
}
- (void)follow:(double)x {
    if (_cuddling && clockNow() - _start < .65 && fabs(x - _x) < 58)
        return;
    _heart.hidden = YES;
    _cuddling = NO;
    if (!_walking) {
        _last = clockNow();
        _travel = _velocity = 0;
        _walking = YES;
    }
    _goal = MIN(247, MAX(66, x));
    [self start];
}
- (void)mouseMoved:(NSEvent *)e {
    NSPoint p = [self convertPoint:e.locationInWindow fromView:nil];
    if (NSPointInRect(p, _tracking.rect))
        [self follow:p.x];
}
- (void)advance:(NSTimer *)timer {
    double now = clockNow();
    if (_walking) {
        double dt = now - _last, k = ink_rate(_options), d = _x - _goal, c = _velocity + k * d,
               decay = exp(-k * dt);
        _velocity = (_velocity - k * dt * c) * decay;
        double prev = _x;
        _x = _goal + (d + c * dt) * decay;
        _last = now;
        _travel += fabs(_x - prev);
        if (fabs(_goal - _x) < .6 && fabs(_velocity) < 7) {
            _x = _goal;
            [self rest];
            return;
        }
        [self show:ink_stride(_travel, _velocity < 0)];
    } else {
        double t = now - _start;
        [self show:ink_action(_index, t)];
        if (_cuddling) {
            double f = MIN(1, t / ink_duration(0));
            double a = MIN(1, MIN(5 * f, 4 * (1 - f)));
            _heart.frame =
                NSMakeRect(_x + 26 + sin(f * 6) * 5, NSMinY(_cat.frame) + 18 - 42 * f, 26, 26);
            _heart.alphaValue = a;
            _heart.hidden = a <= 0;
        }
        if (t >= ink_duration(_index)) {
            _cuddling = NO;
            [_pulse invalidate];
            _pulse = nil;
        }
    }
}
@end

@interface InkBar : InkPane
@end
@implementation InkBar
- (void)drawRect:(NSRect)dirty {
    fillBox(self.bounds, 10, tone(0xebe9e8, 0x303039));
}
@end
@interface InkSettings : NSWindow
@end
@implementation InkSettings
- (BOOL)performKeyEquivalent:(NSEvent *)event {
    if ((event.modifierFlags & NSEventModifierFlagDeviceIndependentFlagsMask) ==
            NSEventModifierFlagCommand &&
        [event.charactersIgnoringModifiers isEqual:@"w"]) {
        [self performClose:nil];
        return YES;
    }
    return [super performKeyEquivalent:event];
}
- (void)cancelOperation:(id)sender {
    [self performClose:nil];
}
@end
