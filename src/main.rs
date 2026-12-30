#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod atlas;
use inkstep_core::{Engine, Input, Output};
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "macos", target_os = "windows", test))]
mod repertoire;
#[cfg(target_os = "windows")]
mod windows;

#[derive(Default)]
struct Pet {
    engine: Engine,
    atlas: atlas::Atlas,
}
impl Pet {
    fn new() -> Self {
        Self::default()
    }
    fn update(&mut self, i: Input) -> Output {
        let out = self.engine.update(i);
        // The native surface owns its last frame. Drop decoded frames when
        // there is no more work, even if the sleeping silhouette stays up.
        if out.next_ms == 0 {
            self.atlas.clear();
        }
        out
    }
    fn pixels(&mut self, sprite: u32, side: usize) -> &[u8] {
        self.atlas.pixels(sprite, side)
    }
}
fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
    #[cfg(target_os = "windows")]
    windows::run();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    eprintln!("Inkstep supports macOS and Windows.");
}
