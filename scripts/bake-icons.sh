#!/bin/bash
# Optional macOS asset maintenance. The normal build uses the checked-in icons.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p inkstep-studio --release --locked
tools="${CARGO_TARGET_DIR:-target}/release"
root="${CARGO_TARGET_DIR:-target}/icons"
icons="$root/Inkstep.iconset"
mkdir -p "$icons"
"$tools/inkstep-studio" icon "$root/portrait.tga"
for size in 16 32 128 256 512; do
  for ratio in 1 2; do
    side=$((size * ratio))
    suffix=""
    if [ "$ratio" -eq 2 ]; then suffix="@2x"; fi
    ffmpeg -loglevel error -y -i "$root/portrait.tga" -vf "scale=$side:$side:flags=lanczos" -frames:v 1 "$icons/icon_${size}x${size}$suffix.png"
  done
done
iconutil -c icns "$icons" -o assets/Inkstep.icns
ffmpeg -loglevel error -y -i "$root/portrait.tga" -vf "scale=128:128:flags=lanczos" -frames:v 1 assets/Inkstep.ico
