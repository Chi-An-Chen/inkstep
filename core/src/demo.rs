//! A finite, opt-in audition. It moves only the painted cat.
use super::art::Clip::{self, *};
use super::geometry::{Pt, View};
pub const DURATION: f64 = 26.0;

pub(crate) fn sample(t: f64, view: View, active_ms: u32) -> (Pt, u32, u32) {
    let center = view.wh * 0.5;
    let left = view.side * 0.5 + 1.;
    let stride = (view.wh.0 * 0.19).min(170.).min(center.0 - left);
    let mut x = center.0;
    let mut d = 0;
    let (clip, phase) = match t {
        t if t < 1.25 => {
            x = left;
            (EdgePeek, t / 1.25)
        }
        t if t < 2.95 => {
            let f = (t - 1.25) / 1.7;
            x = left + (center.0 + stride - left) * f;
            d = 4;
            (Run, f * 4.)
        }
        t if t < 3.2 => {
            x += stride;
            d = 4;
            (Brake, (t - 2.95) / 0.25)
        }
        t if t < 4.55 => {
            let f = (t - 3.2) / 1.35;
            x += stride * (1. - f);
            d = -4;
            (Walk, f * 2.)
        }
        t if t < 4.76 => {
            d = -4;
            (Brake, (t - 4.55) / 0.21)
        }
        t if t < 5.1 => {
            d = -4;
            (Settle, (t - 4.76) / 0.34)
        }
        t if t < 5.9 => (Sit, (t - 5.1) / 0.8),
        t if t < 7.1 => (Pet, (t - 5.9) / 1.2),
        t if t < 7.58 => (Paw, (t - 7.1) / 0.48),
        t if t < 8.06 => (OtherPaw, (t - 7.58) / 0.48),
        t if t < 9.0 => (ShakePaw, (t - 8.06) / 0.94),
        t if t < 10.3 => (Wash, (t - 9.0) / 1.3),
        t if t < 11.3 => (Peek, t - 10.3),
        t if t < 11.6 => (Settle, 0.999 * (11.6 - t) / 0.3),
        t if t < 11.8 => (Stand, 0.),
        t if t < 13.1 => (Hunt, (t - 11.8) / 1.3),
        t if t < 13.85 => (Pounce, (t - 13.1) / 0.75),
        t if t < 14.65 => (Roll, (t - 13.85) / 0.8),
        t if t < 15.95 => (Stretch, (t - 14.65) / 1.3),
        t if t < 16.25 => (Settle, (t - 15.95) / 0.3),
        t if t < 17.95 => (ChaseTail, (t - 16.25) / 1.7),
        t if t < 19.25 => (Dizzy, (t - 17.95) / 1.3),
        t if t < 20.95 => (Knead, (t - 19.25) / 1.7),
        t if t < 22.25 => (Yawn, (t - 20.95) / 1.3),
        t if t < 23.65 => (Loaf, ((t - 22.25).min(23.65 - t) / 0.58).min(0.999)),
        t if t < 24.3 => (CurlUp, (t - 23.65) / 0.65),
        t if t < 25.35 => (Drowse, (t - 24.3) / 1.05),
        _ => (Sleep, (t - 25.35) / 6.),
    };
    // Mirror the seated sequence to match the last walking direction.
    let flip = (5.1..11.6).contains(&t);
    (
        view.clamp(Pt(x, center.1)),
        clip.sprite(d, frame(clip, phase), flip),
        if matches!(clip, Run | Walk) {
            active_ms
        } else {
            30
        },
    )
}
pub(crate) fn frame(clip: Clip, phase: f64) -> u32 {
    (phase * clip.frames() as f64) as u32 % clip.frames()
}
