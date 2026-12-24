#!/bin/bash
# sheets.sh OUT FROM COUNT: build, then one montage of a run of kin.
cd "$(dirname "$0")/.."; cargo build -q --release --example sheet || exit 1
rm -f shots/sheet_*.ppm; target/release/examples/sheet $2 $3; cd shots; python3 -I ../.tools/png.py $1.png 2 sheet_*.ppm
