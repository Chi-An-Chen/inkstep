//! Pure, deterministic mouse-to-animation state machine. No OS calls, clock,
//! networking, keyboard observation or input injection. Pass the next sample
//! on an input edge or after the returned one-shot deadline, whichever is first.
pub mod art;
pub mod demo;
mod geometry;
use art::Clip::{self, *};
use demo::frame;
use geometry::{Pt, View};

pub const PAUSED: u32 = 1;
pub const PLAYFUL: u32 = 2;
pub const INHIBITED: u32 = 4;
/// Native host observed a drag even if the latest pointer sample caught up.
pub const DRAGGING: u32 = 8;
pub const PREVIEW: u32 = 1;
pub const CANCEL: u32 = 2;

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Input {
    /// Monotonic time in seconds. All coordinates are y-down.
    pub now: f64,
    pub x: f64,
    pub y: f64,
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub scale: f64,
    /// bit 0: primary, bit 1: secondary, bit 2: wheel.
    pub buttons: u32,
    /// A signed wheel impulse, once per event (not an accumulated position).
    pub scroll: f64,
    pub size: u32,
    pub flags: u32,
    pub command: u32,
}
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Output {
    pub x: f64,
    pub y: f64,
    pub side: u32,
    pub sprite: u32,
    pub alpha: u8,
    /// Zero means sleep until input, not "run immediately".
    pub next_ms: u32,
    pub preview: bool,
}

#[derive(Debug, Clone, Copy)]
struct Reaction {
    clip: Clip,
    start: f64,
    duration: f64,
    flip: bool,
    anchor: Pt,
}
#[derive(Default)]
struct Shake {
    leg: Pt,
    turns: u8,
    turn_at: f64,
    locked_until: f64,
}
impl Shake {
    fn feed(&mut self, delta: Pt, t: f64) -> bool {
        if t < self.locked_until || delta.len() > 340. {
            self.turns = 0;
            self.leg = Pt::default();
            return false;
        }
        if t - self.turn_at > 0.255 {
            self.turns = 0;
            self.leg = Pt::default();
            self.turn_at = t;
        }
        if self.leg.dot(delta) < -0.53 * self.leg.len() * delta.len() && delta.len() > 2. {
            if self.leg.len() >= 34. {
                self.turns += 1;
                self.turn_at = t;
            }
            self.leg = delta;
        } else {
            self.leg = self.leg + delta
        }
        if self.turns < 4 {
            return false;
        }
        self.locked_until = t + 4.;
        self.turns = 0;
        true
    }
}

