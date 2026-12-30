// Compiled only with --features probe. No synthetic HID events, no display
// recording, and no logging of pointer coordinates, keys or window titles.
- (BOOL)beginProbe {
    const char *mode = getenv("INK_PROBE");
    if (!mode)
        return NO;
    setvbuf(stdout, NULL, _IOLBF, 0);
    NSScreen *screen = NSScreen.mainScreen;
    printf("host,%s,screen,%.0fx%.0f,scale,%.1f,screens,%lu\n",
           NSProcessInfo.processInfo.operatingSystemVersionString.UTF8String, screen.frame.size.width,
           screen.frame.size.height, screen.backingScaleFactor, (unsigned long)NSScreen.screens.count);
    if (strcmp(mode, "refresh") == 0) {
        [self testRefresh:NO];
        return YES;
    }
    if (strcmp(mode, "live") == 0) {
        _runningTrace = YES;
        double seconds = getenv("INK_SECONDS") ? atof(getenv("INK_SECONDS")) : 120.;
        [NSTimer
            scheduledTimerWithTimeInterval:seconds
                                   repeats:NO
                                     block:^(NSTimer *timer) {
                                         printf(
                                             "live_totals,events,%lu,ticks,%lu,images,%lu,moves,%lu,"
                                             "shows,%lu,hides,%lu\n",
                                             (unsigned long)self->_events, (unsigned long)self->_ticks,
                                             (unsigned long)self->_images, (unsigned long)self->_moves,
                                             (unsigned long)self->_shown, (unsigned long)self->_hidden);
                                         [NSApp terminate:nil];
                                     }];
        return NO;
    }
    if (strcmp(mode, "check") == 0) {
        [NSTimer scheduledTimerWithTimeInterval:0.15 repeats:NO block:^(NSTimer *timer) {
          [self verifyHost];
        }];
        return YES;
    }
    if (strcmp(mode, "displays") == 0) {
        [self probeScreens];
        return YES;
    }
    if (strcmp(mode, "bench") != 0)
        return NO;
    printf("phase,seconds,cpu_one_core_pct,rss_MiB,physical_MiB,ticks,draws,moves,visible,violations,"
           "late,peak_ms,external_inputs\n");
    // Place the small moving test in a corner. Rendering follows the exact
    // production NSPanel code. The machine's pointer is never changed.
    _size = 1;
    _flags = 0;
    [self runPhase:0];
    return YES;
}
- (void)runPhase:(int)n {
    static const char *labels[] = {"paused", "moving",  "selection",   "rest",
                                   "sleep",  "preview", "moving_repeat", "cooled", "moving_final", "idle_final"};
    int phases = sizeof(labels) / sizeof(*labels);
    if (n >= phases) {
        [self hide];
        [NSApp terminate:nil];
        return;
    }
    NSScreen *screen = NSScreen.mainScreen;
    NSRect work = screen.visibleFrame;
    // Each mode has a new engine, with a cold sprite cache and the same host process.
    InkInput base = {.left = NSMinX(work),
                     .top = -NSMaxY(work),
                     .right = NSMaxX(work),
                     .bottom = -NSMinY(work),
                     .scale = 1.,
                     .size = 1};
    base.x = base.right - 257.;
    base.y = base.top + 158.;
    InkInput pause = base;
    pause.flags = Inhibited;
    InkOutput clear;
    ink_tick(_pet, &pause, &clear);
    [self hide];
    BOOL moving = n == 1 || n == 6 || n==8;
    BOOL audition = n == 5;
    BOOL active = moving || audition;
    const double secs = getenv("INK_SECONDS") ? atof(getenv("INK_SECONDS")) : 10.;
    double duration = audition ? 26.05 : secs;
    if (n == 0)
        base.flags = Paused;
    if (n == 4)
        base.flags = Playful;
    if (audition) {
        base.command = Preview;
        base.y = base.top + 30.;
        base.left = base.right - 515.;
        base.bottom = base.top + 290.;
    }
    ink_tick(_pet, &base, &clear);
    base.command = 0;
    if (n == 2) {
        base.now = 0.01;
        base.buttons = 1;
        ink_tick(_pet, &base, &clear);
        base.x += 40.;
        base.now = 0.02;
        ink_tick(_pet, &base, &clear);
    }
    if (!active) {
        // Advance the virtual clock through the actual one-shot deadlines.
        // Do not infer a sleeping state from a single large clock jump.
        for (int k = 0; k < 1500 && clear.next_ms != 0; k++) {
            base.now += clear.next_ms / 1000.;
            ink_tick(_pet, &base, &clear);
        }
    }
    [self present:clear screen:screen];
    if (!active && (clear.next_ms != 0 || ((n==4)!=(clear.alpha!=0)))) {
        fprintf(stderr, "Unexpected idle timer in phase %d: %u\n", n, clear.next_ms);
    }
    if (n == 3 || n == 4 || n == 7 || n==9)
        [self listen:YES];
    else
        [self listen:NO];
    _bench = @(n);
    // Give display creation and preceding run-loop transactions time to finish.
    [NSTimer
        scheduledTimerWithTimeInterval:0.32
                               repeats:NO
                                 block:^(NSTimer *start) {
                                     struct rusage begin = {0};
                                     getrusage(RUSAGE_SELF, &begin);
                                     const NSUInteger events = self->_events, draws = self->_images,
                                                      updates = self->_moves;
                                     const double zero = clockNow();
                                     __block unsigned long ticks = 0, visible = 0, bad = 0, late = 0;
                                     __block double peak = 0., last = 0.;
                                     NSTimer *sample = [NSTimer
                                         timerWithTimeInterval:active ? 1. / 60. : duration
                                                       repeats:active
                                                         block:^(NSTimer *timer) {
                                                             double now = clockNow(), t = now - zero;
                                                             if (t < duration && active) {
                                                                 InkInput input = base;
                                                                 input.now = t;
                                                                 if (moving) {
                                                                     input.x += 128. * sin(t * 3.3) +
                                                                                22. * sin(t * 7.7);
                                                                     input.y += 55. * cos(t * 4.1);
                                                                 }
                                                                 InkOutput o;
                                                                 ink_tick(self->_pet, &input, &o);
                                                                 [self present:o screen:screen];
                                                                 ++ticks;
                                                                 if (o.alpha) {
                                                                     ++visible;
                                                                     double dx =
                                                                         fmax(o.x - input.x,
                                                                              input.x - o.x - o.side);
                                                                     double dy =
                                                                         fmax(o.y - input.y,
                                                                              input.y - o.y - o.side);
                                                                     if ((dx < 48 && dy < 20) ||
                                                                         !self->_window
                                                                              .ignoresMouseEvents ||
                                                                         self->_window.keyWindow ||
                                                                         !self->_window.visible ||
                                                                         !NSEqualRects(
                                                                             NSOffsetRect(
                                                                                 self->_layer.frame,
                                                                                 NSMinX(self->_window
                                                                                            .frame),
                                                                                 NSMinY(self->_window
                                                                                            .frame)),
                                                                             NSMakeRect(o.x,
                                                                                        -o.y - o.side,
                                                                                        o.side, o.side)))
                                                                         ++bad;
                                                                 }
                                                                 if (t - last > 0.025)
                                                                     ++late;
                                                                 peak = fmax(peak, t - last);
                                                                 last = t;
                                                                 return;
                                                             }
                                                             [timer invalidate];
                                                             struct rusage end = {0};
                                                             getrusage(RUSAGE_SELF, &end);
                                                             double dt = (end.ru_utime.tv_sec +
                                                                          end.ru_stime.tv_sec -
                                                                          begin.ru_utime.tv_sec -
                                                                          begin.ru_stime.tv_sec) +
                                                                         (end.ru_utime.tv_usec +
                                                                          end.ru_stime.tv_usec -
                                                                          begin.ru_utime.tv_usec -
                                                                          begin.ru_stime.tv_usec) *
                                                                             1e-6;
                                                             struct rusage_info_v2 mem = {0};
                                                             if (proc_pid_rusage(
                                                                     getpid(), RUSAGE_INFO_V2,
                                                                     (rusage_info_t *)&mem) != 0)
                                                                 perror("proc_pid_rusage");
                                                             printf(
                                                                 "%s,%.3f,%.4f,%.3f,%.3f,%lu,%lu,%lu,%"
                                                                 "lu,%lu,%lu,%.3f,%lu\n",
                                                                 labels[n], t, 100. * dt / t,
                                                                 mem.ri_resident_size / 1048576.,
                                                                 mem.ri_phys_footprint / 1048576., ticks,
                                                                 (unsigned long)(self->_images - draws),
                                                                 (unsigned long)(self->_moves - updates),
                                                                 visible, bad, late, peak * 1000.,
                                                                 (unsigned long)(self->_events -
                                                                                 events));
                                                             [self listen:NO];
                                                             [self runPhase:n + 1];
                                                         }];
                                     [NSRunLoop.mainRunLoop addTimer:sample
                                                             forMode:NSRunLoopCommonModes];
                                 }];
}
- (void)reportInput:(InkInput)i result:(InkOutput)o event:(NSEvent *)e {
    if (!_runningTrace)
        return;
    static NSInteger lastType = -1;
    static BOOL shown = NO;
    NSInteger type = e ? e.type : 0;
    if ((e && lastType != type) || shown != (o.alpha != 0) || i.command) {
        BOOL safe = !o.alpha || fmax(o.x - i.x, i.x - o.x - o.side) >= 48. ||
                    fmax(o.y - i.y, i.y - o.y - o.side) >= 20.;
        printf("response,event,%ld,shown,%d,alpha,%u,buttons,%u,safe,%d,passes,%d,keyWindow,%d,flags,%u,"
               "command,%u\n",
               (long)type, _window.visible, o.alpha, i.buttons, safe, _window.ignoresMouseEvents,
               _window.keyWindow, i.flags, i.command);
    }
    shown = o.alpha != 0;
    if (e)
        lastType = type;
}

