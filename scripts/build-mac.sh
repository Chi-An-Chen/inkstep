#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=14.0
arch=aarch64-apple-darwin
dest="${1:-$PWD/dist}"
cargo build --release --locked --target "$arch" -p inkstep
app="$dest/Inkstep.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp assets/Info.plist "$app/Contents/Info.plist"
cp THIRD-PARTY-NOTICES.txt assets/Inkstep.icns "$app/Contents/Resources/"
cp "${CARGO_TARGET_DIR:-target}/$arch/release/inkstep" "$app/Contents/MacOS/inkstep"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --verbose=2 "$app"
printf '%s\n' "$app"
