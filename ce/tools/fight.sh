#!/bin/bash
# fight.sh DIST_DIR OUT_DIR < commands: boot, install and launch LANTERN in CEmu, then run the commands (`shot` numbers a screenshot)
cd ~/.local/opt/cemu; T=~/ti84-games; mkdir -p "$2"; rm -f "$2"/*
{ for f in $T/artifice/arTIfiCE_v2.1.8xp $T/clibs/x/clibs/*.8xv "$1"/*.8x?; do echo "send-file auto $f"; done
printf '%s\n' 'run 1500' 'key clear' 'run 800' 'key prgm' 'run 1200' 'key enter' 'run 1200' 'key enter' 'run 1500' 'key enter' 'run 3500'
n=0; while read -r l; do if [ "$l" = shot ]; then printf 'screenshot %s/s%02d.bmp\n' "$2" $n; n=$((n+1)); else echo "$l"; fi; done
echo quit; } | timeout 110 src/tests/autotester/cemu-headless --image run/boot.ce 2>"$2/err.log" | grep -vE '^OK (run|key|keydown|keyup|screenshot|send-file)'
