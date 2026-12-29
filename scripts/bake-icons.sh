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
cp "$icons/icon_256x256.png" docs/Inkstep-icon.png
# Windows picks the closest native resource for the tray and Explorer.
win=()
index=0
for size in 16 20 24 32 40 48 64 96 128 256; do
  win+=(-map 0:v -filter:v:$index "scale=$size:$size:flags=lanczos")
  index=$((index + 1))
done
ffmpeg -loglevel error -y -i "$root/portrait.tga" "${win[@]}" -c:v png -pix_fmt rgba assets/Inkstep.ico
