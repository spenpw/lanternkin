#!/bin/bash
# sheets.sh OUT_DIR: puts every pair of screenshots there side by side in OUT_DIR/sheet.png
cd ~/.local/opt/cemu/run; exec 9>/tmp/ss.lock; flock 9; rm -rf ss; mkdir ss; cp "$1"/s*.bmp ss/; L=$(cd ss; ls | sed 's/.bmp//;s|^|ss/|'); [ $(($(echo $L | wc -w) % 2)) = 1 ] && L="$L $(echo $L | awk '{print $NF}')"
python3 -I sheet.py $L && python3 -I png.py sheet.bmp "$1/sheet.png"