- (void)probeScreens {
    NSArray *displays = NSScreen.screens;
    __block int checked = 0, failed = 0;
    __block int index = 0;
    [NSTimer scheduledTimerWithTimeInterval:0.14
                                    repeats:YES
                                      block:^(NSTimer *timer) {
                                          int total = (int)displays.count * 5 * 3;
                                          if (index >= total) {
                                              [timer invalidate];
                                              printf("screen_checks,%d,failed,%d\n", checked, failed);
                                              [NSApp terminate:nil];
                                              return;
                                          }
                                          int k = index++ % (int)displays.count;
                                          int point = (index - 1) / (int)displays.count % 5;
                                          NSScreen *screen = displays[k];
                                          NSRect v = screen.visibleFrame;
                                          if (index <= (int)displays.count)
                                              printf("display,%d,work,%.0fx%.0f,scale,%.1f\n", k,
                                                     NSWidth(v), NSHeight(v), screen.backingScaleFactor);
                                          InkInput i = {.now = clockNow(),
                                                        .scale = 1,
                                                        .left = NSMinX(v),
                                                        .right = NSMaxX(v),
                                                        .top = -NSMaxY(v),
                                                        .bottom = -NSMinY(v),
                                                        .size = (index - 1) / (int)displays.count / 5};
                                          i.x = point == 4 ? NSMidX(v)
                                                           : (point & 1 ? i.left + 3 : i.right - 3);
                                          i.y = point == 4 ? -NSMidY(v)
                                                           : (point & 2 ? i.top + 3 : i.bottom - 3);
                                          InkOutput o;
                                          ink_tick(self->_pet, &i, &o);
                                          [self present:o screen:screen];
                                          NSRect r = NSOffsetRect(self->_layer.frame,
                                                                  NSMinX(self->_window.frame),
                                                                  NSMinY(self->_window.frame));
                                          BOOL ok = NSContainsRect(v, r) &&
                                                    NSEqualRects(r, NSMakeRect(o.x, -o.y - o.side,
                                                                               o.side, o.side)) &&
                                                    self->_layer.contents != nil && o.alpha > 0 &&
                                                    self->_window.visible &&
                                                    self->_window.ignoresMouseEvents &&
                                                    !self->_window.keyWindow &&
                                                    !self->_window.canBecomeKeyWindow &&
                                                    self->_window.screen == screen;
                                          if (!ok) {
                                              printf("failed,display,%d,point,%d,size,%u,layer,%.0f,%."
                                                     "0f,%.0f,%.0f,alpha,%d\n",
                                                     k, point, i.size, r.origin.x, r.origin.y,
                                                     r.size.width, r.size.height, o.alpha);
                                              ++failed;
                                          }
                                          ++checked;
                                      }];
}

