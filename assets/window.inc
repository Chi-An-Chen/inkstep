// Inkstep window illustration © Chi-An-Chen. See ARTWORK.md.
// 320 × 560 pt, top-left origin. The backdrop is redrawn only on appearance
// changes. No scrolling layers, page resources or ambient animation loop.
static void wash(NSRect box, unsigned hi, unsigned lo) {
    [[[NSGradient alloc] initWithStartingColor:rgb(hi) endingColor:rgb(lo)] drawInRect:box angle:90];
}
static void dot(double x, double y, double r, NSColor *c) {
    [c setFill];
    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(x - r, y - r, r * 2, r * 2)] fill];
}
static void inkStroke(NSPoint a, NSPoint b, double width, NSColor *c) {
    NSBezierPath *p = [NSBezierPath bezierPath];
    [p moveToPoint:a];
    [p lineToPoint:b];
    [c setStroke];
    p.lineWidth = width;
    p.lineCapStyle = NSLineCapStyleRound;
    [p stroke];
}
static void inkLandscape(BOOL night) {
    wash(NSMakeRect(0, 0, 320, 158), night ? 0x182446 : 0xa9cbeb, night ? 0x485a93 : 0xffdbc8);
    wash(NSMakeRect(0, 158, 320, 200), night ? 0x485a93 : 0xffdbc8, night ? 0xef9297 : 0xff9777);
    // A fine halo and a small scattering of stars.
    NSColor *light = rgb(0xfff5d5);
    for (int i = 0; i < 3; i++)
        dot(90, 212, 74 - i * 15, [light colorWithAlphaComponent:night ? .034 : .11]);
    dot(90, 212, 33, light);
    if (night) {
        for (int i = 1; i <= 44; i++) {
            double x = (i * 107) % 317, y = 18 + ((i * 83 + i * i * 3) % 205);
            if ((x < 235 && y < 123) || (x > 249 && y < 73))
                continue;
            dot(x, y, i % 3 == 0 ? 1.15 : .7, [light colorWithAlphaComponent:.48 + .12 * (i % 5)]);
            if (i % 7 == 0) {
                inkStroke(NSMakePoint(x, y - 4), NSMakePoint(x, y + 4), 1, light);
                inkStroke(NSMakePoint(x - 3, y), NSMakePoint(x + 3, y), 1, light);
            }
        }
    }
    for (int k = 0; k < 6; k++) {
        CGFloat xs[] = {-65, 48, 185, 227, 7, 123}, ys[] = {156, 160, 135, 132, 209, 187},
                ws[] = {105, 30, 69, 129, 80, 31};
        fillBox(NSMakeRect(xs[k], ys[k], ws[k], k % 2 ? 3 : 5), 3,
                [light colorWithAlphaComponent:night ? .09 : .49]);
    }
    if (!night) {
        for (int i = 0; i < 3; i++) {
            double x = 147 + i * 21, y = 199 - (i == 1 ? 15 : 6 * i), r = i == 1 ? 5 : 4;
            inkStroke(NSMakePoint(x - r, y - 2), NSMakePoint(x, y), 1.4, rgb(0x795c65));
            inkStroke(NSMakePoint(x, y), NSMakePoint(x + r, y - 4), 1.4, rgb(0x795c65));
        }
    }
    const int hills[][11] = {{223, 230, 249, 253, 270, 247, 251, 225, 235, 220, 210},
                             {232, 250, 256, 275, 269, 282, 258, 247, 258, 239, 235}};
    for (int k = 0; k < 2; k++) {
        NSBezierPath *p = [NSBezierPath bezierPath];
        [p moveToPoint:NSMakePoint(0, 356)];
        for (int j = 0; j < 11; j++)
            [p lineToPoint:NSMakePoint(32 * j, hills[k][j])];
        [p lineToPoint:NSMakePoint(320, 356)];
        [p closePath];
        [rgb(night ? (k ? 0x4f4e82 : 0x786798) : (k ? 0xc68888 : 0xe4a191)) setFill];
        [p fill];
    }
    NSColor *tower = rgb(night ? 0x373961 : 0x9a7080);
    inkStroke(NSMakePoint(253, 156), NSMakePoint(253, 275), 1.8, tower);
    dot(253, 155, 1.7, night ? light : tower);
    fillBox(NSMakeRect(250, 169, 6, 32), 1, tower);
    for (int i = 0; i < 8; i++) {
        double w = 8 + i * .37, y = 182 + i * 9;
        NSBezierPath *p = [NSBezierPath bezierPath];
        [p moveToPoint:NSMakePoint(253 - w, y)];
        [p lineToPoint:NSMakePoint(253 + w, y)];
        [p lineToPoint:NSMakePoint(251 + w, y + 10)];
        [p lineToPoint:NSMakePoint(255 - w, y + 10)];
        [p closePath];
        [tower setFill];
        [p fill];
        fillBox(NSMakeRect(247, y + 1, 12, 1), 0, [light colorWithAlphaComponent:night ? .75 : .37]);
    }
    fillBox(NSMakeRect(244, 254, 18, 60), 0, tower);
    for (int row = 0; row < 3; row++) {
        unsigned a[] = {0xb07b83, 0x885f75, 0x57465e}, b[] = {0x464771, 0x343958, 0x222b48};
        NSColor *city = rgb(night ? b[row] : a[row]);
        for (int x = -8, i = 0; x < 320; i++) {
            int w = 13 + ((i * 17 + row * 13) % 26), y = 245 + 25 * row + ((i * 61 + row * 21) % 41);
            fillBox(NSMakeRect(x, y, w, 365 - y), 1, city);
            if (i % 3 == 0)
                fillBox(NSMakeRect(x + w * .3, y - 6, w * .4, 7), 1, city);
            for (int c = 4; c < w - 3; c += 6)
                for (int j = y + 6; j < 350; j += 9)
                    if ((i + c + j * 3) % 7 < (night ? 3 : 1))
                        fillBox(NSMakeRect(x + c, j, 3, 4), .5,
                                [light colorWithAlphaComponent:night ? .85 : .47]);
            x += w - 1;
        }
    }
    // Picture rails, a sunlit wood sill and a potted sprig.
    for (int i = 0; i < 2; i++) {
        int x = i ? 313 : 0;
        wash(NSMakeRect(x, 0, 7, 357), night ? 0x242844 : 0x736477, night ? 0x1e233c : 0x544154);
        fillBox(NSMakeRect(i ? 311 : 7, 0, 2, 357), 0, [light colorWithAlphaComponent:.35]);
    }
    wash(NSMakeRect(0, 353, 320, 37), night ? 0x777094 : 0xffcd95, night ? 0x51476c : 0xe5946d);
    fillBox(NSMakeRect(0, 353, 320, 3), 0, [light colorWithAlphaComponent:.45]);
    fillBox(NSMakeRect(0, 390, 320, 170), 0, rgb(0x222139));
    fillBox(NSMakeRect(0, 390, 320, 6), 0, rgb(night ? 0x383253 : 0x7f4a51));
    [rgb(night ? 0x393255 : 0xc27762) setFill];
    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(259, 361, 55, 9)] fill];
    for (int i = 0; i < 5; i++) {
        [NSGraphicsContext saveGraphicsState];
        NSAffineTransform *t = [NSAffineTransform transform];
        [t translateXBy:283 yBy:337];
        [t rotateByDegrees:32 * i - 61];
        [t concat];
        double len = 34 - (i - 2) * (i - 2) * 3;
        [rgb(night ? (i % 2 ? 0x49717c : 0x36505c) : (i % 2 ? 0x619182 : 0x395e5d)) setFill];
        [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(-6, -len, 12, len + 2)] fill];
        [NSGraphicsContext restoreGraphicsState];
    }
    fillBox(NSMakeRect(266, 332, 34, 34), 7, rgb(night ? 0xb78083 : 0xd26c4b));
    fillBox(NSMakeRect(264, 331, 38, 9), 3, rgb(night ? 0xe0a590 : 0xff9964));
    fillBox(NSMakeRect(270, 344, 4, 16), 2, [light colorWithAlphaComponent:.42]);
}
