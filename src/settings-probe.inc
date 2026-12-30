// Development only. The fixture never opens another app, injects an event
// or reads the screen. Render this window's content view alone.
- (void)snapshotSettings:(NSString *)filename {
    if (!getenv("INK_SNAPSHOT"))
        return;
    NSString *directory = [NSString stringWithUTF8String:getenv("INK_SNAPSHOT")];
    NSView *v = _settings.contentView;
    [v layoutSubtreeIfNeeded];
    [v displayIfNeeded];
    NSBitmapImageRep *rep = [v bitmapImageRepForCachingDisplayInRect:v.bounds];
    [v cacheDisplayInRect:v.bounds toBitmapImageRep:rep];
    NSData *png = [rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
    if (![png writeToFile:[directory stringByAppendingPathComponent:filename] atomically:YES])
        abort();
}
- (void)press:(NSInteger)tag {
    NSControl *control = [_settings.contentView viewWithTag:tag];
    if (!control || !control.enabled)
        abort();
    [control sendAction:control.action to:control.target];
}
- (void)probeSettings {
    NSString *suite = [@"inkstep.test." stringByAppendingString:NSUUID.UUID.UUIDString];
    _defaults = [[NSUserDefaults alloc] initWithSuiteName:suite];
    [self loadPreferences];
    [_defaults setInteger:Paused | Inhibited | Dragging | Momentum | Soft | Snappy | ShortFade |
                          LongFade | Fast90 | Fast120
                   forKey:@"tuning"];
    [self loadPreferences];
    if (_flags)
        abort();
    [self buildSettings];
    _settings.appearance = [NSAppearance appearanceNamed:NSAppearanceNameAqua];
    [self snapshotSettings:@"general.png"];
    [self windowDidBecomeKey:[NSNotification notificationWithName:NSWindowDidBecomeKeyNotification
                                                           object:_settings]];
    if (!_editing || _window.visible || _timer || _link)
        abort();
    [self press:25];
    if (!_scene.pulse || _scene.index != 0)
        abort();
    [self press:42];
    [self press:52];
    [self press:62];
    NSSwitch *rate = [_panel viewWithTag:70];
    rate.state = NSControlStateValueOff;
    [self press:70];
    [self press:31];
    if (!_limit60 || [(NSControl *)[_panel viewWithTag:62] isEnabled])
        abort();
    [self press:11];
    for (uint32_t i = 0; i < ink_action_count(); i++) {
        [self press:100 + i];
        if (!_scene.pulse || _scene.index != i)
            abort();
        if (ink_disable(i))
            [self press:72];
    }
    [self press:105];
    [_scene show:ink_action(5, .48)];
    [self snapshotSettings:@"edge.png"];
    [self press:110];
    [self press:21];
    [_scene show:ink_action(10, .62)];
    _settings.appearance = [NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
    [self snapshotSettings:@"gallery.png"];
    [self press:24];
    [self press:22];
    [self press:23];
    [self press:12];
    [self snapshotSettings:@"hidden.png"];
    [_exclusions addObject:@"com.apple.TextEdit"];
    [self saveExclusions];
    [self snapshotSettings:@"list.png"];
    [self press:80];
    [self loadPreferences];
    BOOL saved =
        _limit60 && _size == 2 &&
        (_flags & (Playful | Snappy | LongFade | 0x7e00)) == (Playful | Snappy | LongFade | 0x7e00) &&
        _exclusions.count == 0 && [_defaults boolForKey:@"night"] && _scene.index == 10;
    [self suspend:[NSNotification notificationWithName:NSWorkspaceScreensDidSleepNotification
                                                object:nil]];
    [self suspend:[NSNotification notificationWithName:NSWorkspaceSessionDidResignActiveNotification
                                                object:nil]];
    [self resume:[NSNotification notificationWithName:NSWorkspaceScreensDidWakeNotification object:nil]];
    if (!_asleep)
        abort();
    [self resume:[NSNotification notificationWithName:NSWorkspaceSessionDidBecomeActiveNotification
                                               object:nil]];
    if (_asleep)
        abort();
    [self setPaused:YES timed:YES];
    NSTimer *wake = _snooze;
    BOOL timed = _snooze.valid && fabs(_snooze.fireDate.timeIntervalSinceNow - 900) < 1;
    [self endSnooze:wake];
    timed &= !_snooze && !(_flags & Paused);
    [self setPaused:YES timed:NO];
    [self endSnooze:wake];
    timed &= (_flags & Paused) != 0;
    [_scene follow:210];
    NSTimer *pulse = _scene.pulse;
    [_settings close];
    BOOL closed = !pulse.valid && !_settings && !_scene && !_editing;
    [_defaults removePersistentDomainForName:suite];
    [self listen:NO];
    printf("settings,saved,%d,timed,%d,closed,%d,actions,%u\n", saved, timed, closed,
           ink_action_count());
    if (!saved || !timed || !closed)
        abort();
    [NSApp terminate:nil];
}

// Exercise the production display link and deadline handoff on a small
// controlled path. The pointer, foreground app and user defaults are untouched.
- (void)testRefresh:(BOOL)adaptive {
    NSScreen *s = NSScreen.mainScreen;
    BOOL slower = getenv("INK_SLOW_SCREEN") != NULL;
    for (NSScreen *device in NSScreen.screens)
        if (slower ? device.maximumFramesPerSecond < s.maximumFramesPerSecond
                   : device.maximumFramesPerSecond > s.maximumFramesPerSecond)
            s = device;
    _display = s;
    _limit60 = !adaptive;
    NSInteger hz = adaptive ? s.maximumFramesPerSecond : 60;
    _cadence = hz >= 120 ? Fast120 : hz >= 90 ? Fast90 : 0;
    NSRect area = s.visibleFrame;
    InkInput base = {.left = NSMinX(area),
                     .top = -NSMaxY(area),
                     .right = NSMaxX(area),
                     .bottom = -NSMinY(area),
                     .scale = 1,
                     .size = 1,
                     .flags = Inhibited};
    InkOutput empty;
    ink_tick(_pet, &base, &empty);
    base.flags = _cadence;
    double t0 = clockNow();
    __block double last = 0, peak = 0;
    __block int count = 0, late = 0, bad = 0, linked = 0;
    struct rusage begin = {0};
    getrusage(RUSAGE_SELF, &begin);
    __weak InkHost *weakSelf = self;
    _drive = ^{
        InkHost *h = weakSelf;
        if (!h)
            return;
        InkInput i = base;
        i.now = clockNow() - t0;
        i.x = base.right - 267 + 128 * sin(3.3 * i.now) + 22 * sin(7.7 * i.now);
        i.y = base.top + 166 + 55 * cos(4.1 * i.now);
        InkOutput o;
        ink_tick(h->_pet, &i, &o);
        [h present:o screen:s];
        if (o.alpha &&
            ((fmax(o.x - i.x, i.x - o.x - o.side) < 48 && fmax(o.y - i.y, i.y - o.y - o.side) < 20) ||
             !h->_window.ignoresMouseEvents || h->_window.keyWindow))
            bad++;
        if (i.now - last > .025)
            late++;
        peak = fmax(peak, i.now - last);
        last = i.now;
        count++;
        if (h->_link)
            linked++;
        [h planFrame:o.next_ms];
    };
    _drive();
    [NSTimer
        scheduledTimerWithTimeInterval:8
                               repeats:NO
                                 block:^(NSTimer *timer) {
                                     double elapsed = clockNow() - t0;
                                     struct rusage end = {0};
                                     getrusage(RUSAGE_SELF, &end);
                                     double dt = (end.ru_utime.tv_sec + end.ru_stime.tv_sec -
                                                  begin.ru_utime.tv_sec - begin.ru_stime.tv_sec) +
                                                 (end.ru_utime.tv_usec + end.ru_stime.tv_usec -
                                                  begin.ru_utime.tv_usec - begin.ru_stime.tv_usec) *
                                                     1e-6;
                                     struct rusage_info_v2 mem = {0};
                                     proc_pid_rusage(getpid(), RUSAGE_INFO_V2, (rusage_info_t *)&mem);
                                     self->_drive = nil;
                                     [self schedule:0];
                                     [self hide];
                                     printf("adaptive,%d,max,%ld,seconds,%.3f,samples,%d,linked,%d,"
                                            "cadence,%.2f,late,%d,peak_ms,%.3f,bad,%d,cpu_pct,%.3f,"
                                            "footprint,%.3f,stopped,%d\n",
                                            adaptive, (long)s.maximumFramesPerSecond, elapsed, count,
                                            linked, count / elapsed, late, peak * 1000, bad,
                                            100. * dt / elapsed, mem.ri_phys_footprint / 1048576.,
                                            !self->_link && !self->_fixed && !self->_timer);
                                     if (!adaptive)
                                         [self testRefresh:YES];
                                     else
                                         [NSApp terminate:nil];
                                 }];
}
