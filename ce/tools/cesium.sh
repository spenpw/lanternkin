#!/bin/bash
# cesium.sh OUT_DIR enter|del DOWNS [FILE...] < commands: install Cesium (del removes its installer), pick the entry DOWNS down, run commands
cd ~/.local/opt/cemu; T=~/ti84-games; D=$1; K=$2; N=$3; shift 3; mkdir -p $D; rm -f $D/*
{ for f in $T/artifice/arTIfiCE_v2.1.8xp $T/clibs/x/clibs/*.8xv $T/cesium/x/cesium/cesium_english.zx0.8xp "$@"; do echo "send-file auto $f"; done
printf '%s\n' 'run 1500' 'key clear' 'run 800' 'key prgm' 'run 1200' 'key enter' 'run 1200' 'key enter' 'run 1500' 'key enter' 'run 6000' 'key enter' 'run 3000' "key $K" 'run 3000' 'key mode' 'run 2000' 'key clear' 'run 800' 'key apps' 'run 2000' 'key down' 'run 600' 'key enter' 'run 3000'
for i in $(seq $N); do echo 'key down'; echo 'run 700'; done
n=0; while read -r l; do if [ "$l" = shot ]; then printf 'screenshot %s/s%02d.bmp\n' $D $n; n=$((n+1)); else echo "$l"; fi; done; echo quit; } | timeout 110 src/tests/autotester/cemu-headless --image run/boot.ce 2>$D/err.log | grep -v '^OK'; bash run/sheets.sh $D
