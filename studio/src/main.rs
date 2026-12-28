// The character model is reserved artwork. See ARTWORK.md.
#[path = "../../assets/kitten.rs"]
mod kitten;
mod render;
use inkstep_core::art::{Clip, CLIPS, SIDE};
use miniz_oxide::deflate::compress_to_vec;
use std::{fs, io::Write, path::Path};

fn tga(dst: &Path, side: usize, data: &[u8]) {
    let mut file = std::fs::File::create(dst).unwrap();
    let mut header = [0u8; 18];
    header[2] = 2;
    header[12..14].copy_from_slice(&(side as u16).to_le_bytes());
    header[14..16].copy_from_slice(&(side as u16).to_le_bytes());
    header[16] = 32;
    header[17] = 40;
    file.write_all(&header).unwrap();
    let mut straight = data.to_vec();
    for p in straight.as_chunks_mut::<4>().0 {
        if p[3] > 0 {
            for i in 0..3 {
                p[i] = (p[i] as u32 * 255 / p[3] as u32) as u8;
            }
        }
    }
    file.write_all(&straight).unwrap();
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let out = Path::new(
        args.get(2)
            .expect("usage: inkstep-studio [bake|proof|icon] PATH"),
    );
    match args[1].as_str() {
        "proof" => {
            fs::create_dir_all(out).unwrap();
            use Clip::*;
            for (i, (clip, d, t)) in [
                (Stand, 0, 0.),
                (Stand, 2, 0.),
                (Stand, 4, 0.),
                (Walk, 6, 0.15),
                (Stand, 8, 0.),
                (Paw, 0, 0.32),
                (Pounce, 0, 0.51),
                (Stretch, 0, 0.5),
                (Sit, 0, 0.28),
                (Sleep, 0, 0.),
                (Peek, 0, 0.45),
                (Roll, 0, 0.57),
                (Wash, 0, 0.4),
                (Run, 3, 0.56),
                (Dizzy, 0, 0.74),
            ]
            .into_iter()
            .enumerate()
            {
                let n = 320;
                tga(
                    &out.join(format!("{i:02}.tga")),
                    n,
                    &kitten::render(clip, d, t, n, 3, false),
                );
            }
        }
        "icon" => tga(
            out,
            1024,
            &kitten::render(Clip::Stand, 0, 0., 1024, 2, true),
        ),
        "bake" => bake(out),
        _ => panic!("unknown studio command"),
    }
}

fn bake(out: &Path) {
    let all = CLIPS
        .into_iter()
        .flat_map(|clip| {
            (0..clip.directions()).flat_map(move |d| (0..clip.frames()).map(move |f| (clip, d, f)))
        })
        .collect::<Vec<_>>();
    let now = std::time::Instant::now();
    let mut entries = vec![Vec::new(); all.len()];
    let n = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(4)
        .clamp(1, 6);
    let count = all.len().div_ceil(n);
    std::thread::scope(|scope| {
        for (tasks, slots) in all.chunks(count).zip(entries.chunks_mut(count)) {
            scope.spawn(move || {
                for (&(clip, d, f), data) in tasks.iter().zip(slots.iter_mut()) {
                    let t = f as f32 / clip.frames() as f32;
                    let mut pixels = kitten::render(clip, d, t, SIDE, 3, false);
                    for row in pixels.as_chunks_mut::<{ 4 * SIDE }>().0 {
                        for k in (4..row.len()).rev() {
                            row[k] = row[k].wrapping_sub(row[k - 4]);
                        }
                    }
                    *data = compress_to_vec(&pixels, 6);
                }
            });
        }
    });
    let mut bytes = b"INK1".to_vec();
    bytes.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    let mut offset = (8 + 4 * (entries.len() + 1)) as u32;
    bytes.extend_from_slice(&offset.to_le_bytes());
    for data in &entries {
        offset += data.len() as u32;
        bytes.extend_from_slice(&offset.to_le_bytes());
    }
    for data in entries {
        bytes.extend_from_slice(&data);
    }
    fs::write(out, &bytes).unwrap();
    println!(
        "{} frames, {} bytes, {:.2}s",
        all.len(),
        bytes.len(),
        now.elapsed().as_secs_f32()
    );
}
