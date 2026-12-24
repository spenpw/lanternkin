#!/bin/bash
cd "$(dirname "$0")/.."; cargo build -q --release --example gallery 2>&1 | grep -E "^error" -A9
rm -f shots/gal/*.ppm; for p in 0 1 2 3 4; do target/release/examples/gallery shots/gal $p & done; wait
cd shots/gal; ls *.ppm | wc -l
