#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p docs
cargo run --release --locked --example showcase -p inkstep |
  ffmpeg -y -loglevel error -f rawvideo -pixel_format rgb24 -video_size 840x256 -framerate 25 -i - \
    -filter_complex 'split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4' \
    -loop 0 docs/Inkstep.gif
