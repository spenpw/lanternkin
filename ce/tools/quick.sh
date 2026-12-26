#!/bin/bash
# quick: only the program, into ce/dist
cd ~/dev/lanternkin-ce; SDK=$HOME/.local/opt/ferrisce
eval "$(grep -E "^export FERRISCE_" ce/build.sh)"
(cd "$SDK" && source ./env.sh > /dev/null 2>&1; cd "$OLDPWD/ce" && "$SDK/compiler/bin/cargo" ce build) > /tmp/lk/ce.log 2>&1 || { grep -E '^(error|warning: unus)' -A12 /tmp/lk/ce.log | head -${1:-90}; exit 1; }
grep -E '^warning' -A5 /tmp/lk/ce.log | head -30
python3 -I ce/frames.py ce/target/ez80-none-elf/release/ce/LANTERN.s 900
rm -f ce/dist/LANTERN*; cp ce/target/ez80-none-elf/release/ce/LANTERN*.8x? ce/dist/
bash ce/repack.sh "$SDK/.tools/CEdev/bin/convbin" ce/dist
wc -c ce/dist/LANTERN* | tail -1