// Self-test the app's own menu and layer tree. Optional PNG is a render of
// our own transparent layer, not a readback of anyone's desktop.
- (void)verifyHost {
    [_menu update];
    BOOL menuOK=_status.button.image!=nil && [_menu itemWithTag:1] &&
        [_menu itemWithTag:2] && [_menu itemWithTag:8] && _menu.numberOfItems>=10;
    NSScreen *screen=NSScreen.mainScreen;
    InkOutput o={.x=NSMaxX(screen.visibleFrame)-215,
        .y=-NSMaxY(screen.visibleFrame)+105,.side=76,.alpha=255,.sprite=0};
    [self present:o screen:screen];
    [CATransaction flush];
    NSRect bounds=_window.contentView.layer.bounds;
    BOOL ok=NSContainsRect(bounds,_layer.frame)&&_layer.contents!=nil&&_window.visible&&_window.ignoresMouseEvents;
    if(getenv("INK_SNAPSHOT")){
        size_t w=lround(NSWidth(bounds)*2),h=lround(NSHeight(bounds)*2);
        CGColorSpaceRef space=CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        CGContextRef ctx=CGBitmapContextCreate(NULL,w,h,8,4*w,space,(CGBitmapInfo)kCGImageAlphaPremultipliedLast);
        CGContextScaleCTM(ctx,2.,2.);
        [_window.contentView.layer renderInContext:ctx];
        CGImageRef image=CGBitmapContextCreateImage(ctx);
        NSData *png=[[[NSBitmapImageRep alloc] initWithCGImage:image] representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        [png writeToFile:[NSString stringWithUTF8String:getenv("INK_SNAPSHOT")] atomically:YES];
        CGImageRelease(image);CGContextRelease(ctx);CGColorSpaceRelease(space);
    }
    printf("menu,%d,items,%ld,layer,%d,host,%.0fx%.0f,visible,%d,pass,%d,keyWindow,%d\n",
        menuOK,(long)_menu.numberOfItems,ok,NSWidth(bounds),NSHeight(bounds),_window.visible,_window.ignoresMouseEvents,_window.keyWindow);
    [self listen:YES];
    BOOL monitor=(_global!=nil&&_local!=nil&&_motion!=nil);
    [self schedule:16];
    [self reconcileMotion];
    BOOL coalesced=!_motion&&_global&&_local;
    [self schedule:0];
    [self reconcileMotion];
    BOOL rearmed=_motion!=nil;
    printf("motion_coalesced,%d,rearmed,%d\n",coalesced,rearmed);
    [self choose:[_menu itemWithTag:1]];
    [self menuNeedsUpdate:_menu];
    BOOL paused=!_global&&!_local&&!_motion&&!_timer&&[_menu itemWithTag:2].enabled==NO&&(_flags&Paused);
    [self choose:[_menu itemWithTag:1]];
    [self menuNeedsUpdate:_menu];
    BOOL resumed=_global&&_local&&_motion&&[_menu itemWithTag:2].enabled==YES&&!(_flags&Paused);
    [self listen:NO];
    printf("mouse_monitors,%d,stopped,%d,paused,%d,resumed,%d\n",monitor,(!_global&&!_local&&!_timer),paused,resumed);
    [self hide];
    [NSApp terminate:nil];
}

// One minute of scripted activity. Schedule at input boundaries or the
// engine's next deadline. A sleeping pet has no per-frame test timer.
- (void)startSoak {
    setvbuf(stdout, NULL, _IOLBF, 0);
    const char *value = getenv("INK_SECONDS");
    _soakDuration = value ? fmax(1., atof(value)) : 120.;
    _soakStart = clockNow();
    printf("elapsed,ticks,visible_samples,image_updates,panel_moves,violations\n");
    [self stepSoak];
}
- (void)stepSoak {
    double elapsed = clockNow() - _soakStart;
    if (elapsed >= _soakDuration || elapsed >= 60. * (1 + floor(_lastInput / 60.))) {
        printf("%.3f,%lu,%lu,%lu,%lu,%lu\n", elapsed, (unsigned long)_ticks,
               (unsigned long)_soakFrames, (unsigned long)_images, (unsigned long)_moves,
               (unsigned long)_soakErrors);
    }
    if (elapsed >= _soakDuration) {
        [NSApp terminate:nil];
        return;
    }
    _lastInput = elapsed;
    NSScreen *screen = NSScreen.screens.firstObject;
    if (!screen) {
        fprintf(stderr, "No display available for offscreen geometry.\n");
        [NSApp terminate:nil];
        return;
    }
    NSRect work = screen.visibleFrame;
    InkInput i = {.now = elapsed, .x = NSMidX(work), .y = -NSMidY(work),
                  .left = NSMinX(work), .top = -NSMaxY(work), .right = NSMaxX(work),
                  .bottom = -NSMinY(work), .scale = 1., .size = 1};
    double t = fmod(elapsed, 60.);
    double next = 60.;
    if (t < 8.) {
        i.x += 128. * sin(t * 3.3) + 22. * sin(t * 7.7);
        i.y += 55. * cos(t * 4.1);
        next = fmin(8., t + 1. / 60.);
    } else if (t < 9.) {
        i.buttons = 1;
        i.flags = Dragging;
        i.x += 120. * (t - 8.);
        next = fmin(9., t + 1. / 60.);
    } else if (t < 10.) {
        i.scroll = 1.;
        next = fmin(10., t + 0.035);
    } else if (t < 16.) {
        i.x += 100.;
        next = 16.;
    } else if (t < 22.) {
        i.flags = Playful;
        i.x += 48. * sin((t - 16.) * 7.);
        i.y += 48. * cos((t - 16.) * 7.);
        next = fmin(22., t + 1. / 60.);
    } else if (t < 49.) {
        i.flags = Playful;
        next = 49.;
    } else if (t < 49.07) {
        i.flags = Playful;
        i.buttons = 1;
        next = 49.07;
    } else if (t < 51.) {
        i.flags = Playful;
        next = 51.;
    } else {
        i.x -= 145.;
    }
    InkOutput o;
    ink_tick(_pet, &i, &o);
    ++_ticks;
    [self present:o screen:screen];
    if (o.alpha) {
        ++_soakFrames;
        double dx = fmax(o.x - i.x, i.x - o.x - o.side);
        double dy = fmax(o.y - i.y, i.y - o.y - o.side);
        if ((dx < 48. && dy < 20.) || i.scroll || (i.flags & Dragging) || !_layer.contents ||
            !NSContainsRect(work, NSMakeRect(o.x, -o.y - o.side, o.side, o.side)))
            ++_soakErrors;
    }
    if (_window.visible || _global || _motion || _local || _status)
        ++_soakErrors;
    double delay = fmin(next - t, _soakDuration - elapsed);
    if (o.next_ms)
        delay = fmin(delay, o.next_ms / 1000.);
    [NSTimer scheduledTimerWithTimeInterval:fmax(0.001, delay)
                                    repeats:NO
                                      block:^(NSTimer *timer) { [self stepSoak]; }];
}
