//! Settle once, leave room for one small diversion, then go to sleep.
//! The rotation advances only when a cat actually gets to perform a diversion.
use super::art::Clip::{self, *};
use super::demo::frame;

#[derive(Default)]
pub(super) struct Rest {
    sequence: usize,
    choice: Option<Clip>,
    ran: bool,
    sprint: Option<f64>,
    next_hunt: f64,
    next_flick: f64,
    pub seated: bool,
    pub flip: bool,
}

pub(super) fn pose(clip: Clip, phase: f64, flip: bool, ms: u32) -> (u32, u32) {
    (clip.sprite(0, frame(clip, phase), flip), ms)
}

// Wake at the next seated sprite boundary. An input event may arrive
// between frames, so measure from the start of the clip on each call.
fn seated(idle: f64, flip: bool) -> (u32, u32) {
    let phase = (idle - 0.57).max(0.) / 3.63;
    let frames = f64::from(Sit.frames());
    let next = 0.57 + ((phase * frames).floor() + 1.) * 3.63 / frames;
    pose(Sit, phase, flip, super::delay(next - idle))
}

impl Rest {
    pub fn reset(&mut self) {
        self.ran = false;
        self.sprint = None;
        self.choice = None;
        self.seated = false;
    }
    pub fn available(&self) -> bool {
        self.choice.is_none()
    }
    pub fn move_again(&mut self, t: f64) {
        if self.seated || self.choice.is_some() {
            self.reset();
        }
        if self.sprint.is_some_and(|s| t - s > 0.4) {
            self.sprint = None;
        }
    }
    pub fn note_run(&mut self, t: f64, speed: f64) {
        self.ran = true;
        if speed > 850. {
            self.sprint = Some(t);
        }
    }
    pub fn after_trick(&mut self, clip: Clip, flip: bool) {
        self.reset();
        self.flip = flip;
        self.seated = true;
        // Reversing the curl is a wake-up transition, not a full trick.
        self.choice = (clip != CurlUp).then_some(Sit);
    }

    /// Keep the last movement heading until the head and haunches turn
    /// together. Negative headings use the same mirrored seat as the last frame.
    pub fn settle(&mut self, heading: i32, phase: f64, face_left: bool) -> (u32, u32) {
        let dir = heading.rem_euclid(16);
        let reflect = matches!(dir, 0 | 8) && face_left;
        self.flip = dir > 8 || reflect;
        (Settle.sprite(dir, frame(Settle, phase), reflect), 30)
    }

    pub fn sitting(&mut self, now: f64, idle: f64, playful: bool) -> (u32, u32) {
        let flip = self.flip;
        if !playful {
            return seated(idle, flip);
        }
        if idle >= 23. {
            return pose(Sleep, 0., flip, 0);
        }
        if idle >= 11. {
            return pose(Sleep, (idle - 11.) / 6., flip, 250);
        }
        if idle >= 10.2 {
            return pose(CurlUp, (idle - 10.2) / 0.8, flip, 48);
        }
        if self.choice.is_none() {
            if self.ran && (1.05..1.65).contains(&idle) {
                if self.sprint.is_some_and(|at| at + 0.35 >= now - idle) && now >= self.next_hunt {
                    self.choice = Some(Hunt);
                    self.next_hunt = now + 12.;
                } else if now >= self.next_flick {
                    self.choice = Some(ShakePaw);
                    self.next_flick = now + 8.;
                }
            }
            if (4.2..4.6).contains(&idle) {
                const OPTIONS: [Clip; 8] = [Wash, Loaf, Peek, Knead, Sit, Yawn, Stretch, Sit];
                self.choice = Some(OPTIONS[self.sequence]);
                self.sequence = (self.sequence + 1) % OPTIONS.len();
            }
        }

        let t = idle - 4.2;
        let run = idle - 1.05;
        match self.choice {
            Some(ShakePaw) if run < 0.95 => pose(ShakePaw, run / 0.95, flip, 42),
            Some(Hunt) if run < 1.88 => standing_trick(Hunt, run, 1.28, flip),
            Some(Stretch) if t < 2.60 => standing_trick(Stretch, t, 2., flip),
            Some(Wash) if t < 2.6 => pose(Wash, t / 2.6, flip, 60),
            Some(Peek) if t < 1.4 => pose(Peek, t / 1.4, flip, 64),
            Some(Knead) if t < 2.5 => pose(Knead, t / 2.5, flip, 60),
            Some(Yawn) if t < 1.82 => pose(Yawn, t / 1.82, flip, 60),
            Some(Loaf) if t < 0.95 => pose(Loaf, t / 0.95, flip, 45),
            Some(Loaf) if t < 4.9 => pose(Loaf, 0.999, flip, ((4.9 - t) * 1000.).ceil() as u32),
            Some(Loaf) if t < 5.85 => pose(Loaf, (5.85 - t) / 0.95, flip, 45),
            _ if idle < 4.2 => seated(idle, flip),
            // Keep the quiet part of a rest still. Mouse edges will wake us.
            _ => pose(Sit, 0., flip, super::delay(10.2 - idle)),
        }
    }
}

fn standing_trick(clip: Clip, t: f64, duration: f64, flip: bool) -> (u32, u32) {
    if t < 0.30 {
        pose(Settle, 0.999 * (1. - t / 0.30), flip, 30)
    } else if t < 0.30 + duration {
        pose(clip, (t - 0.30) / duration, flip, 38)
    } else {
        pose(Settle, (t - duration - 0.30) / 0.30, flip, 30)
    }
}
