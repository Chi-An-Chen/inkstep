// The menu and the window write the same in-memory preferences. A snooze
// and any display cadence hints belong to this session only.
- (void)loadPreferences {
    [_defaults registerDefaults:@{@"size" : @1, @"playful" : @NO, @"excludedApps" : @[]}];
    _size = (uint32_t)MIN(MAX([_defaults integerForKey:@"size"], 0), 2);
    _flags = ([_defaults boolForKey:@"playful"] ? Playful : 0) |
             ([_defaults integerForKey:@"tuning"] & Options);
    if ((_flags & (Soft | Snappy)) == (Soft | Snappy))
        _flags &= ~(Soft | Snappy);
    if ((_flags & (ShortFade | LongFade)) == (ShortFade | LongFade))
        _flags &= ~(ShortFade | LongFade);
    _limit60 = [_defaults boolForKey:@"limit60"];
    _exclusions = [NSMutableSet setWithArray:[_defaults stringArrayForKey:@"excludedApps"] ?: @[]];
}
- (void)savePreferences {
    [_defaults setBool:(_flags & Playful) != 0 forKey:@"playful"];
    [_defaults setInteger:_size forKey:@"size"];
    [_defaults setInteger:_flags & Options forKey:@"tuning"];
    [_defaults setBool:_limit60 forKey:@"limit60"];
    _areaExpires = 0;
    if (_scene) {
        _scene.options = _flags;
        _scene.sizeIndex = _size;
        [self drawPage];
    }
}
- (void)saveExclusions {
    [_defaults setObject:_exclusions.allObjects forKey:@"excludedApps"];
    [self frontAppChanged:nil];
    if (_page == 2 && _scene) {
        NSPoint origin = _appList.contentView.bounds.origin;
        [self drawPage];
        if (_appList) {
            origin.y = MIN(origin.y, MAX(0, NSHeight(_appList.documentView.frame) -
                                                NSHeight(_appList.contentView.bounds)));
            [_appList.contentView scrollToPoint:origin];
            [_appList reflectScrolledClipView:_appList.contentView];
        }
    }
}
- (void)setPaused:(BOOL)paused timed:(BOOL)timed {
    [_snooze invalidate];
    _snooze = nil;
    if (paused)
        _flags |= Paused;
    else
        _flags &= ~Paused;
    if (paused && timed) {
        _snooze = [NSTimer timerWithTimeInterval:15 * 60
                                          target:self
                                        selector:@selector(endSnooze:)
                                        userInfo:nil
                                         repeats:NO];
        [NSRunLoop.mainRunLoop addTimer:_snooze forMode:NSRunLoopCommonModes];
    }
    [self listen:!paused];
    [self refreshIcon];
    if (paused)
        [self hide];
}
- (void)endSnooze:(NSTimer *)timer {
    if (timer != _snooze)
        return;
    [self setPaused:NO timed:NO];
    [self tick:Cancel event:nil];
}
- (InkKey *)key:(NSString *)label
          frame:(NSRect)rect
           kind:(KeyStyle)kind
            tag:(NSInteger)tag
             on:(BOOL)on
             in:(NSView *)pane {
    InkKey *key = [[InkKey alloc] initWithFrame:rect];
    key.bordered = NO;
    key.title = label;
    key.kind = kind;
    key.chosen = on;
    key.tag = tag;
    key.target = self;
    key.action = @selector(changeSetting:);
    key.accessibilityLabel = label;
    if (on)
        key.accessibilityValue = @"已選取";
    [pane addSubview:key];
    return key;
}
- (void)label:(NSString *)s
            x:(CGFloat)x
            y:(CGFloat)y
        width:(CGFloat)w
         size:(CGFloat)pt
           in:(NSView *)pane {
    NSTextField *t = [NSTextField labelWithString:s];
    t.textColor = pt >= 14 ? NSColor.labelColor : NSColor.secondaryLabelColor;
    t.font = [NSFont systemFontOfSize:pt weight:pt >= 14 ? NSFontWeightMedium : NSFontWeightRegular];
    t.frame = NSMakeRect(x, y, w, ceil(pt * 1.6));
    t.lineBreakMode = NSLineBreakByTruncatingTail;
    [pane addSubview:t];
}
- (void)rule:(CGFloat)y {
    NSBox *b = [[NSBox alloc] initWithFrame:NSMakeRect(30, y, 408, 1)];
    b.boxType = NSBoxSeparator;
    [_panel addSubview:b];
}
- (void)picks:(NSArray<NSString *> *)names
      current:(NSUInteger)selected
            y:(CGFloat)y
         base:(NSInteger)tag
      enabled:(BOOL)enabled {
    InkBar *bar = [[InkBar alloc] initWithFrame:NSMakeRect(168, y, 270, 35)];
    [_panel addSubview:bar];
    for (NSUInteger i = 0; i < names.count; i++) {
        InkKey *k = [self key:names[i]
                        frame:NSMakeRect(90 * i, 0, 90, 35)
                         kind:Pick
                          tag:tag + i
                           on:selected == i
                           in:bar];
        k.enabled = enabled;
    }
}
- (void)toggle:(NSString *)title on:(BOOL)on y:(CGFloat)y tag:(NSInteger)tag {
    NSSwitch *s = [NSSwitch new];
    [s sizeToFit];
    [s setFrameOrigin:NSMakePoint(438 - NSWidth(s.frame), y)];
    s.tag = tag;
    s.state = on ? NSControlStateValueOn : NSControlStateValueOff;
    s.target = self;
    s.action = @selector(changeSetting:);
    s.accessibilityLabel = title;
    [_panel addSubview:s];
}
- (void)drawGeneral {
    BOOL playful = (_flags & Playful) != 0;
    [self label:@"相處方式" x:30 y:87 width:300 size:15 in:_panel];
    InkKey *quiet = [self key:@"輕巧"
                        frame:NSMakeRect(30, 119, 198, 75)
                         kind:Card
                          tag:30
                           on:!playful
                           in:_panel];
    quiet.symbol = @"leaf";
    quiet.detail = @"停下閱讀時悄悄淡出";
    InkKey *play = [self key:@"活潑"
                       frame:NSMakeRect(240, 119, 198, 75)
                        kind:Card
                         tag:31
                          on:playful
                          in:_panel];
    play.symbol = @"pawprint.fill";
    play.detail = @"玩手勢，陪你打盹";
    [self label:@"小貓大小" x:30 y:227 width:130 size:14 in:_panel];
    [self picks:@[ @"小", @"標準", @"大" ] current:_size y:220 base:40 enabled:YES];
    [self label:@"跟隨手感" x:30 y:286 width:130 size:14 in:_panel];
    [self picks:@[ @"輕柔", @"自然", @"俐落" ]
        current:(_flags & Soft     ? 0
                 : _flags & Snappy ? 2
                                   : 1)
              y:279
           base:50
        enabled:YES];
    [self label:@"停留後淡出" x:30 y:345 width:130 size:14 in:_panel];
    [self picks:@[ @"1.5 秒", @"3 秒", @"6 秒" ]
        current:(_flags & ShortFade  ? 0
                 : _flags & LongFade ? 2
                                     : 1)
              y:338
           base:60
        enabled:!playful];
    if (playful)
        [self label:@"活潑模式下，牠會留在身邊休息" x:170 y:380 width:275 size:12 in:_panel];
    [self rule:407];
    [self label:@"配合螢幕更新率" x:30 y:427 width:300 size:14 in:_panel];
    [self label:_limit60 ? @"移動時最高 60 Hz，休息時自動降速" : @"移動時最高 120 Hz，休息時自動降速"
              x:30
              y:453
          width:358
           size:12
             in:_panel];
    [self toggle:@"配合螢幕更新率" on:!_limit60 y:436 tag:70];
    [self rule:494];
    [self label:@"設定會自動儲存在這台 Mac" x:30 y:514 width:270 size:12 in:_panel];
    [self key:@"恢復預設值" frame:NSMakeRect(353, 505, 94, 36) kind:Link tag:71 on:NO in:_panel];
}
- (void)drawGallery {
    for (uint32_t i = 0; i < ink_action_count(); i++) {
        InkKey *key = [self key:actionText(i, NO)
                          frame:NSMakeRect(30 + 83 * (i % 5), 90 + 93 * (i / 5), 76, 85)
                           kind:Tile
                            tag:100 + i
                             on:i == _scene.index
                             in:_panel];
        key.image = portrait(_pet, ink_action(i, .47 * ink_duration(i)));
        key.toolTip = actionText(i, YES);
    }
    [self rule:388];
    uint32_t idx = _scene.index, bit = ink_disable(idx);
    NSString *name = actionText(idx, NO);
    [self label:bit ? [NSString stringWithFormat:@"讓「%@」在桌面觸發", name]
                    : [NSString stringWithFormat:@"%@  ·  自然動作", name]
              x:30
              y:410
          width:336
           size:14
             in:_panel];
    if (bit)
        [self toggle:name on:!(_flags & bit) y:407 tag:72];
    NSString *info = @"由小貓自己決定何時出現。";
    if (idx == 6)
        info = @"兩種模式下，停下腳步時都會出現。";
    else if (idx == 1)
        info = @"輕巧模式可用左鍵和中鍵。關閉後也會停用跳躍。";
    else if (!(_flags & Playful))
        info = @"目前是輕巧模式。改用活潑，牠才會在桌面做這個動作。";
    else if (bit)
        info = @"只影響桌面互動，關閉後仍可以在窗台試播。";
    [self label:info x:30 y:443 width:410 size:12 in:_panel];
    [self rule:494];
    [self label:@"點選小貓，看看怎麼逗牠玩" x:30 y:514 width:325 size:12 in:_panel];
    if (!(_flags & Playful) && ink_playful_only(idx))
        [self key:@"切換成活潑" frame:NSMakeRect(350, 505, 94, 36) kind:Link tag:31 on:NO in:_panel];
}
- (void)drawHidden {
    [self label:@"使用這些 App 時隱藏小貓" x:30 y:94 width:400 size:17 in:_panel];
    [self label:@"切換到其他 App 後，移動滑鼠就能再見到牠。" x:30 y:127 width:409 size:13 in:_panel];
    [self rule:168];
    if (!_exclusions.count) {
        NSImageView *icon =
            [NSImageView imageViewWithImage:[NSImage imageWithSystemSymbolName:@"eye.slash"
                                                      accessibilityDescription:nil]];
        icon.symbolConfiguration =
            [NSImageSymbolConfiguration configurationWithPointSize:32 weight:NSFontWeightRegular];
        icon.contentTintColor = NSColor.secondaryLabelColor;
        icon.frame = NSMakeRect(204, 260, 60, 48);
        [_panel addSubview:icon];
        [self label:@"還沒有要隱藏的 App" x:175 y:325 width:230 size:14 in:_panel];
    } else {
        NSScrollView *scroll = [[NSScrollView alloc] initWithFrame:NSMakeRect(26, 178, 423, 295)];
        _appList = scroll;
        scroll.hasVerticalScroller = YES;
        scroll.drawsBackground = NO;
        InkPane *list = [[InkPane alloc] initWithFrame:NSMakeRect(0, 0, 406, _exclusions.count * 56)];
        scroll.documentView = list;
        [_panel addSubview:scroll];
        int y = 0;
        for (NSString *key in
             [_exclusions.allObjects sortedArrayUsingSelector:@selector(localizedStandardCompare:)]) {
            NSURL *url = [NSWorkspace.sharedWorkspace URLForApplicationWithBundleIdentifier:key];
            NSString *name = url ? [NSFileManager.defaultManager displayNameAtPath:url.path]
                                       .stringByDeletingPathExtension
                                 : key;
            NSImage *im = url ? [NSWorkspace.sharedWorkspace iconForFile:url.path]
                              : [NSImage imageWithSystemSymbolName:@"app" accessibilityDescription:nil];
            NSImageView *icon = [NSImageView imageViewWithImage:im];
            icon.frame = NSMakeRect(4, y + 10, 34, 34);
            [list addSubview:icon];
            [self label:name x:50 y:y + 6 width:274 size:14 in:list];
            [self label:key x:50 y:y + 28 width:274 size:12 in:list];
            InkKey *remove = [self key:@"移除"
                                 frame:NSMakeRect(334, y + 9, 64, 36)
                                  kind:Link
                                   tag:80
                                    on:NO
                                    in:list];
            remove.identifier = key;
            remove.accessibilityLabel = [@"移除 " stringByAppendingString:name];
            y += 56;
        }
    }
    [self rule:483];
    [self label:@"也能從選單列直接隱藏目前的 App" x:30 y:512 width:272 size:12 in:_panel];
    NSButton *add = [NSButton buttonWithTitle:@"＋ 加入 App…" target:self action:@selector(addApp:)];
    add.frame = NSMakeRect(315, 499, 128, 39);
    [_panel addSubview:add];
}
- (void)addApp:(id)sender {
    NSOpenPanel *dialog = [NSOpenPanel openPanel];
    dialog.allowedContentTypes = @[ UTTypeApplicationBundle ];
    dialog.allowsMultipleSelection = YES;
    dialog.directoryURL = [NSURL fileURLWithPath:@"/Applications" isDirectory:YES];
    dialog.prompt = @"加入";
    [dialog beginSheetModalForWindow:_settings
                   completionHandler:^(NSModalResponse r) {
                       if (r != NSModalResponseOK)
                           return;
                       for (NSURL *url in dialog.URLs) {
                           NSString *key = [NSBundle bundleWithURL:url].bundleIdentifier;
                           if (key.length && ![key isEqual:NSBundle.mainBundle.bundleIdentifier])
                               [self->_exclusions addObject:key];
                       }
                       [self saveExclusions];
                   }];
}
- (void)drawPage {
    if (!_panel)
        return;
    NSInteger focused = [_settings.firstResponder isKindOfClass:InkKey.class]
                            ? [(InkKey *)_settings.firstResponder tag]
                            : -1;
    _panel.subviews = @[];
    NSArray *tabs = @[ @"偏好設定", @"動作圖鑑", @"隱藏清單" ];
    [self rule:66];
    for (NSInteger i = 0; i < 3; i++)
        [self key:tabs[i]
            frame:NSMakeRect(24 + i * 115, 17, 95, 50)
             kind:Tab
              tag:10 + i
               on:i == _page
               in:_panel];
    switch (_page) {
    case 0:
        [self drawGeneral];
        break;
    case 1:
        [self drawGallery];
        break;
    case 2:
        [self drawHidden];
        break;
    }
    if (focused >= 0 && [_panel viewWithTag:focused])
        [_settings makeFirstResponder:[_panel viewWithTag:focused]];
}
- (void)changeSetting:(NSControl *)sender {
    NSInteger tag = sender.tag;
    if (tag >= 10 && tag <= 12) {
        _page = tag - 10;
        [self drawPage];
        return;
    }
    if (tag == 25) {
        [_scene cuddle];
        if (_page == 1)
            [self drawPage];
        return;
    }
    if (tag == 21) {
        _scene.night = !_scene.night;
        [_defaults setBool:_scene.night forKey:@"night"];
        ((InkKey *)sender).symbol = _scene.night ? @"sun.max.fill" : @"moon.stars.fill";
        _scene.needsDisplay = YES;
        sender.needsDisplay = YES;
        return;
    }
    if ((tag >= 22 && tag <= 24) || tag >= 100) {
        uint32_t count = ink_action_count();
        _scene.index = tag >= 100 ? (uint32_t)(tag - 100) : (_scene.index + count + tag - 23) % count;
        _scene.needsDisplay = YES;
        [_scene replay];
        if (_page == 1)
            [self drawPage];
        return;
    }
    if (tag == 80) {
        [_exclusions removeObject:sender.identifier];
        [self saveExclusions];
        return;
    }
    if (tag == 71) {
        NSAlert *alert = [NSAlert new];
        alert.messageText = @"恢復小貓的預設設定？";
        alert.informativeText = @"跟隨、大小、動作和更新率都會重設。隱藏清單和窗景會保留。";
        [alert addButtonWithTitle:@"恢復預設值"];
        [alert addButtonWithTitle:@"取消"];
        [alert beginSheetModalForWindow:_settings
                      completionHandler:^(NSModalResponse r) {
                          if (r != NSAlertFirstButtonReturn)
                              return;
                          self->_flags &= ~(Playful | Options);
                          self->_size = 1;
                          self->_limit60 = NO;
                          [self savePreferences];
                          [self->_scene rest];
                      }];
        return;
    }
    switch (tag) {
    case 30:
    case 31:
        _flags = (_flags & ~Playful) | (tag == 31 ? Playful : 0);
        break;
    case 40:
    case 41:
    case 42:
        _size = (uint32_t)(tag - 40);
        break;
    case 50:
    case 51:
    case 52:
        _flags = (_flags & ~(Soft | Snappy)) | (tag == 50 ? Soft : tag == 52 ? Snappy : 0);
        break;
    case 60:
    case 61:
    case 62:
        _flags = (_flags & ~(ShortFade | LongFade)) | (tag == 60 ? ShortFade : tag == 62 ? LongFade : 0);
        break;
    case 70:
        _limit60 = ((NSSwitch *)sender).state == NSControlStateValueOff;
        break;
    case 72:
        _flags ^= ink_disable(_scene.index);
        break;
    default:
        return;
    }
    [self savePreferences];
    if (tag >= 50 && tag <= 52)
        [_scene follow:NSMidX(_scene.cat.frame) > 155 ? 72 : 238];
    else if (tag >= 40 && tag <= 42)
        [_scene rest];
    else if (tag == 31)
        [_scene replay];
}
- (void)buildSettings {
    _settings =
        [[InkSettings alloc] initWithContentRect:NSMakeRect(0, 0, 788, 560)
                                       styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable |
                                                 NSWindowStyleMaskFullSizeContentView
                                         backing:NSBackingStoreBuffered
                                           defer:NO];
    _settings.releasedWhenClosed = NO;
    _settings.delegate = self;
    _settings.title = @"Inkstep 設定";
    _settings.titleVisibility = NSWindowTitleHidden;
    _settings.titlebarAppearsTransparent = YES;
    _settings.movableByWindowBackground = YES;
    _settings.acceptsMouseMovedEvents = YES;
    [_settings standardWindowButton:NSWindowZoomButton].hidden = YES;
    [_settings standardWindowButton:NSWindowMiniaturizeButton].hidden = YES;
    _scene = [[InkScene alloc] initWithFrame:NSMakeRect(0, 0, 320, 560)];
    _scene.cat.tag = 25;
    _scene.cat.target = self;
    _scene.cat.action = @selector(changeSetting:);
    _scene.pet = _pet;
    _scene.night = [_defaults boolForKey:@"night"];
    _scene.sizeIndex = _size;
    _scene.options = _flags;
    [_settings.contentView addSubview:_scene];
    InkKey *sky = [self key:@"切換日夜"
                      frame:NSMakeRect(256, 46, 36, 36)
                       kind:Round
                        tag:21
                         on:NO
                         in:_scene];
    sky.symbol = _scene.night ? @"sun.max.fill" : @"moon.stars.fill";
    NSArray *titles = @[ @"上一個動作", @"重播動作", @"下一個動作" ];
    NSArray *symbols = @[ @"chevron.left", @"arrow.clockwise", @"chevron.right" ];
    for (NSInteger i = 0; i < 3; i++) {
        InkKey *b = [self key:titles[i]
                        frame:NSMakeRect(88 + i * 54, 500, 36, 36)
                         kind:Round
                          tag:22 + i
                           on:NO
                           in:_scene];
        b.symbol = symbols[i];
        b.toolTip = titles[i];
    }
    [_scene rest];
    _panel = [[InkPane alloc] initWithFrame:NSMakeRect(320, 0, 468, 560)];
    [_settings.contentView addSubview:_panel];
    [self drawPage];
}
- (void)showSettings {
    if (!_settings) {
        [self buildSettings];
        [_settings center];
    }
    [NSApp activate];
    [_settings makeKeyAndOrderFront:nil];
}
- (void)windowDidBecomeKey:(NSNotification *)n {
    if (n.object != _settings)
        return;
    _editing = YES;
    [self listen:NO];
    [self hide];
    InkInput stop = {.flags = Inhibited, .scale = 1, .right = 1000, .bottom = 1000};
    InkOutput ignored;
    ink_tick(_pet, &stop, &ignored);
    _preview = NO;
}
- (void)windowDidResignKey:(NSNotification *)n {
    if (n.object != _settings)
        return;
    [_scene rest];
    if (_settings.attachedSheet)
        return;
    _editing = NO;
    [self frontAppChanged:nil];
}
- (void)windowWillClose:(NSNotification *)n {
    if (n.object != _settings)
        return;
    [_scene rest];
    _editing = NO;
    _settings.delegate = nil;
    _settings = nil;
    _scene = nil;
    _panel = nil;
    _page = 0;
    ink_clear(_pet);
    [self frontAppChanged:nil];
}
