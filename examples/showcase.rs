//! Convert the built-in audition to an offline visual proof. Uses the real
//! state machine, atlas, mirroring and premultiplied resampling. No GUI.
#[allow(dead_code)]
#[path = "../src/atlas.rs"]
mod atlas;
use inkstep_core::{demo, Engine, Input, PREVIEW};
use std::io::{self, Write};
const W: usize = 840;
const H: usize = 256;
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut pet = Engine::default();
    let mut frames = atlas::Atlas::default();
    let mut rgb = vec![0; W * H * 3];
    let light = [245u8, 242, 234];
    for k in 0..(demo::DURATION * 25.) as usize {
        let t = k as f64 / 25.;
        // 2x Retina representation on a light desktop.
        let frame = pet.update(Input {
            now: t,
            x: 0.,
            y: 0.,
            right: W as f64,
            bottom: H as f64,
            scale: 2.,
            size: 2,
            command: if k == 0 { PREVIEW } else { 0 },
            ..Default::default()
        });
        let n = frame.side as usize;
        let data = frames.pixels(frame.sprite, n);
        for pixel in rgb.as_chunks_mut::<3>().0 {
            *pixel = light;
        }
        for y in 0..n {
            for x in 0..n {
                let i = (y * n + x) * 4;
                let start = ((frame.y as usize + y) * W + frame.x as usize + x) * 3;
                for c in 0..3 {
                    let bg = (light[c] as u32 * (255 - data[i + 3] as u32) + 127) / 255;
                    rgb[start + c] = data[i + 2 - c] + bg as u8;
                }
            }
        }
        out.write_all(&rgb)?;
    }
    out.flush()
}
