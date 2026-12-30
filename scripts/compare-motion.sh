#!/bin/bash
# Compare local, dependency-free Rust cores. No UI or network access.
set -eu -o pipefail
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
git archive 4077559504422bc0719e7aed56d1c63e5fad8834 core/src | tar -xf - -C "$out"
rustc -O --edition=2021 --crate-type rlib --crate-name baseline "$out/core/src/lib.rs" -o "$out/libbaseline.rlib"
rustc -O --edition=2021 --crate-type rlib --crate-name current core/src/lib.rs -o "$out/libcurrent.rlib"
rustc -O --edition=2021 scripts/compare-motion.rs --extern baseline="$out/libbaseline.rlib" \
    --extern current="$out/libcurrent.rlib" -o "$out/compare"
"$out/compare"
