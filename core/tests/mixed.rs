//! Fixed-seed stress test for overlapping input, display changes and timer gaps.
//! Drive the public core directly without moving the system cursor.
use inkstep_core::art::{CLIPS, MIRROR};
use inkstep_core::{
    Engine, Input, Output, CANCEL, DRAGGING, INHIBITED, MOMENTUM, PAUSED, PLAYFUL, PREVIEW,
};

struct Stream(u64);
impl Stream {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / ((1u64 << 53) as f64)
    }
    fn index(&mut self, n: u32) -> u32 {
        (self.uniform() * (n as f64)) as u32
    }
}
fn verify(i: Input, o: Output, frames: u32) {
    if i.flags & (DRAGGING | PAUSED | INHIBITED | MOMENTUM) != 0
        || i.scroll != 0.
        || (i.flags & PLAYFUL == 0 && i.buttons & 2 != 0)
    {
        assert_eq!(o.alpha, 0, "non-zero hidden {i:?} {o:?}");
    }
    if o.alpha == 0 {
        return;
    }
    let w = f64::from(o.side);
    assert!((1..=500).contains(&o.side), "size {i:?} {o:?}");
    assert!(
        o.x >= i.left - 0.001
            && o.y >= i.top - 0.001
            && o.x + w <= i.right + 0.001
            && o.y + w <= i.bottom + 0.001,
        "screen {i:?} {o:?}"
    );
    let dx = (i.x - o.x - w).max(o.x - i.x);
    let dy = (i.y - o.y - w).max(o.y - i.y);
    assert!(
        dx >= 48. * i.scale || dy >= 20. * i.scale,
        "guard {i:?} {o:?}"
    );
    assert!((o.sprite & !MIRROR) < frames);
}
#[test]
fn mixed_pointer_activity_never_covers_the_cursor_or_loops_at_rest() {
    let frames = CLIPS.iter().map(|c| c.frames() * c.directions()).sum();
    let mut r = Stream(1_587_471);
    let mut visible = 0;
    for _pass in 0..2500 {
        let mut e = Engine::default();
        let mut i = Input {
            right: 1700.,
            bottom: 900.,
            x: 422.,
            y: 651.,
            scale: 1.,
            size: 1,
            flags: PLAYFUL,
            ..Default::default()
        };
        let mut drag = false;
        for _n in 0..800 {
            i.now += 0.002 + r.uniform() * 0.043;
            i.scroll = 0.;
            i.command = 0;
            i.flags &= PLAYFUL;
            let action = r.index(1000);
            match action {
                0..=5 => {
                    i.scale = [1., 1.25, 1.5, 2., 3., 4., 5.][r.index(7) as usize];
                    i.size = r.index(3);
                    i.left = if i.left == 0. { -1920. } else { 0. };
                    i.right = i.left + 1920.;
                    i.top = if i.left == 0. { 0. } else { -355. };
                    i.bottom = i.top + 1080.;
                }
                6..=10 => {
                    i.flags ^= PLAYFUL;
                }
                11..=15 => {
                    i.flags |= INHIBITED;
                }
                16..=19 => {
                    i.flags |= PAUSED;
                }
                20..=27 => {
                    i.command = if r.index(3) == 1 { CANCEL } else { PREVIEW };
                }
                28..=55 => {
                    i.scroll = if r.index(2) == 0 { 1. } else { -1. };
                    if r.index(4) == 0 {
                        i.flags |= MOMENTUM;
                    }
                }
                56..=89 => {
                    i.buttons = if i.buttons == 0 { 1 << r.index(3) } else { 0 };
                    drag = false;
                }
                90..=115 => {
                    i.now += r.uniform() * 30.;
                }
                116..=130 => {
                    i.x = i.left + r.uniform() * 5.;
                }
                131..=140 => {
                    i.x = i.right - r.uniform() * 4.;
                }
                141..=480 => {}
                _ => {
                    i.x += (r.uniform() - 0.5) * 95.;
                    i.y += (r.uniform() - 0.5) * 73.;
                    if i.buttons != 0 {
                        drag = true;
                    }
                }
            };
            if drag && i.buttons != 0 {
                i.flags |= DRAGGING;
            }
            i.x = i.x.clamp(i.left, i.right);
            i.y = i.y.clamp(i.top, i.bottom);
            let o = e.update(i);
            verify(i, o, frames);

            if o.alpha > 0 {
                visible += 1;
            }
        }
        i.buttons = 0;
        i.scroll = 0.;
        i.flags = PLAYFUL;
        i.command = CANCEL;
        let t0 = i.now;
        let mut stopped = false;
        for _ in 0..2000 {
            let o = e.update(i);
            verify(i, o, frames);
            if o.next_ms == 0 {
                stopped = true;
                break;
            }
            i.now += o.next_ms as f64 * 0.001;
            assert!(i.now - t0 < 28., "busy loop {i:?} {o:?}");
        }
        assert!(stopped, "timer never stopped");
    }
    assert!(
        visible > 500_000,
        "unexpectedly few visible frames: {visible}"
    );
}
