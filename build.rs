use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "macos" {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let module = out.join("host.o");
    let target = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        _ => "x86_64",
    };
    for src in ["src/host.m", "src/host.h", "src/probe.inc", "src/menu.inc"] {
        println!("cargo:rerun-if-changed={src}");
    }
    let mut cc = Command::new("xcrun");
    cc.args([
        "clang",
        "-fobjc-arc",
        "-fblocks",
        "-std=gnu17",
        "-mmacosx-version-min=14.0",
        "-arch",
        target,
        "-O2",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-Wno-unused-parameter",
    ]);
    if env::var_os("CARGO_FEATURE_PROBE").is_some() {
        cc.arg("-DINK_PROBE=1");
    }
    let status = cc
        .args(["-c", "src/host.m", "-o"])
        .arg(&module)
        .status()
        .expect("install the Xcode command line tools");
    assert!(status.success(), "compiling the AppKit adapter failed");
    println!("cargo:rustc-link-arg={}", module.display());
    for name in ["Foundation", "AppKit", "QuartzCore", "CoreGraphics"] {
        println!("cargo:rustc-link-lib=framework={name}");
    }
    println!("cargo:rustc-link-lib=objc");
}
