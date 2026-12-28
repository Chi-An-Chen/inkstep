//! An optional, finite audition, started explicitly from the menu.
//! Only the painting moves. No system mouse input is synthesized.
use super::art::Clip::{self, *};
use super::geometry::{Pt, View};
pub const DURATION: f64 = 13.6;
pub(crate) fn sample(t: f64, view: View) -> (Pt, u32, u32) {
    let center = view.wh * 0.5;
    let excursion = (view.wh.0 * 0.19)
        .min(182.)
        .min(view.wh.0 * 0.5 - view.side * 0.5);
    let mut x = 0.;
    let mut d = 0;
    let flip = false;
    let (clip, phase) = match t {
        t if t < 1.1 => (Peek, t / 1.1),
        t if t < 2.6 => {
            let f = (t - 1.1) / 1.5;
            x = -f;
            d = -4;
            (Walk, f * 2.2)
        }
        t if t < 3.65 => {
            let f = (t - 2.6) / 1.05;
            x = -1. + 2. * f;
            d = 4;
            (Run, 3. * f)
        }
        t if t < 4.4 => {
            let f = (t - 3.65) / 0.75;
            x = 1. - f;
            d = -4;
            (Run, 2. * f)
        }
        t if t < 4.65 => (Brake, (t - 4.4) / 0.25),
        t if t < 5.14 => (Paw, (t - 4.65) / 0.49),
        t if t < 5.63 => (OtherPaw, (t - 5.14) / 0.49),
        t if t < 6.4 => (Pounce, (t - 5.63) / 0.77),
        t if t < 7.2 => (Roll, (t - 6.4) / 0.8),
        t if t < 8.6 => (Dizzy, (t - 7.2) / 1.4),
        t if t < 9.6 => (Sit, (t - 8.6) * 0.6),
        t if t < 10.8 => (Wash, (t - 9.6) / 1.2),
        t if t < 11.34 => (CurlUp, (t - 10.8) / 0.54),
        t if t < 11.78 => (Sleep, (t - 11.34) / 0.44),
        t if t < 12.1 => (CurlUp, 0.999 * (12.1 - t) / 0.32),
        t if t < 13.4 => (Stretch, (t - 12.1) / 1.3),
        _ => (Stand, 0.),
    };
    (
        view.clamp(center + Pt(x * excursion, 0.)),
        clip.sprite(d, frame(clip, phase), flip),
        if matches!(clip, Run | Walk) { 16 } else { 32 },
    )
}
pub(crate) fn frame(clip: Clip, phase: f64) -> u32 {
    (phase * clip.frames() as f64) as u32 % clip.frames()
}
