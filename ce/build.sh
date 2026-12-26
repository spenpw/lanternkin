#!/bin/bash
# Build the calculator edition into ce/dist. FERRISCE is where FerrisCE and its built compiler live.
set -euo pipefail
cd "$(dirname "$0")/.."
SDK=${FERRISCE:-$HOME/.local/opt/ferrisce}
[ -x "$SDK/.tools/ce-opt" ] || { echo "No built FerrisCE in $SDK. Set FERRISCE to its folder."; exit 1; }
ln -sfn "$SDK" ce/ferrisce
rm -rf ce/gen ce/dist; mkdir -p ce/dist
CONVBIN=$SDK/.tools/CEdev/bin/convbin cargo run -q --release --example ce_assets
for f in ce/gen/LK*.bin; do n=$(basename "$f" .bin); "$SDK/.tools/CEdev/bin/convbin" -j bin -k 8xv -i "$f" -o "ce/dist/$n.8xv" -n "$n" -r > /dev/null; done
# The program runs from memory, where it and two libraries (3 KB) have about 148 KB. These make the compiler share more code and reach further
# into the stack with short instructions, which saves 9 KB of it.
export FERRISCE_OPT_FLAGS="-enable-merge-functions -ir-outliner -inlinehint-threshold=0 -inlinecold-threshold=0 -inline-threshold=-5 -unroll-threshold=0 -enable-gvn-sink -enable-load-pre=false -enable-pre=false"
export FERRISCE_LLC_FLAGS="--z80-frame-bias-policy=auto"
(cd "$SDK" && source ./env.sh > /dev/null 2>&1; cd "$OLDPWD/ce" && "$SDK/compiler/bin/cargo" ce build)
python3 -I ce/frames.py ce/target/ez80-none-elf/release/ce/LANTERN.s 900
cp ce/target/ez80-none-elf/release/ce/LANTERN*.8x? ce/dist/
bash ce/repack.sh "$SDK/.tools/CEdev/bin/convbin" ce/dist
ls -l ce/dist