/// All mutable tracking state is scoped to one pointer companion.
#[derive(Default)]
pub struct Engine {
    view: Option<View>,
    last: f64,
    previous: Pt,
    meaningful: Pt,
    center: Pt,
    heading: f64,
    travel: f64,
    velocity: Pt,
    running: bool,
    awake_at: f64,
    moved_at: f64,
    still_at: Option<f64>,
    rest_target: Option<Pt>,
    preferred: f64,
    button: u32,
    down_at: f64,
    grip: Pt,
    drag: bool,
    suppressed: Option<Pt>,
    scroll_at: Option<f64>,
    scroll_start: f64,
    reaction: Option<Reaction>,
    last_paw: Option<f64>,
    preview_at: Option<f64>,
    preview_offset: f64,
    shake: Shake,
    parked: bool,
}
impl Engine {
    fn place(&mut self, v: View, p: Pt, t: f64) {
        self.view = Some(v);
        self.last = t;
        self.previous = p;
        self.meaningful = p;
        self.preferred = if p.0 > v.wh.0 * 0.5 { -1. } else { 1. };
        let guess = p + Pt(self.preferred * (v.side * 0.5 + 65.), -42.);
        self.center = v
            .dock(p, guess, true, self.preferred)
            .unwrap_or_else(|| v.clamp(guess));
        self.awake_at = t;
        self.moved_at = t;
        self.still_at = Some(t);
        self.rest_target = Some(self.center);
        self.heading = 0.;
        self.velocity = Pt::default();
        self.running = false;
        self.parked = false;
    }
    fn suppress(&mut self, p: Pt) {
        self.suppressed = Some(p);
        self.reaction = None;
        self.preview_at = None;
        self.velocity = Pt::default();
        self.shake = Shake::default();
    }
    fn act(&mut self, clip: Clip, start: f64, duration: f64, flip: bool, anchor: Pt) {
        self.reaction = Some(Reaction {
            clip,
            start,
            duration,
            flip,
            anchor,
        });
        self.moved_at = start;
    }
    fn edges(&mut self, i: Input, v: View, p: Pt, playful: bool) -> Option<Output> {
        let t = i.now;
        let btn = i.buttons & 7;
        let prev = self.button;
        self.button = btn;
        if btn != 0 {
            if prev == 0 {
                self.grip = p;
                self.down_at = t;
                self.drag = false;
            }
            self.drag |= i.flags & DRAGGING != 0
                || (p - self.grip).len() > 3.
                || t - self.down_at >= 0.18
                || (btn != prev && prev != 0);
            if self.drag {
                self.suppress(p);
                return Some(Output::default());
            }
            // Do not move the cat during a possible text selection.
            if self.parked || self.suppressed.is_some() {
                return Some(Output::default());
            }
            return Some(self.paint(
                v,
                p,
                Stand.sprite(0, 0, self.preferred > 0.),
                0.55,
                ((0.181 - (t - self.down_at)) * 1000.).ceil().max(1.) as u32,
            ));
        }
        if prev != 0 {
            if self.drag || (p - self.grip).len() > 3. || t - self.down_at >= 0.18 {
                self.suppress(p);
                self.drag = false;
                return Some(Output::default());
            }
            self.suppressed = None;
            if self.parked || !v.safe(self.center, p) || (p - self.center).len() > v.side + 125. {
                self.place(v, p, t);
            }
            if self.last_paw.is_none_or(|last| t - last > 0.24) {
                self.last_paw = Some(t);
                let jump = prev & 4 != 0 || prev & 3 == 3;
                // Keep the cat's gaze and tail on the same side when the
                // button changes. Only the raised paw should switch sides.
                let flip = self.center.0 > p.0;
                let paw = if (prev & 2 != 0) ^ flip {
                    OtherPaw
                } else {
                    Paw
                };
                self.act(
                    if jump { Pounce } else { paw },
                    t,
                    if jump { 0.68 } else { 0.39 },
                    flip,
                    p,
                );
            }
        }
        if i.scroll != 0. {
            let new_gesture = self.scroll_at.is_none_or(|s| t - s > 0.29);
            if new_gesture && playful && self.scroll_at.is_none_or(|s| t - s > 0.85) {
                self.scroll_start = t;
                self.suppressed = None;
                if self.parked || !v.safe(self.center, p) {
                    self.place(v, p, t);
                }
                self.act(Roll, t, 0.76, i.scroll > 0., p);
            }
            self.scroll_at = Some(t);
            if !playful || t - self.scroll_start > 0.46 {
                self.suppress(p);
                return Some(Output::default());
            }
        }
        if let Some(a) = self.suppressed {
            if (a - p).len() < 14. {
                return Some(Output::default());
            }
            if let Some(left) = self
                .scroll_at
                .map(|at| at + 0.22 - t)
                .filter(|&s| s > 0.00001)
            {
                return Some(Output {
                    next_ms: (left * 1000.).ceil().max(1.) as u32,
                    ..Output::default()
                });
            }
            self.suppressed = None;
            self.place(v, p, t);
        }
        None
    }

