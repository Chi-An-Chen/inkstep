// The status item provides quick access. The kitten never accepts
// clicks. An original monochrome face follows the system menu bar tint.
- (void)refreshIcon {
    BOOL paused = (_flags & Paused) != 0;
    NSImage *icon = InkstepMenuIcon(paused);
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
    [self add:@"設定…" tag:10 checked:NO].keyEquivalent = @",";
    [menu addItem:NSMenuItem.separatorItem];
    NSString *resume =
        _snooze
            ? [NSString stringWithFormat:@"繼續跟隨   ·   剩 %ld 分鐘",
                                         (long)MAX(1, ceil(_snooze.fireDate.timeIntervalSinceNow / 60.))]
            : @"繼續跟隨";
    [self add:paused ? resume : @"暫停跟隨" tag:1 checked:NO].representedObject = @(!paused);
    if (!paused)
        [self add:@"暫停 15 分鐘" tag:11 checked:NO];
    NSMenuItem *demo = [self add:_preview ? @"停止試演" : @"試演所有動作   ·   26 秒" tag:2 checked:NO];
    demo.representedObject = @(!_preview);
    demo.enabled = !_editing && !paused && !_excluded && !_blockedBySpace;
    [menu addItem:NSMenuItem.separatorItem];
    [menu addItem:[NSMenuItem sectionHeaderWithTitle:@"互動"]];
    [self add:@"輕巧   ·   閱讀時淡出" tag:3 checked:!playful];
    [self add:@"活潑   ·   討摸、踩奶、打盹" tag:4 checked:playful];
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
    if (!_editing && !(_flags & Paused) && !_excluded && !_blockedBySpace)
        [self schedule:45];
}
- (void)choose:(NSMenuItem *)item {
    uint32_t command = 0;
    switch (item.tag) {
    case 10: {
        dispatch_async(dispatch_get_main_queue(), ^{
            [self showSettings];
        });
        return;
    }
    case 1:
    case 11:
        [self setPaused:item.tag == 11 || [item.representedObject boolValue] timed:item.tag == 11];
        command = Cancel;
        break;
    case 2:
        command = [item.representedObject boolValue] ? Preview : Cancel;
        break;
    case 3:
    case 4:
        _flags = (_flags & ~Playful) | (item.tag == 4 ? Playful : 0);
        [self savePreferences];
        break;
    case 5:
    case 6:
    case 7:
        _size = (uint32_t)(item.tag - 5);
        [self savePreferences];
        [_scene rest];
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
        [self saveExclusions];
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
