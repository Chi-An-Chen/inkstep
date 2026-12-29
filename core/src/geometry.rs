use crate::Input;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pt(pub f64, pub f64);
impl Add for Pt {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Pt(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for Pt {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Pt(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f64> for Pt {
    type Output = Self;
    fn mul(self, t: f64) -> Self {
        Pt(self.0 * t, self.1 * t)
    }
}
impl Div<f64> for Pt {
    type Output = Self;
    fn div(self, t: f64) -> Self {
        Pt(self.0 / t, self.1 / t)
    }
}
impl Pt {
    pub fn len(self) -> f64 {
        self.0.hypot(self.1)
    }
    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    pub fn limit(self, v: f64) -> Self {
        self * (v / self.len().max(v))
    }
    pub fn heading(self) -> f64 {
        self.0.atan2(self.1) * 8. / std::f64::consts::PI
    }
}

// Work in logical units relative to the current display. macOS supplies points
// and scales the image backing itself. Windows supplies pixels and dpi / 96.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct View {
    pub origin: Pt,
    pub wh: Pt,
    pub scale: f64,
    pub side: f64,
}
impl View {
    pub fn from(i: Input) -> Option<(Self, Pt)> {
        let scale = i.scale;
        if !(0.5..=5.).contains(&scale)
            || ![i.left, i.right, i.top, i.bottom, i.x, i.y, i.now]
                .iter()
                .all(|v| v.is_finite())
        {
            return None;
        }
        let origin = Pt(i.left, i.top);
        let wh = (Pt(i.right, i.bottom) - origin) / scale;
        let side = ([56., 76., 100.][i.size.min(2) as usize] * scale).round() / scale;
        if wh.0 < side + 4. || wh.1 < side + 4. {
            return None;
        }
        Some((
            Self {
                origin,
                wh,
                scale,
                side,
            },
            (Pt(i.x, i.y) - origin) / scale,
        ))
    }
    pub fn clamp(self, p: Pt) -> Pt {
        let r = self.side * 0.5 + 1.;
        Pt(p.0.clamp(r, self.wh.0 - r), p.1.clamp(r, self.wh.1 - r))
    }
    pub fn safe(self, cat: Pt, p: Pt) -> bool {
        let d = cat - p;
        let r = self.side * 0.5 + 2.;
        d.0.abs() >= r + 48. || d.1.abs() >= r + 20.
    }
    pub fn peek(self, p: Pt) -> Option<Pt> {
        let r = self.side * 0.5 + 1.;
        if p.0.min(self.wh.0 - p.0) > 6. || p.1.min(self.wh.1 - p.1) < 2. * r + 48. {
            return None;
        }
        let x = if p.0 < self.wh.0 * 0.5 {
            r
        } else {
            self.wh.0 - r
        };
        let q = Pt(x, p.1 - r - 46.);
        (self.safe(q, p) && self.clamp(q) == q).then_some(q)
    }
    pub fn contact(self, p: Pt, q: Pt) -> Option<Pt> {
        let (x, y) = (self.side * 0.5 + 50.25, self.side * 0.5 + 22.25);
        [
            Pt(p.0 + x, q.1),
            Pt(p.0 - x, q.1),
            Pt(q.0, p.1 + y),
            Pt(q.0, p.1 - y),
        ]
        .into_iter()
        .filter(|&r| self.clamp(r) == r)
        .min_by(|a, b| (*a - q).len().total_cmp(&(*b - q).len()))
    }
    /// Closest reachable trailing point, outside a protected rectangle.
    /// Stick to the same side while hovering. At an edge prefer vertical
    /// clearance over bouncing between two sides of the cursor.
    pub fn dock(self, p: Pt, center: Pt, rest: bool, preferred: f64) -> Option<Pt> {
        let r = self.side * 0.5;
        let x = r + if rest { 71. } else { 54. };
        let y = r + if rest { 45. } else { 27. };
        let dx = (center.0 - p.0).clamp(-x, x);
        let dy = (center.1 - p.1).clamp(-y, y);
        let candidates = [
            Pt(preferred * x, if rest { -0.54 * y } else { dy }),
            Pt(-preferred * x, if rest { -0.54 * y } else { dy }),
            Pt(if rest { preferred * 0.52 * x } else { dx }, -y),
            Pt(if rest { preferred * 0.52 * x } else { dx }, y),
        ];
        let mut result = None;
        let mut best = f64::INFINITY;
        for (k, off) in candidates.into_iter().enumerate() {
            let q = self.clamp(p + off);
            if !self.safe(q, p) {
                continue;
            }
            let mut cost = (center - q).len();
            // Tooltip space immediately below a stationary pointer matters most.
            if rest {
                cost += match k {
                    0 => 0.,
                    1 => 32.,
                    2 => 24.,
                    _ => 210.,
                };
            }
            if cost < best {
                result = Some(q);
                best = cost;
            }
        }
        result
    }
}
