// SPDX-License-Identifier: LicenseRef-Inkstep-Artwork
// Copyright (c) 2026 Chi-An-Chen. All rights reserved. See ARTWORK.md.

static NSImage *InkstepMenuIcon(BOOL paused) {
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
    return icon;
}
