//! Deterministic common-time comparisons for scripts/compare-motion.sh.
type Point = (f64, f64);
fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

const PATHS: [&str; 6] = ["corner", "wide", "fast", "fine", "circle", "small"];
fn motion(name: &str, t: f64) -> (f64, f64) {
    match name {
        "corner" => (
            1471. + 128. * (t * 3.3).sin() + 22. * (t * 7.7).sin(),
            158. + 55. * (t * 4.1).cos(),
        ),
        "wide" => (700. + 450. * (2.1 * t).sin(), 420. + 90. * (2.7 * t).sin()),
        "fast" => (700. + 650. * (3.1 * t).sin(), 420. + 390. * (5.7 * t).sin()),
        "fine" => (
            800. + (t * 0.7).cos() * 240. + (t * 7.7).cos() * 13.,
            480. + (t * 0.9).sin() * 130. + (t * 8.5).sin() * 11.,
        ),
        "circle" => (800. + (t * 1.5).cos() * 310., 380. + (t * 1.5).sin() * 310.),
        "small" => (800. + (t * 6.).sin() * 120., 480. + (t * 6.).cos() * 120.),
        _ => unreachable!(),
    }
}
// Sample the exact same timestamps with two versions of the input ABI.
fn trace(old: bool, hz: usize, name: &str, scale: f64) -> Vec<Option<Point>> {
    let mut before = baseline::Engine::default();
    let mut after = current::Engine::default();
    let mut common = vec![];
    let stop = name == "stop";
    for k in 0..=if stop { 5 * hz / 2 } else { 30 * hz } {
        let t = k as f64 / hz as f64;
        let (x, y) = if stop {
            (300. + 400. * t.min(1.), 420.)
        } else {
            motion(name, t)
        };
        macro_rules! update {
            ($e:expr,$c:ident,$flags:expr)=>{{
                let out=$e.update($c::Input{now:t,x:x*scale,y:y*scale,right:1728.*scale,
                    bottom:1010.*scale,size:1,scale,flags:$flags,..Default::default()});
                let r=f64::from(out.side)*0.5;
                (out.alpha>0).then_some(((out.x+r)/scale,(out.y+r)/scale))
            }}
        }
        let frame = if old {
            update!(before, baseline, 0)
        } else {
            update!(
                after,
                current,
                match hz {
                    90 => current::FAST_90,
                    120 => current::FAST_120,
                    _ => 0,
                }
            )
        };
        if (stop && k >= hz) || (!stop && k % (hz / 30) == 0) {
            common.push(frame)
        }
    }
    common
}

fn main() {
    for scale in [1., 2.] {
        for hz in [90, 120] {
            let mut deltas = [vec![], vec![]];
            for path in PATHS {
                let a = trace(true, 60, path, scale);
                let b = trace(true, hz, path, scale);
                let c = trace(false, 60, path, scale);
                let d = trace(false, hz, path, scale);
                for i in 0..a.len() {
                    if let (Some(p), Some(q), Some(r), Some(s)) = (a[i], b[i], c[i], d[i]) {
                        deltas[0].push(distance(p, q));
                        deltas[1].push(distance(r, s));
                    }
                }
            }
            for (label, mut row) in ["0.2.0", "current"].into_iter().zip(deltas) {
                row.sort_by(f64::total_cmp);
                let n = row.len();
                let mean = row.iter().sum::<f64>() / n as f64;
                let p95 = row[(n * 95).div_ceil(100) - 1];
                println!("{label} {scale}x 60/{hz} Hz, {n} common visible samples, mean {mean:.2} pt, p95 {p95:.2} pt");
            }
        }
        for old in [true, false] {
            let frames = trace(old, 60, "stop", scale);
            let end = frames.last().unwrap().unwrap();
            let over = frames
                .iter()
                .flatten()
                .map(|p| p.0 - end.0)
                .fold(0., f64::max);
            let stable = frames
                .iter()
                .rposition(|o| o.is_none_or(|p| distance(p, end) > 2.))
                .map_or(0, |k| k + 1);
            println!(
                "{} {scale}x 60 Hz, overshoot {over:.1} pt, steady within 2 pt at {:.1} ms",
                if old { "0.2.0" } else { "current" },
                stable as f64 * 1000. / 60.
            );
        }
    }
}
