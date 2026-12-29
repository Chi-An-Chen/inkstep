//! Compare logical movement steps on an identical synthetic 30-second path.
//! This is not a display refresh, frame-time or CPU benchmark.
use inkstep_core::{Engine, Input};
fn main() {
    println!("Hz,samples,visible,violations,sprite_changes,median_step_points,p95_step_points,peak_step_points");
    for hz in [30, 45, 60, 90, 120] {
        let mut e = Engine::default();
        let mut jumps = Vec::<f64>::new();
        let mut last = None;
        let mut visible = 0;
        let mut bad = 0;
        let mut imgs = 0;
        let mut last_sprite = None;
        for k in 0..hz * 30 {
            let t = k as f64 / hz as f64;
            let i = Input {
                now: t,
                x: 1471. + 128. * (t * 3.3).sin() + 22. * (t * 7.7).sin(),
                y: 158. + 55. * (t * 4.1).cos(),
                scale: 1.,
                right: 1728.,
                bottom: 1010.,
                size: 1,
                ..Default::default()
            };
            let o = e.update(i);
            if o.alpha > 0 {
                visible += 1;
                if Some(o.sprite) != last_sprite {
                    imgs += 1;
                }
                last_sprite = Some(o.sprite);
                let side = f64::from(o.side);
                if (o.x - i.x).max(i.x - o.x - side) < 48.
                    && (o.y - i.y).max(i.y - o.y - side) < 20.
                {
                    bad += 1;
                }
                if let Some((x, y)) = last {
                    jumps.push(f64::hypot(o.x - x, o.y - y));
                }
                last = Some((o.x, o.y));
            } else {
                last = None;
            }
        }
        jumps.sort_by(f64::total_cmp);
        println!(
            "{hz},{},{visible},{bad},{imgs},{:.2},{:.2},{:.2}",
            hz * 30,
            jumps[jumps.len() / 2],
            jumps[jumps.len() * 95 / 100],
            jumps[jumps.len() - 1]
        );
    }
}
