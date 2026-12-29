//! A small per-frame compressed atlas and bounded cache shared by both hosts.
//! Decode on demand. A sleeping kitten does not need the full animation resident.
use inkstep_core::art::{MIRROR, SIDE};
use miniz_oxide::inflate::decompress_to_vec_with_limit;
const PACK: &[u8] = include_bytes!("../assets/ink.pack");
// One breathing cycle needs 24 × 160 × 160 × 4 bytes on the Mac. Keeping
// it intact avoids evicting the next frame just before the second cycle.
const MAX_BYTES: usize = 3 * 1024 * 1024;
const MAX_ENTRIES: usize = 32;
struct Tile {
    sprite: u32,
    side: usize,
    data: Vec<u8>,
}
#[derive(Default)]
pub(crate) struct Atlas {
    tiles: std::collections::VecDeque<Tile>,
    bytes: usize,
    #[cfg(test)]
    decodes: usize,
}
fn number(offset: usize) -> usize {
    u32::from_le_bytes(PACK[offset..offset + 4].try_into().unwrap()) as usize
}
fn decode(sprite: u32) -> Vec<u8> {
    let k = (sprite & !MIRROR) as usize;
    let offset = 8 + 4 * k;
    let packed = &PACK[number(offset)..number(offset + 4)];
    let mut pixels = decompress_to_vec_with_limit(packed, 4 * SIDE * SIDE).expect("built-in atlas");
    assert_eq!(pixels.len(), 4 * SIDE * SIDE);
    for row in pixels.as_chunks_mut::<{ 4 * SIDE }>().0 {
        for j in 4..row.len() {
            row[j] = row[j].wrapping_add(row[j - 4]);
        }
        if sprite & MIRROR != 0 {
            row.as_chunks_mut::<4>().0.reverse();
        }
    }
    pixels
}
/// Resample premultiplied channels together so translucent edges have no dark halo.
fn resize(pixels: Vec<u8>, n: usize) -> Vec<u8> {
    if n == SIDE {
        return pixels;
    }
    assert!((1..=512).contains(&n));
    let map: Vec<_> = (0..n)
        .map(|i| {
            let src = (((i as f64 + 0.5) * SIDE as f64 / n as f64 - 0.5) * 256.)
                .round()
                .clamp(0., ((SIDE - 1) * 256 - 1) as f64) as usize;
            (src >> 8, (src & 255) as u32)
        })
        .collect();
    let mut dst = vec![0; n * n * 4];
    for (j, &(y, v)) in map.iter().enumerate() {
        for (i, &(x, u)) in map.iter().enumerate() {
            let begin = (y * SIDE + x) * 4;
            let a = &pixels[begin..begin + 8];
            let b = &pixels[begin + SIDE * 4..begin + SIDE * 4 + 8];
            for c in 0..4 {
                let t = a[c] as u32 * (256 - u) + a[c + 4] as u32 * u;
                let s = b[c] as u32 * (256 - u) + b[c + 4] as u32 * u;
                dst[(j * n + i) * 4 + c] = ((t * (256 - v) + s * v + 32768) >> 16) as u8;
            }
        }
    }
    dst
}
impl Atlas {
    pub fn pixels(&mut self, sprite: u32, side: usize) -> &[u8] {
        if let Some(k) = self
            .tiles
            .iter()
            .position(|x| x.sprite == sprite && x.side == side)
        {
            if k > 0 {
                let tile = self.tiles.remove(k).unwrap();
                self.tiles.push_front(tile);
            }
        } else {
            #[cfg(test)]
            {
                self.decodes += 1;
            }
            let data = resize(decode(sprite), side);
            while self.tiles.len() >= MAX_ENTRIES || self.bytes + data.len() > MAX_BYTES {
                self.bytes -= self.tiles.pop_back().unwrap().data.len();
            }
            self.bytes += data.len();
            self.tiles.push_front(Tile { sprite, side, data });
        }
        &self.tiles[0].data
    }
    pub fn clear(&mut self) {
        self.tiles.clear();
        self.bytes = 0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_frame_is_premultiplied_and_has_clear_edges() {
        let expected: u32 = inkstep_core::art::CLIPS
            .iter()
            .map(|c| c.frames() * c.directions())
            .sum();
        assert_eq!(&PACK[0..4], b"INK1");
        assert_eq!(number(4), expected as usize);
        for id in 0..expected {
            let p = decode(id);
            let mut filled = 0;
            for (n, &[b, g, r, a]) in p.as_chunks::<4>().0.iter().enumerate() {
                assert!(b <= a && g <= a && r <= a);
                if a > 0 {
                    filled += 1;
                    assert!(
                        (1..SIDE - 1).contains(&(n % SIDE)) && (1..SIDE - 1).contains(&(n / SIDE)),
                        "frame {id} clipped"
                    );
                }
            }
            assert!(filled > 500);
        }
    }
    #[test]
    fn second_breath_uses_only_the_decoded_frames() {
        let mut cache = Atlas::default();
        let sleep = inkstep_core::art::Clip::Sleep;
        for _ in 0..2 {
            for i in 0..sleep.frames() {
                cache.pixels(sleep.sprite(0, i, true), SIDE);
            }
        }
        assert_eq!(cache.decodes, sleep.frames() as usize);
        cache.clear();
        assert!(cache.tiles.is_empty());
        assert_eq!(cache.bytes, 0);
    }
    #[test]
    fn cache_is_bounded_at_large_scale() {
        let mut cache = Atlas::default();
        for i in 0..75 {
            cache.pixels(i, 400);
            assert!(cache.bytes <= MAX_BYTES);
        }
        let p = cache.pixels(7, SIDE).to_vec();
        let q = cache.pixels(7 | MIRROR, SIDE);
        for i in 0..SIDE * SIDE {
            let j = (i / SIDE) * SIDE + SIDE - 1 - i % SIDE;
            assert_eq!(p[i * 4..i * 4 + 4], q[j * 4..j * 4 + 4]);
        }
    }
}
