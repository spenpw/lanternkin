#!/bin/bash
# faces.sh OUT kin...: battle-size portraits, six to a panel, three panels across.
cd "$(dirname "$0")/.."; cargo build -q --release --example closeup || exit 1; o=$1; shift; f=(); i=0
while [ $# -gt 0 ]; do i=$((i+1)); target/release/examples/closeup "${@:1:6}"; cp shots/close.ppm shots/f$i.ppm; f+=(f$i.ppm); shift $(( $# < 6 ? $# : 6 )); done
cd shots; python3 -I ../.tools/png.py $o.png 3 "${f[@]}"
