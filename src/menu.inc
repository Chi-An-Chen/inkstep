// The status item is the only interactive surface. The kitten never accepts
// clicks. An original monochrome face follows the system menu bar tint.
- (void)refreshIcon {
    BOOL paused = (_flags & Paused) != 0;
    NSImage *icon = [NSImage
         imageWithSize:NSMakeSize(20, 18)
               flipped:NO
        drawingHandler:^BOOL(NSRect r) {
            NSBezierPath *cat = [NSBezierPath bezierPath];
            [cat moveToPoint:NSMakePoint(1.4, 8)];
            [cat lineToPoint:NSMakePoint(1.9, 16.3)];
            [cat curveToPoint:NSMakePoint(3.35, 16.9)
                controlPoint1:NSMakePoint(1.94, 17.24)
                controlPoint2:NSMakePoint(2.53, 17.6)];
            [cat lineToPoint:NSMakePoint(6.6, 14.3)];
            [cat curveToPoint:NSMakePoint(13.4, 14.3)
                controlPoint1:NSMakePoint(9, 15.1)
                controlPoint2:NSMakePoint(11, 15.1)];
            [cat lineToPoint:NSMakePoint(16.65, 16.9)];
            [cat curveToPoint:NSMakePoint(18.1, 16.3)
                controlPoint1:NSMakePoint(17.47, 17.6)
                controlPoint2:NSMakePoint(18.06, 17.24)];
            [cat lineToPoint:NSMakePoint(18.6, 8)];
            [cat curveToPoint:NSMakePoint(1.4, 8)
                controlPoint1:NSMakePoint(19, -1.1)
                controlPoint2:NSMakePoint(1, -1.1)];
            [cat closePath];
            [NSColor.blackColor setFill];
            [cat fill];
            for (int j = 0; j < 2; j++) {
                CGFloat x = 6.6 + 6.8 * j;
                NSBezierPath *eye =
                    [NSBezierPath bezierPathWithOvalInRect:paused ? NSMakeRect(x - 2, 7.5, 4, 1.25)
                                                                  : NSMakeRect(x - 2.2, 5.8, 4.4, 4.7)];
                [NSGraphicsContext saveGraphicsState];
                NSGraphicsContext.currentContext.compositingOperation = NSCompositingOperationClear;
                [eye fill];
                [NSGraphicsContext restoreGraphicsState];
                if (!paused)
                    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(x - 0.8, 7.3, 2.25, 2.5)] fill];
            }
            return YES;
        }];
    icon.template = YES;
    _status.button.image = icon;
    _status.button.toolTip = paused ? @"Inkstep · 已暫停" : @"Inkstep · 黑貓游標";
    [_status.button setAccessibilityLabel:@"Inkstep"];
}
- (void)setupMenu {
    _status = [NSStatusBar.systemStatusBar statusItemWithLength:NSSquareStatusItemLength];
    [self refreshIcon];
    _menu = [[NSMenu alloc] initWithTitle:@"Inkstep"];
    _menu.delegate = self;
    _menu.autoenablesItems = NO;
    [self menuNeedsUpdate:_menu];
    _status.menu = _menu;
}
- (void)openMenu {
    [_status.button performClick:nil];
}
- (NSMenuItem *)add:(NSString *)title tag:(NSInteger)tag checked:(BOOL)checked {
    NSMenuItem *item = [_menu addItemWithTitle:title action:@selector(choose:) keyEquivalent:@""];
    item.target = self;
    item.tag = tag;
    item.state = checked ? NSControlStateValueOn : NSControlStateValueOff;
    return item;
}
- (void)menuWillOpen:(NSMenu *)menu {
    _menuOpen = YES;
    [self schedule:0];
    [self hide];
}
- (void)menuNeedsUpdate:(NSMenu *)menu {
    [menu removeAllItems];
    [menu addItem:[NSMenuItem sectionHeaderWithTitle:@"Inkstep   ·   黑貓游標"]];
    BOOL paused = (_flags & Paused) != 0;
    BOOL playful = (_flags & Playful) != 0;
    [self add:paused ? @"繼續跟隨" : @"暫停跟隨" tag:1 checked:NO];
    NSMenuItem *demo = [self add:_preview ? @"停止試演" : @"試演所有動作   ·   14 秒" tag:2 checked:NO];
    demo.enabled = !paused && !_excluded && !_blockedBySpace;
    [menu addItem:NSMenuItem.separatorItem];
    [menu addItem:[NSMenuItem sectionHeaderWithTitle:@"互動"]];
    [self add:@"輕巧   ·   閱讀時淡出" tag:3 checked:!playful];
    [self add:@"活潑   ·   翻滾、洗臉、打盹" tag:4 checked:playful];
    [menu addItem:NSMenuItem.separatorItem];
    [menu addItem:[NSMenuItem sectionHeaderWithTitle:@"大小"]];
    [self add:@"小" tag:5 checked:_size == 0];
    [self add:@"標準" tag:6 checked:_size == 1];
    [self add:@"大" tag:7 checked:_size == 2];
    [menu addItem:NSMenuItem.separatorItem];
    if (_activeApp && _activeName) {
        NSMenuItem *item = [self add:[NSString stringWithFormat:@"在 %@ 隱藏", _activeName]
                                 tag:9
                             checked:_excluded];
        item.representedObject = _activeApp;
    }
    [self add:@"結束 Inkstep" tag:8 checked:NO].keyEquivalent = @"q";
}
- (void)menuDidClose:(NSMenu *)menu {
    _menuOpen = NO;
    if (!(_flags & Paused) && !_excluded)
        [self schedule:45];
}
- (void)choose:(NSMenuItem *)item {
    uint32_t command = 0;
    switch (item.tag) {
    case 1:
        _flags ^= Paused;
        command = Cancel;
        [self listen:!(_flags & Paused)];
        [self refreshIcon];
        break;
    case 2:
        command = _preview ? Cancel : Preview;
        break;
    case 3:
    case 4:
        _flags = (_flags & ~Playful) | (item.tag == 4 ? Playful : 0);
        [NSUserDefaults.standardUserDefaults setBool:(_flags & Playful) != 0 forKey:@"playful"];
        break;
    case 5:
    case 6:
    case 7:
        _size = (uint32_t)(item.tag - 5);
        [NSUserDefaults.standardUserDefaults setInteger:_size forKey:@"size"];
        break;
    case 8:
        [NSApp terminate:nil];
        return;
    case 9: {
        NSString *key = item.representedObject;
        if ([_exclusions containsObject:key])
            [_exclusions removeObject:key];
        else
            [_exclusions addObject:key];
        [NSUserDefaults.standardUserDefaults setObject:_exclusions.allObjects forKey:@"excludedApps"];
        [self frontAppChanged:nil];
        command = Cancel;
        break;
    }
    }
    // A native menu can deliver its action during tracking. Read the pointer
    // after the menu has closed, avoiding a spurious click at the menu item.
    dispatch_async(dispatch_get_main_queue(), ^{
        [self tick:command event:nil];
    });
}
