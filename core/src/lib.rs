//! Pure, deterministic mouse-to-animation state machine. No OS calls, clock,
//! networking, keyboard observation or input injection. Pass the next sample
//! on an input edge or after the returned one-shot deadline, whichever is first.
pub mod art;
pub mod demo;
mod geometry;
mod gestures;
mod rest;
use art::Clip::{self, *};
use demo::frame;
use geometry::{Pt, View};
use gestures::{Approach, Circle, Shake, Touch, Wheel};
use rest::Rest;

pub const PAUSED: u32 = 1;
pub const PLAYFUL: u32 = 2;
pub const INHIBITED: u32 = 4;
/// Native host observed a drag even if the latest pointer sample caught up.
pub const DRAGGING: u32 = 8;
/// Native momentum packets are part of scrolling, never a new trick.
pub const MOMENTUM: u32 = 16;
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
    wheel: Wheel,
    frozen: Output,
    rest: Rest,
    approach: Approach,
    circle: Circle,
    edge_cooldown: f64,
    drowse_cooldown: f64,
    playful: bool,
    reaction: Option<Reaction>,
    last_paw: Option<f64>,
    preview_at: Option<f64>,
    preview_offset: f64,
    shake: Shake,
    parked: bool,
}
impl Engine {
    // Switching displays, apps or Spaces invalidates coordinates and cancels
    // every in-flight gesture. Keep only the variety and rate limits.
    fn interrupt(&mut self) {
        let mut next = Self::default();
        self.rest.reset();
        self.rest.flip = false;
        next.rest = std::mem::take(&mut self.rest);
        next.wheel.cool_until = self.wheel.cool_until;
        next.shake.locked_until = self.shake.locked_until;
        next.approach.cool_until = self.approach.cool_until;
        next.circle.cool_until = self.circle.cool_until;
        next.edge_cooldown = self.edge_cooldown;
        next.drowse_cooldown = self.drowse_cooldown;
        next.last_paw = self.last_paw;
        *self = next;
    }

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
        self.rest.reset();
        self.approach.cancel();
        self.circle.cancel();
    }
    fn suppress(&mut self, p: Pt) {
        self.suppressed = Some(p);
        self.reaction = None;
        self.preview_at = None;
        self.velocity = Pt::default();
        self.shake.cancel();
        self.approach.cancel();
        self.circle.cancel();
        self.rest.reset();
    }
    fn act(&mut self, clip: Clip, start: f64, duration: f64, flip: bool, anchor: Pt) {
        self.reaction = Some(Reaction {
            clip,
            start,
            duration,
            flip,
            anchor,
        });
        if clip != Drowse {
            self.moved_at = start;
            self.meaningful = anchor;
            self.rest.after_trick(clip, flip);
        }
        self.velocity = Pt::default();
        self.still_at = Some(start);
        self.rest_target = Some(self.center);
        self.approach.cancel();
        self.circle.cancel();
    }
    /// A possible click freezes the current image. Never insert a standing
    /// frame while the user is selecting text or the kitten is asleep.
    fn edges(&mut self, i: Input, v: View, p: Pt, playful: bool) -> Option<Output> {
        let t = i.now;
        let btn = i.buttons & 7;
        let prev = self.button;
        self.button = btn;
        let scrolling = i.scroll != 0. || i.flags & MOMENTUM != 0;
        if scrolling && (btn != 0 || prev != 0) {
            // Scroll-wheel packets can arrive before button-up, including
            // during a trackpad drag. Neither gesture should fire a trick.
            self.wheel.impulse(t, i.scroll, false);
            self.suppress(p);
            self.drag = btn != 0;
            return Some(Output::default());
        }
        if btn != 0 {
            self.approach.cancel();
            self.circle.cancel();
            self.wheel.cancel();
            if prev == 0 {
                if self
                    .reaction
                    .is_some_and(|a| matches!(a.clip, Pet | ChaseTail))
                {
                    self.reaction = None;
                }
                self.grip = p;
                self.down_at = t;
                self.drag = false;
            }
            self.drag |= i.flags & DRAGGING != 0
                || (p - self.grip).len() > 3.
                || t - self.down_at >= 0.18
                || (btn != prev && prev != 0)
                || (!playful && btn & 2 != 0)
                || self.reaction.is_some_and(|a| a.clip == EdgePeek);
            if self.drag {
                self.suppress(p);
                return Some(Output::default());
            }
            if self.parked || self.suppressed.is_some() || !v.safe(self.center, p) {
                return Some(Output::default());
            }
            return Some(Output {
                next_ms: delay(0.181 - (t - self.down_at)),
                ..self.frozen
            });
        }
        if prev != 0 {
            if self.drag || (p - self.grip).len() > 3. || t - self.down_at >= 0.18 {
                self.suppress(p);
                self.drag = false;
                return Some(Output::default());
            }
            if self.suppressed.is_some() || (!playful && self.parked) {
                // A quiet click is not an invitation to reappear.
                return Some(Output::default());
            }
            if self.parked || !v.safe(self.center, p) || (p - self.center).len() > v.side + 125. {
                self.place(v, p, t);
            }
            let first = self.last_paw.is_none_or(|last| t - last > 0.36);
            self.last_paw = Some(t);
            if first && playful && t - self.moved_at >= 11. {
                if t >= self.drowse_cooldown {
                    self.act(Drowse, t, 1.05, self.rest.flip, p);
                    self.drowse_cooldown = t + 5.;
                }
            } else if first && self.reaction.is_none_or(|a| t - a.start >= a.duration) {
                let jump = prev & 4 != 0 || prev & 3 == 3;
                let flip = if self.rest.seated {
                    self.rest.flip
                } else {
                    self.center.0 > p.0
                };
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
        if scrolling {
            self.wheel
                .impulse(t, i.scroll, playful && i.flags & MOMENTUM == 0);
            self.suppress(p);
        }
        if let Some(a) = self.suppressed {
            let distance = (a - p).len();
            let wake = if self.parked { 24. } else { 14. };
            if distance >= wake || !playful {
                self.wheel.cancel();
            }
            if distance < wake && !self.wheel.pending() {
                return Some(Output::default());
            }
            let wait = self.wheel.wait(t);
            if wait > 0.00001 {
                return Some(Output {
                    next_ms: delay(wait),
                    ..Output::default()
                });
            }
            self.suppressed = None;
            self.place(v, p, t);
            if self.wheel.pending() {
                let flip = self.wheel.take_roll(t);
                self.act(Roll, t, 0.76, flip, p);
            }
        }
        None
    }

    pub fn update(&mut self, i: Input) -> Output {
        let out = self.step(i);
        self.frozen = out;
        out
    }

    fn step(&mut self, i: Input) -> Output {
        let Some((v, p)) = View::from(i) else {
            *self = Self::default();
            return Output::default();
        };
        let t = i.now;
        let playful = i.flags & PLAYFUL != 0;
        if i.flags & (PAUSED | INHIBITED) != 0 {
            let holding =
                i.flags & PAUSED == 0 && (i.buttons & 7 != 0 || self.drag || self.button != 0);
            self.interrupt();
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
                && i.flags & MOMENTUM == 0
            {
                let (pos, sprite, next) = demo::sample(t - s, v);
                self.center = v.clamp(pos + Pt(0., self.preview_offset));
                let mut out = self.paint(v, p, sprite, 1., next);
                out.preview = true;
                return out;
            }
            self.interrupt();
        }
        if self.view != Some(v) || t < self.last {
            // Carry a drag across monitor boundaries. Never flash on mouse-up.
            let drag = self.drag || self.button != 0;
            if t < self.last {
                *self = Self::default();
            } else {
                self.interrupt();
            }
            self.place(v, p, t);
            if drag {
                self.button = i.buttons & 7;
                self.drag = self.button != 0;
                self.suppress(p);
            }
        }
        if self.playful != playful {
            self.playful = playful;
            self.reaction = None;
            self.wheel.cancel();
            self.approach.cancel();
            self.circle.cancel();
            self.shake.cancel();
            if self.parked && playful {
                self.place(v, p, t);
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
            if (p - self.meaningful).len() < 24. {
                return Output::default();
            }
            self.place(v, p, t);
        }

        let elapsed = t - self.moved_at;
        // Allow small steps toward the resting cat without moving the
        // pointer's protected zone. Larger crossings go to normal avoidance.
        let contact = if v.safe(self.center, p) {
            Some(self.center)
        } else if playful && self.rest.seated {
            v.contact(p, self.center)
                .filter(|q| (*q - self.center).len() <= 8.)
        } else {
            None
        };
        // The start of a loop may look like slow petting. Keep tracking
        // the arc even while the individual approach samples hold a pose.
        let loop_complete = playful && self.circle.feed(p, delta, t);
        let approaching = playful
            && !loop_complete
            && self.rest.seated
            && (0.72..4.2).contains(&elapsed)
            && contact.is_some()
            && self.reaction.is_none()
            && self.frozen.alpha > 0;
        match self.approach.sample(t, p, delta, self.center, approaching) {
            Touch::Hold => {
                self.center = contact.unwrap();
                self.rest_target = Some(self.center);
                return self.paint(
                    v,
                    p,
                    self.frozen.sprite,
                    self.frozen.alpha as f64 / 255.,
                    48,
                );
            }
            Touch::Pet => self.act(Pet, t, 1.18, self.center.0 > p.0, p),
            Touch::Follow => {}
        }
        let safe = v.safe(self.center, p);
        if loop_complete {
            if !safe {
                self.place(v, p, t);
            }
            self.act(ChaseTail, t, 1.64, self.center.0 > p.0, p);
        } else if playful && self.shake.feed(delta, t) {
            if !safe {
                self.place(v, p, t);
            }
            self.act(Dizzy, t, 1.37, false, p);
        }

        // Compare to a stable anchor, not accumulated sensor noise.
        let distance = (p - self.meaningful).len();
        if playful
            && elapsed >= 11.
            && safe
            && self.reaction.is_none()
            && t >= self.drowse_cooldown
            && (4.0..=7.0).contains(&distance)
            && delta.len() > 0.5
        {
            self.act(Drowse, t, 1.05, self.rest.flip, p);
            self.drowse_cooldown = t + 5.;
        }
        if distance > 7. {
            if playful && t - self.moved_at >= 11. && distance < 52. && safe {
                self.act(CurlUp, t, 0.32, self.rest.flip, p);
            } else {
                self.meaningful = p;
                self.moved_at = t;
                self.still_at = None;
                self.rest_target = None;
                self.rest.move_again(t);
            }
        }
        let idle = t - self.moved_at;
        // A genuine edge dwell, away from both hot corners. Never use a
        // desktop coordinate off the active work area, even for a half face.
        if playful
            && (0.65..1.0).contains(&idle)
            && t >= self.edge_cooldown
            && self.rest.available()
            && self.reaction.is_none()
            && v.peek(p).is_some()
        {
            self.act(EdgePeek, t, 1.35, p.0 > v.wh.0 * 0.5, p);
            self.edge_cooldown = t + 15.;
        }
        let mut fade_in = (0.25 + (t - self.awake_at) * 6.25).min(1.);
        if let Some(a) = self.reaction {
            let age = t - a.start;
            let shift = (p - a.anchor).len();
            if a.clip == EdgePeek {
                if age < a.duration && shift < 7. {
                    if let Some(center) = v.peek(p) {
                        let opacity = (age / 0.14).min((a.duration - age) / 0.18).clamp(0., 1.);
                        return self.paint_at(
                            v,
                            p,
                            center,
                            EdgePeek.sprite(0, frame(EdgePeek, age / a.duration), a.flip),
                            opacity,
                            35,
                        );
                    }
                }
                self.awake_at = t;
                fade_in = 0.25;
            } else {
                let cancel = match a.clip {
                    Dizzy => 145.,
                    Drowse => 7.,
                    Pet => 12.,
                    _ => 38.,
                };
                if age < a.duration && shift < cancel && v.safe(self.center, p) {
                    let mut phase = age / a.duration;
                    if a.clip == CurlUp {
                        phase = 0.999 * (1. - phase);
                    }
                    let sprite = a.clip.sprite(0, frame(a.clip, phase), a.flip);
                    let next = (a.duration * 1000. / a.clip.frames() as f64).floor() as u32;
                    return self.paint(v, p, sprite, fade_in, next.clamp(16, 50));
                }
            }
            self.reaction = None;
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
        self.follow(v, p, delta, dt, idle, fade * fade_in)
    }

    fn follow(&mut self, v: View, p: Pt, delta: Pt, dt: f64, idle: f64, opacity: f64) -> Output {
        let playful = self.playful;
        let t = self.last;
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
        if self.running {
            self.rest.note_run(t, vel);
        }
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
                let braking = self.still_at != Some(self.awake_at);
                let settle_at = if braking { 0.205 } else { 0.30 };
                if !self.rest.seated && still < settle_at {
                    if braking {
                        (
                            Brake.sprite(heading, frame(Brake, still / settle_at), false),
                            32,
                        )
                    } else {
                        (
                            Stand.sprite(heading, 0, flip),
                            delay(settle_at - still).min(85),
                        )
                    }
                } else if !self.rest.seated && still < settle_at + 0.30 {
                    self.rest.settle(heading, (still - settle_at) / 0.30, flip)
                } else {
                    self.rest.seated = true;
                    self.rest.sitting(t, idle, playful)
                }
            };
        if opacity < 1. {
            interval = 24
        }
        self.paint(v, p, sprite, opacity, interval)
    }

    fn paint(&self, v: View, p: Pt, sprite: u32, opacity: f64, next_ms: u32) -> Output {
        self.paint_at(v, p, self.center, sprite, opacity, next_ms)
    }
    fn paint_at(
        &self,
        v: View,
        p: Pt,
        center: Pt,
        sprite: u32,
        opacity: f64,
        next_ms: u32,
    ) -> Output {
        let tl = v.origin + (center - Pt(v.side * 0.5, v.side * 0.5)) * v.scale;
        let safe = v.safe(center, p);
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

fn delay(seconds: f64) -> u32 {
    (seconds * 1000.).ceil().max(1.) as u32
}
