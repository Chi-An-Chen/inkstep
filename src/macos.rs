//! AppKit owns the main thread. The Rust companion lives until NSApplication
//! exits. Each frame is copied by the host before the next mutable call.
use crate::{Input, Output, Pet};
use std::ffi::c_void;

unsafe extern "C" {
    fn ink_run(pet: *mut c_void);
}
pub fn run() {
    let mut pet = Pet::new();
    unsafe { ink_run((&mut pet as *mut Pet).cast()) };
}

#[no_mangle]
unsafe extern "C" fn ink_tick(pet: *mut c_void, input: *const Input, output: *mut Output) {
    *output = (*pet.cast::<Pet>()).update(*input);
}
#[no_mangle]
unsafe extern "C" fn ink_image(pet: *mut c_void, sprite: u32, side: u32) -> *const u8 {
    (*pet.cast::<Pet>()).pixels(sprite, side as usize).as_ptr()
}
#[test]
fn abi_layout_matches_appkit() {
    assert_eq!(std::mem::size_of::<Input>(), 96);
    assert_eq!(std::mem::size_of::<Output>(), 40);
}

use crate::repertoire::{sample, ACTIONS};
use inkstep_core::art::Clip;

#[no_mangle]
extern "C" fn ink_action_count() -> u32 {
    ACTIONS.len() as u32
}

// The static UTF-8 slices are valid until process exit. No ownership transfer.
#[no_mangle]
unsafe extern "C" fn ink_label(index: u32, hint: bool, len: *mut usize) -> *const u8 {
    let text = ACTIONS
        .get(index as usize)
        .map_or("", |a| if hint { a.hint } else { a.title });
    *len = text.len();
    text.as_ptr()
}
#[no_mangle]
extern "C" fn ink_duration(index: u32) -> f64 {
    ACTIONS.get(index as usize).map_or(0., |a| a.duration)
}
#[no_mangle]
extern "C" fn ink_disable(index: u32) -> u32 {
    ACTIONS.get(index as usize).map_or(0, |a| a.disable)
}
#[no_mangle]
extern "C" fn ink_action(index: u32, elapsed: f64) -> u32 {
    sample(index as usize, elapsed)
}
#[no_mangle]
extern "C" fn ink_stride(distance: f64, left: bool) -> u32 {
    if distance < 0. {
        Clip::Sit.sprite(0, 0, false)
    } else {
        Clip::Walk.sprite(if left { -4 } else { 4 }, (distance * 0.23) as u32, false)
    }
}
#[no_mangle]
extern "C" fn ink_rate(flags: u32) -> f64 {
    inkstep_core::response_rate(flags)
}
#[no_mangle]
unsafe extern "C" fn ink_clear(pet: *mut c_void) {
    (*pet.cast::<Pet>()).atlas.clear();
}
#[no_mangle]
extern "C" fn ink_playful_only(index: u32) -> bool {
    ACTIONS
        .get(index as usize)
        .is_some_and(|a| a.playful_only())
}
