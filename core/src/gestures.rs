//! Mouse-only gesture recognition. All times are seconds on the engine's clock.
//! Keep only scalar accumulators and a few anchors, never a pointer recording.
use super::geometry::Pt;

// A high-DPI pointer can deliver many sub-point deltas per display frame.
// Apply recognition thresholds to net displacement so jitter cancels out
// while a slow, deliberate gesture survives a faster host sampling rate.
fn accumulated(pending: &mut Pt, step: Pt, threshold: f64) -> Option<Pt> {
    *pending = *pending + step;
    (pending.len() >= threshold).then(|| std::mem::take(pending))
}

#[derive(Default)]
pub(super) struct Wheel {
    last: Option<f64>,
    start: f64,
    reverse: bool,
    pending: bool,
    pub(super) cool_until: f64,
}

impl Wheel {
    pub fn impulse(&mut self, now: f64, delta: f64, eligible: bool) {
        let gap = self.last.map_or(f64::INFINITY, |t| now - t);
        if gap > 0.32 {
            self.pending = gap > 0.85 && now >= self.cool_until;
            self.start = now;
            self.reverse = delta > 0.;
        }
        // Never roll on momentum, direction changes or a continuous stream.
        self.pending &= eligible && now - self.start <= 0.13 && (delta > 0.) == self.reverse;
        self.last = Some(now);
    }
    pub fn cancel(&mut self) {
        self.pending = false;
    }
    pub fn pending(&self) -> bool {
        self.pending
    }
    pub fn wait(&self, now: f64) -> f64 {
        self.last.map_or(0., |t| (t + 0.22 - now).max(0.))
    }
    pub fn take_roll(&mut self, now: f64) -> bool {
        self.pending = false;
        self.cool_until = now + 2.4;
        self.reverse
    }
}

/// An approach is recognized only while already sitting. A short pause
/// confirms intent. Large steps fall through to normal pointer avoidance.
#[derive(Default)]
pub(super) struct Approach {
    pending: Pt,
    start: Option<(Pt, Pt, f64)>,
    last: Pt,
    last_time: f64,
    pub(super) cool_until: f64,
}
pub(super) enum Touch {
    Follow,
    Hold,
    Pet,
}
impl Approach {
    pub fn cancel(&mut self) {
        self.pending = Pt::default();
        self.start = None;
    }
    pub fn sample(&mut self, t: f64, p: Pt, delta: Pt, cat: Pt, eligible: bool) -> Touch {
        if !eligible || t < self.cool_until || delta.len() > 8. {
            self.cancel();
            return Touch::Follow;
        }
        let toward = cat - p;
        if self.start.is_none() {
            let Some(delta) = accumulated(&mut self.pending, delta, 0.5) else {
                return Touch::Follow;
            };
            if toward.dot(delta) < 0.75 * toward.len() * delta.len() {
                return Touch::Follow;
            }
            self.start = Some((p - delta, cat, t));
            self.last = p;
            self.last_time = t;
        }
        let (from, target, began) = self.start.unwrap();
        let distance = (from - p).len();
        let closer = (from - target).len() - (p - target).len();
        if distance > 52.
            || closer < distance * 0.68
            || t - began > 1.65
            || distance > 5. + (t - began) * 190.
        {
            self.cancel();
            return Touch::Follow;
        }
        if (p - self.last).len() > 1. {
            self.last = p;
            self.last_time = t;
        }
        if t - self.last_time < 0.28 {
            return Touch::Hold;
        }
        self.cancel();
        if closer >= 10. && self.last_time - began >= 0.09 {
            self.cool_until = t + 6.;
            Touch::Pet
        } else {
            Touch::Follow
        }
    }
}

/// A single deliberate loop, in either direction. Require a closed, rounded
/// path as well as accumulated turn, so an ordinary U-turn won't trigger it.
#[derive(Default)]
pub(super) struct Circle {
    pending: Pt,
    start: Option<(Pt, f64)>,
    last: Pt,
    last_time: f64,
    direction: Pt,
    turn: f64,
    length: f64,
    low: Pt,
    high: Pt,
    pub(super) cool_until: f64,
}
impl Circle {
    pub fn cancel(&mut self) {
        self.pending = Pt::default();
        self.start = None;
    }
    pub fn feed(&mut self, p: Pt, delta: Pt, now: f64) -> bool {
        if now < self.cool_until || delta.len() > 64. {
            self.cancel();
            return false;
        }
        if self
            .start
            .is_some_and(|(_, t)| now - t > 1.8 || now - self.last_time > 0.2)
        {
            self.cancel();
        }
        if self.start.is_none() {
            let Some(delta) = accumulated(&mut self.pending, delta, 1.) else {
                return false;
            };
            let start = p - delta;
            *self = Self {
                start: Some((start, now)),
                last: start,
                last_time: now,
                low: start,
                high: start,
                ..Self::default()
            };
        }
        let step = p - self.last;
        if step.len() < 5. {
            return false;
        }
        let (origin, start_time) = self.start.unwrap();
        let d = self.direction;
        let angle = (d.0 * step.1 - d.1 * step.0).atan2(d.dot(step));
        if d.len() > 0. {
            if angle.abs() > 1.65 {
                self.cancel();
                return false;
            }
            self.turn += angle;
        }
        self.last = p;
        self.last_time = now;
        self.direction = step;
        self.length += step.len();
        self.low = Pt(self.low.0.min(p.0), self.low.1.min(p.1));
        self.high = Pt(self.high.0.max(p.0), self.high.1.max(p.1));
        let span = self.high - self.low;
        let size = span.0.max(span.1);
        if size > 160. || self.length > 560. {
            self.cancel();
            return false;
        }
        if self.turn.abs() >= 5.15
            && now - start_time >= 0.32
            && size >= 38.
            && span.0.min(span.1) >= 0.65 * size
            && (2.25..=3.8).contains(&(self.length / size))
            && (p - origin).len() <= 0.19 * size
        {
            self.cancel();
            self.cool_until = now + 9.;
            return true;
        }
        false
    }
}

#[derive(Default)]
pub(super) struct Shake {
    pending: Pt,
    leg: Pt,
    turns: u8,
    turn_at: f64,
    pub(super) locked_until: f64,
}
impl Shake {
    pub fn cancel(&mut self) {
        self.pending = Pt::default();
        self.turns = 0;
        self.leg = Pt::default();
    }
    pub fn feed(&mut self, delta: Pt, t: f64) -> bool {
        if t < self.locked_until || delta.len() > 340. {
            self.cancel();
            return false;
        }
        if t - self.turn_at > 0.255 {
            self.cancel();
            self.turn_at = t;
        }
        let Some(delta) = accumulated(&mut self.pending, delta, 2.) else {
            return false;
        };
        if self.leg == Pt::default() {
            self.turn_at = t;
        }
        if self.leg.dot(delta) < -0.53 * self.leg.len() * delta.len() {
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
