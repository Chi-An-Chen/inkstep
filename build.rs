use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        build_icon();
        return;
    }
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "macos" {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let module = out.join("host.o");
    let target = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        _ => "x86_64",
    };
    for src in [
        "src/host.m",
        "src/host.h",
        "src/probe.inc",
        "src/menu.inc",
        "src/scene.inc",
        "src/preferences.inc",
        "src/settings-probe.inc",
        "assets/window.inc",
        "assets/menu-icon.inc",
    ] {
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
    println!("cargo:rustc-link-arg-bin=inkstep={}", module.display());
    for name in [
        "Foundation",
        "AppKit",
        "QuartzCore",
        "CoreGraphics",
        "UniformTypeIdentifiers",
    ] {
        println!("cargo:rustc-link-lib=framework={name}");
    }
    println!("cargo:rustc-link-lib=objc");
}

fn build_icon() {
    println!("cargo:rerun-if-changed=assets/Inkstep.ico");
    println!("cargo:rerun-if-changed=assets/inkstep.rc");
    println!("cargo:rerun-if-changed=assets/inkstep.manifest");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let file = out.join(if msvc { "icon.res" } else { "icon.o" });
    let result = if msvc {
        Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&file)
            .arg("assets/inkstep.rc")
            .status()
    } else {
        Command::new("x86_64-w64-mingw32-windres")
            .args(["assets/inkstep.rc", "-O", "coff", "-o"])
            .arg(&file)
            .status()
    };
    match result {
        Ok(status) if status.success() => {
            if msvc {
                println!("cargo:rustc-link-arg-bin=inkstep=/MANIFEST:NO");
            }
            println!("cargo:rustc-link-arg-bin=inkstep={}", file.display());
        }
        _ => {
            println!("cargo:warning=Windows resource compiler unavailable. Building without the optional Explorer icon.");
        }
    }
}
