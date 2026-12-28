//! Orthographic CPU renderer. The kitten is built from posed 3-D primitives.
//! It runs only when regenerating the artwork, never in the desktop app.
use std::ops::{Add, Div, Mul, Neg, Sub};
#[derive(Debug, Copy, Clone, Default)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        V(self.0 * k, self.1 * k, self.2 * k)
    }
}
impl Div<f32> for V {
    type Output = Self;
    fn div(self, k: f32) -> Self {
        self * (1. / k)
    }
}
impl Neg for V {
    type Output = Self;
    fn neg(self) -> Self {
        self * (-1.)
    }
}
impl V {
    pub fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: Self) -> Self {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn norm(self) -> Self {
        self / self.dot(self).sqrt().max(1e-8)
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
}
pub const O: V = V(0., 0., 0.);
const X: V = V(1., 0., 0.);
const Y: V = V(0., 1., 0.);
const Z: V = V(0., 0., 1.);
pub fn mix(a: V, b: V, t: f32) -> V {
    a * (1. - t) + b * t
}
#[derive(Debug, Copy, Clone)]
pub struct Frame {
    pub p: V,
    pub x: V,
    pub y: V,
    pub z: V,
}
impl Frame {
    pub fn root() -> Self {
        Self {
            p: O,
            x: X,
            y: Y,
            z: Z,
        }
    }
    pub fn apply(self, v: V) -> V {
        self.p + self.rot(v)
    }
    pub fn rot(self, v: V) -> V {
        self.x * v.0 + self.y * v.1 + self.z * v.2
    }
    pub fn at(self, v: V) -> Self {
        Self {
            p: self.apply(v),
            ..self
        }
    }
    pub fn rx(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            y: self.y * c + self.z * s,
            z: self.z * c - self.y * s,
            ..self
        }
    }
    pub fn ry(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            x: self.x * c - self.z * s,
            z: self.z * c + self.x * s,
            ..self
        }
    }
    pub fn rz(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            x: self.x * c + self.y * s,
            y: self.y * c - self.x * s,
            ..self
        }
    }
    pub fn scale(self, k: f32) -> Self {
        Self {
            x: self.x * k,
            y: self.y * k,
            z: self.z * k,
            ..self
        }
    }
}
#[derive(Clone, Copy)]
pub struct Mat {
    color: V,
    unlit: bool,
}
pub const fn flat(c: V) -> Mat {
    Mat {
        color: c,
        unlit: true,
    }
}
pub const fn soft(c: V) -> Mat {
    Mat {
        color: c,
        unlit: false,
    }
}
#[derive(Clone, Copy)]
struct Pixel {
    depth: f32,
    color: V,
}
pub struct Studio {
    w: usize,
    samples: usize,
    pixels: Vec<Pixel>,
    shadow: Vec<u8>,
    unit: f32,
}
impl Studio {
    pub fn new(side: usize, samples: usize) -> Self {
        let w = side * samples;
        Self {
            w,
            samples,
            pixels: vec![
                Pixel {
                    depth: -999.,
                    color: O
                };
                w * w
            ],
            shadow: vec![0; w * w],
            unit: w as f32 / 3.62,
        }
    }
    fn screen(&self, p: V) -> V {
        V(
            self.w as f32 * 0.5 + p.0 * self.unit,
            self.w as f32 * 0.5 - p.1 * self.unit,
            p.2,
        )
    }
    fn bounds(&self, c: f32, r: f32) -> std::ops::Range<usize> {
        (c - r).floor().max(0.) as usize..((c + r).ceil() as usize).min(self.w)
    }
    pub fn shadow(&mut self, center: V, w: f32, h: f32, alpha: f32) {
        let V(cx, cy, _) = self.screen(center);
        let (rx, ry) = (self.unit * w, self.unit * h);
        for y in self.bounds(cy, ry) {
            for x in self.bounds(cx, rx) {
                let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                let a = (alpha * 255. * (1. - d).max(0.).powi(2)) as u8;
                self.shadow[y * self.w + x] = self.shadow[y * self.w + x].max(a);
            }
        }
    }
    /// Analytic intersection of the viewing ray with a posed ellipsoid.
    pub fn oval(&mut self, f: Frame, r: V, mat: Mat) {
        let V(cx, cy, cz) = self.screen(f.p);
        let a = f.x * r.0;
        let b = f.y * r.1;
        let c = f.z * r.2;
        let rx = V(a.0, b.0, c.0).len() * self.unit;
        let ry = V(a.1, b.1, c.1).len() * self.unit;
        let (a, b, c) = (a / a.dot(a), b / b.dot(b), c / c.dot(c));
        let ax = V(a.0, b.0, c.0);
        let ay = V(a.1, b.1, c.1);
        let az = V(a.2, b.2, c.2);
        let aa = az.dot(az);
        for y in self.bounds(cy, ry) {
            let off = ay * ((cy - y as f32 - 0.5) / self.unit);
            for x in self.bounds(cx, rx) {
                let q = off + ax * ((x as f32 + 0.5 - cx) / self.unit);
                let bq = az.dot(q);
                let d = bq * bq - aa * (q.dot(q) - 1.);
                if d <= 0. {
                    continue;
                }
                let t = (d.sqrt() - bq) / aa;
                let p = &mut self.pixels[y * self.w + x];
                if t + cz <= p.depth {
                    continue;
                }
                let n = q + az * t;
                let normal = V(ax.dot(n), ay.dot(n), az.dot(n)).norm();
                *p = Pixel {
                    depth: t + cz,
                    color: shade(normal, mat),
                };
            }
        }
    }
    /// A continuous swept, tapered ribbon of circular or elliptical sections.
    pub fn tube(&mut self, f: Frame, points: [V; 4], r: [f32; 4], flatten: f32, mat: Mat) {
        let [a, b, c, d] = points;
        let steps = (((a - b).len() + (b - c).len() + (c - d).len()) * 38.)
            .ceil()
            .clamp(16., 118.) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let u = 1. - t;
            let radius =
                r[0] * u.powi(3) + 3. * r[1] * u * u * t + 3. * r[2] * u * t * t + r[3] * t.powi(3);
            if radius < 0.0001 {
                continue;
            }
            let pos = a * u.powi(3) + b * (3. * u * u * t) + c * (3. * u * t * t) + d * t.powi(3);
            if i > 0 && radius < 0.054 && flatten > 0.80 {
                let l = (i - 1) as f32 / steps as f32;
                let m = 1. - l;
                let prev =
                    a * m.powi(3) + b * (3. * m * m * l) + c * (3. * m * l * l) + d * l.powi(3);
                self.line(f, pos, prev, radius, mat)
            }
            self.oval(f.at(pos), V(radius, radius, radius * flatten), mat);
        }
    }
    pub fn line(&mut self, f: Frame, a: V, b: V, r: f32, m: Mat) {
        let tangent = (b - a).norm();
        let helper = if tangent.2.abs() < 0.8 { Z } else { X };
        let x = tangent.cross(helper).norm();
        let z = x.cross(tangent);
        self.oval(
            Frame {
                p: f.apply((a + b) * 0.5),
                x: f.rot(x),
                y: f.rot(tangent),
                z: f.rot(z),
            },
            V(r, (b - a).len() * 0.5 + r, r),
            m,
        );
    }
    pub fn finish(self, outline: f32) -> Vec<u8> {
        let n = self.samples;
        let w = self.w;
        let side = w / n;
        let rim = (self.unit * outline).round() as i32;
        let mut alpha = vec![0u8; w * w];
        // Fill a silhouette stroke by expanding only boundary pixels.
        for y in 0..w {
            for x in 0..w {
                let j = y * w + x;
                if self.pixels[j].depth < -900. {
                    continue;
                }
                if x > 0
                    && x + 1 < w
                    && y > 0
                    && y + 1 < w
                    && [j - 1, j + 1, j - w, j + w]
                        .iter()
                        .all(|&q| self.pixels[q].depth > -900.)
                {
                    continue;
                }
                for dy in -rim..=rim {
                    let sy = y as i32 + dy;
                    if sy < 0 || sy >= w as i32 {
                        continue;
                    }
                    let reach = ((rim * rim - dy * dy) as f32).sqrt() as i32;
                    let row = sy as usize * w;
                    alpha[row + x.saturating_sub(reach as usize)
                        ..row + (x + 1 + reach as usize).min(w)]
                        .fill(235);
                }
            }
        }
        let mut out = Vec::with_capacity(side * side * 4);
        let ao = (0.068 * self.unit).round().max(1.) as usize;
        for j in 0..side {
            for i in 0..side {
                let mut sum = O;
                let mut opacity = 0;
                for v in 0..n {
                    for u in 0..n {
                        let x = i * n + u;
                        let y = j * n + v;
                        let at = y * w + x;
                        let p = self.pixels[at];
                        if p.depth > -900. {
                            let mut occl = 0.;
                            if x >= ao && y >= ao && x + ao < w && y + ao < w {
                                for k in [at + ao, at - ao, at + ao * w, at - ao * w] {
                                    occl += ((self.pixels[k].depth - p.depth - 0.045) * 4.)
                                        .clamp(0., 1.);
                                }
                            }
                            sum = sum + p.color * (1. - 0.065 * occl);
                            opacity += 255;
                        } else if alpha[at] > 0 {
                            sum = sum + V(232., 231., 226.);
                            opacity += alpha[at] as usize;
                        } else {
                            let a = self.shadow[at] as usize;
                            sum = sum + V(22., 15., 35.) * (a as f32 / 255.);
                            opacity += a;
                        }
                    }
                }
                let col = sum / (n * n) as f32;
                let a = ((opacity + n * n / 2) / (n * n)) as u8;
                out.extend([
                    (col.2.round() as u8).min(a),
                    (col.1.round() as u8).min(a),
                    (col.0.round() as u8).min(a),
                    a,
                ]);
            }
        }
        out
    }
}
fn shade(n: V, m: Mat) -> V {
    if m.unlit {
        return m.color;
    }
    let light = n.dot(V(-0.45, 0.76, 0.46)).max(0.);
    m.color * (0.64 + 0.49 * light) + V(3., 3., 4.) * (1. - n.2).powi(3)
}
