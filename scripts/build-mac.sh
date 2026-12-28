#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=14.0
arch=aarch64-apple-darwin
dest="${1:-$PWD/dist}"

# Rust panic locations can contain the builder's username even after stripping.
# Use Cargo's separator so paths with spaces remain one argument on Rust 1.88+.
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
[[ "$cargo_home" = /* ]] || cargo_home="$PWD/$cargo_home"
sep=$'\x1f'
flags="${RUSTFLAGS:-}"
flags="${CARGO_ENCODED_RUSTFLAGS:-${flags// /$sep}}"
export CARGO_ENCODED_RUSTFLAGS="${flags:+$flags$sep}--remap-path-prefix=$PWD=inkstep${sep}--remap-path-prefix=$cargo_home=cargo"
cargo build --release --locked --target "$arch" -p inkstep
app="$dest/Inkstep.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp assets/Info.plist "$app/Contents/Info.plist"
cp LICENSE ARTWORK.md THIRD-PARTY-NOTICES.txt assets/Inkstep.icns "$app/Contents/Resources/"
cp "${CARGO_TARGET_DIR:-target}/$arch/release/inkstep" "$app/Contents/MacOS/inkstep"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --verbose=2 "$app"
printf '%s\n' "$app"
