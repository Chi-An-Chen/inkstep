// SPDX-License-Identifier: LicenseRef-Inkstep-Artwork
// Copyright (c) 2026 Chi-An-Chen. All rights reserved. See ARTWORK.md.

static NSImage *InkstepMenuIcon(BOOL paused) {
    NSImage *icon = [NSImage
         imageWithSize:NSMakeSize(20, 18)
               flipped:NO
        drawingHandler:^BOOL(NSRect r) {
            NSBezierPath *cat = [NSBezierPath bezierPath];
            [cat moveToPoint:NSMakePoint(1.4, 8)];
            [cat lineToPoint:NSMakePoint(1.9, 15.2)];
            [cat curveToPoint:NSMakePoint(3.35, 15.8)
                controlPoint1:NSMakePoint(1.94, 16.14)
                controlPoint2:NSMakePoint(2.53, 16.5)];
            [cat lineToPoint:NSMakePoint(6.6, 13.0)];
            [cat curveToPoint:NSMakePoint(13.4, 13.7)
                controlPoint1:NSMakePoint(9, 13.9)
                controlPoint2:NSMakePoint(11, 14.3)];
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
                CGFloat x = 6.65 + 6.70 * j;
                CGFloat y = 7.05 + 0.6 * j;
                NSBezierPath *eye =
                    [NSBezierPath bezierPathWithOvalInRect:paused ? NSMakeRect(x - 2, y - 0.65, 4, 1.3)
                                                                  : NSMakeRect(x - 2.3, y - 2.35, 4.6, 4.7)];
                [NSGraphicsContext saveGraphicsState];
                NSGraphicsContext.currentContext.compositingOperation = NSCompositingOperationClear;
                [eye fill];
                [NSGraphicsContext restoreGraphicsState];
                if (!paused)
                    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(x - 0.9, y - 0.95, 2.5, 2.65)] fill];
            }
            return YES;
        }];
    icon.template = YES;
    return icon;
}
