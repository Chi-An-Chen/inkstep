# Contributing to Inkstep

[English guide](README.md) · [繁體中文使用說明](README.zh-TW.md) · [Security reports](SECURITY.md)

A useful bug report includes a short mouse gesture, the mode, the expected result and what appeared on screen. For multi-display issues, describe which screen is on the left or above the other and give the scale factors. Please use sample text and remove private information.

## Where to make a change

| Area | Entry point |
| --- | --- |
| Timing, gestures and wake-up behavior | [Rust state machine](core/src/lib.rs) |
| Wheel, approach, loop and shake detection | [Gesture recognition](core/src/gestures.rs) |
| Settle, rest rotation and sleep | [Idle behavior](core/src/rest.rs) |
| Pointer clearance and monitor edges | [Geometry](core/src/geometry.rs) |
| Decoded frames and cache limits | [Atlas](src/atlas.rs) |
| Shared action names, hints, preview clips and gesture switches | [Repertoire](src/repertoire.rs) |
| AppKit settings, preview and checks | [Preferences](src/preferences.inc), [interactive scene](src/scene.inc), [native probes](src/settings-probe.inc) |
| Windows settings and live preview | [Controls](src/windows/settings.rs), [preview](src/windows/settings/preview.rs) |
| AppKit overlay, scheduling and wake-up | [macOS host](src/host.m) |
| Win32 window, Raw Input and tray menu | [Windows host](src/windows.rs) |
| Windows preferences and exclusion names | [Settings](src/windows/preferences.rs) |
| General-purpose offline rasterizer | [Renderer](studio/src/render.rs) |

The [software license](LICENSE) and [artwork terms](ARTWORK.md) have different scopes. Please keep software-only patches independent of the reserved character design. If a change touches artwork, describe its provenance and permissions.

## Verification

Run from the workspace root with Rust stable and the platform's native development tools. The [pointer tests](core/tests/pointer.rs) and [timed interaction traces](core/tests/workflows.rs) use synthetic coordinates and monotonic time. They do not move the real cursor.

```sh
cargo fmt --all -- --check
cargo test --workspace --release --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

With a full Git history on macOS, run `./scripts/compare-motion.sh` to compare the current core with 0.2.0 across six paths on a common time grid. See the [measurement notes](docs/validation.md).

For a gesture change, test the original failure and the nearest ordinary gesture that should still work. For native changes, check dragging through the overlay, pausing, resuming and switching displays. Report what you ran on hardware separately from cross-compilation.

For a distributable build, use the platform scripts in the [build guide](README.md#build-and-run) from a clean checkout. They include the notices and remap local project and Cargo paths in Rust diagnostics embedded in the binaries. Check the staged files for private paths and debug artifacts before sharing, especially when using a different linker. See [artwork permissions](ARTWORK.md) for builds that include the cat.

### Cross-build Windows x64 from macOS

With the `x86_64-pc-windows-gnullvm` Rust target and LLVM-MinGW on PATH, run the following. The PowerShell script also stages the license notices under `dist/Inkstep-Windows-x64/`.

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
pwsh -NoProfile -File ./scripts/build-windows.ps1 -Target x86_64-pc-windows-gnullvm
```

### Reproduce the artwork locally

Building the app uses the checked-in frames and icons. To verify a render without overwriting them, write to a scratch directory. The byte comparison is a same-toolchain check. Different math libraries or targets can change rasterization.

```sh
mkdir -p scratch
cargo run -p inkstep-studio --release --locked -- bake scratch/ink.pack
cmp assets/ink.pack scratch/ink.pack
```

The optional `scripts/bake-icons.sh` and `scripts/showcase.sh` replace the tracked icons and preview. Both require FFmpeg. The icon script also uses macOS iconutil.

## 提交前

請把平台、縮放比例、使用模式與最短重現步驟寫清楚。手勢修改請在 [Rust 測試](core/tests/pointer.rs) 中加入原本失敗和相鄰正常的操作。執行上方格式、測試與 Clippy 檢查，區分實機驗證和交叉編譯結果。美術原稿與程式採不同授權，詳見[美術權利範圍](ARTWORK.md)。