    pub fn update(&mut self, i: Input) -> Output {
        let Some((v, p)) = View::from(i) else {
            *self = Self::default();
            return Output::default();
        };
        let t = i.now;
        let playful = i.flags & PLAYFUL != 0;
        if i.flags & (PAUSED | INHIBITED) != 0 {
            let holding =
                i.flags & PAUSED == 0 && (i.buttons & 7 != 0 || self.drag || self.button != 0);
            *self = Self::default();
            self.drag = holding;
            return Output::default();
        }
        if i.command == PREVIEW {
            self.preview_offset = if (p.1 - v.wh.1 * 0.5).abs() < v.side * 0.5 + 28. {
                if p.1 >= v.wh.1 * 0.5 {
                    -v.side - 22.
                } else {
                    v.side + 22.
                }
            } else {
                0.
            };
            self.preview_at = Some(t)
        }
        if let Some(s) = self.preview_at {
            if t >= s
                && t - s < demo::DURATION
                && i.command != CANCEL
                && i.buttons == 0
                && i.scroll == 0.
            {
                let (pos, sprite, next) = demo::sample(t - s, v);
                self.center = v.clamp(pos + Pt(0., self.preview_offset));
                let mut out = self.paint(v, p, sprite, 1., next);
                out.preview = true;
                return out;
            }
            *self = Self::default();
        }
        if self.view != Some(v) || t < self.last {
            // Carry a drag across monitor boundaries. Never flash on mouse-up.
            let drag = self.drag || self.button != 0;
            *self = Self::default();
            self.place(v, p, t);
            if drag {
                self.button = i.buttons & 7;
                self.drag = self.button != 0;
                self.suppress(p);
            }
        }
        let dt = (t - self.last).clamp(0., 0.05);
        let delta = p - self.previous;
        self.previous = p;
        self.last = t;
        if let Some(out) = self.edges(i, v, p, playful) {
            return out;
        }
        if self.parked {
            if (p - self.meaningful).len() < 8. {
                return Output::default();
            }
            self.place(v, p, t);
        }

        if playful && self.shake.feed(delta, t) {
            self.act(Dizzy, t, 1.37, false, p);
        }
        // Track displacement from a stable anchor, not accumulated sensor noise.
        let moved = (p - self.meaningful).len() > 7.;
        if moved
            && playful
            && t - self.moved_at > 11.
            && (p - self.meaningful).len() < 52.
            && self.reaction.is_none()
        {
            self.act(CurlUp, t, 0.29, self.center.0 > p.0, p);
        }
        if moved {
            self.meaningful = p;
            self.moved_at = t;
            self.still_at = None;
            self.rest_target = None;
        }
        let idle = t - self.moved_at;
        let reaction = self.reaction.filter(|a| {
            t - a.start < a.duration
                && (p - a.anchor).len() < if a.clip == Dizzy { 145. } else { 38. }
        });
        self.reaction = reaction;
        let fade_in = (0.42 + (t - self.awake_at) * 5.8).min(1.);
        if let Some(a) = reaction {
            let mut phase = (t - a.start) / a.duration;
            if a.clip == CurlUp {
                phase = 0.999 * (1. - phase);
            }
            let sprite = a.clip.sprite(0, frame(a.clip, phase), a.flip);
            return self.paint(v, p, sprite, fade_in, 25);
        }
        if !playful && idle >= 3.15 {
            self.parked = true;
            return Output::default();
        }
        let fade = if playful {
            1.
        } else {
            ((3.15 - idle) / 0.45).min(1.)
        };
        let center_before = self.center;
        let rest =
            idle > 0.26 || self.still_at == Some(self.awake_at) && self.rest_target.is_some();
        let target = if rest {
            if self.rest_target.is_none() {
                self.preferred = if self.center.0 >= p.0 { 1. } else { -1. };
                self.rest_target = v.dock(p, self.center, true, self.preferred);
            }
            self.rest_target
        } else {
            // Follow from behind. When the pointer reverses, make space
            // perpendicular to its motion instead of snapping across the text.
            let bias = if delta.len() > 0.5 {
                delta.limit(12.) * 3.
            } else {
                Pt::default()
            };
            v.dock(p, self.center - bias, false, self.preferred)
        };
        let Some(target) = target else {
            return Output::default();
        };
        let gap = target - self.center;
        // When the pointer cuts through our path, clear the protected
        // region promptly. The final visibility guard still applies on every tick.
        let speed = if !v.safe(self.center, p) {
            29.
        } else if rest {
            14.
        } else if playful {
            10.
        } else {
            15.5
        };
        // Exact critically damped spring integration; stable even if an
        // input burst or window management stalls the event loop.
        let k = dt * speed;
        let gain = (-k).exp();
        let impulse = self.velocity - gap * speed;
        self.center = v.clamp(target + (impulse * dt - gap) * gain);
        self.velocity = (self.velocity - impulse * k) * gain;
        if gap.len() < 0.55 && self.velocity.len() < 14. {
            self.center = target;
            self.velocity = Pt::default();
        }
        if (self.center - p).len() > 390. {
            self.center = target + (self.center - target).limit(218.);
        }
        // Project a near miss onto a tangent instead of blinking out for a
        // single frame. A large cut across the pointer is hidden, never warped.
        if !v.safe(self.center, p) {
            if let Some(contact) = v.contact(p, self.center) {
                let shift = contact - self.center;
                if shift.len() <= 18. {
                    self.center = contact;
                    if rest {
                        // A straight spring cannot reach an idle target through
                        // the guard. Accept a valid point on this side instead.
                        self.rest_target = Some(contact);
                        self.velocity = Pt::default();
                    }
                    if self.velocity.dot(shift) < 0. {
                        if shift.0.abs() > 0. {
                            self.velocity.0 = 0.;
                        }
                        if shift.1.abs() > 0. {
                            self.velocity.1 = 0.;
                        }
                    }
                }
            }
        }
        let distance = (self.center - center_before).len();
        let vel = self.velocity.len();
        self.running = vel > if self.running { 360. } else { 520. };
        if vel > 20. {
            let desired = self.velocity.heading();
            let turn = (desired - self.heading + 8.).rem_euclid(16.) - 8.;
            self.heading = (self.heading + turn.clamp(-dt * 51., dt * 51.)).rem_euclid(16.);
        }
        let heading = self.heading.round() as i32;
        let flip = self.center.0 > p.0;
        let (sprite, mut interval) =
            if gap.len() > 0.7 || vel > 14. || idle < 0.1 && self.still_at.is_none() {
                self.still_at = None;
                let clip = if self.running { Run } else { Walk };
                // Advance by distance but bound cadence. A high-speed flick
                // shouldn't spin four walk cycles per second or alias the feet.
                let stride = if self.running { 208. } else { 95. };
                let cadence = if self.running { 2.50 } else { 1.70 };
                self.travel += (distance / stride).min(dt * cadence);
                (clip.sprite(heading, frame(clip, self.travel), false), 16)
            } else {
                let still = t - *self.still_at.get_or_insert(t);
                if still < 0.205 && t - self.awake_at > 0.215 {
                    (
                        Brake.sprite(heading, frame(Brake, still / 0.205), false),
                        32,
                    )
                } else if idle < 0.57 {
                    let blink = (1. - (idle - 0.382).abs() / 0.095).clamp(0., 1.);
                    (
                        Stand.sprite(heading, (blink * 4.).round() as u32, false),
                        32,
                    )
                } else if !playful || idle < 4.2 {
                    (Sit.sprite(0, frame(Sit, (idle - 0.57) / 3.63), flip), 85)
                } else if idle < 6.8 {
                    (Wash.sprite(0, frame(Wash, (idle - 4.2) / 2.6), flip), 57)
                } else if idle < 8.2 {
                    (Peek.sprite(0, frame(Peek, (idle - 6.8) / 1.4), flip), 54)
                } else if idle < 10.2 {
                    (
                        Stretch.sprite(0, frame(Stretch, (idle - 8.2) / 2.), flip),
                        43,
                    )
                } else if idle < 11. {
                    (
                        CurlUp.sprite(0, frame(CurlUp, (idle - 10.2) / 0.8), flip),
                        48,
                    )
                } else if idle < 23. {
                    (Sleep.sprite(0, frame(Sleep, (idle - 11.) / 6.), flip), 250)
                } else {
                    (Sleep.sprite(0, 0, flip), 0)
                }
            };
        if fade < 1. || fade_in < 1. {
            interval = 24
        }
        self.paint(v, p, sprite, fade * fade_in, interval)
    }

    fn paint(&self, v: View, p: Pt, sprite: u32, opacity: f64, next_ms: u32) -> Output {
        let tl = v.origin + (self.center - Pt(v.side * 0.5, v.side * 0.5)) * v.scale;
        let safe = v.safe(self.center, p);
        Output {
            x: tl.0.round(),
            y: tl.1.round(),
            side: (v.side * v.scale).round() as u32,
            sprite,
            alpha: if safe {
                (255. * opacity.clamp(0., 1.)).round() as u8
            } else {
                0
            },
            next_ms,
            preview: false,
        }
    }
}
