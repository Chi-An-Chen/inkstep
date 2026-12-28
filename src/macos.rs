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
