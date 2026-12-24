#!/bin/bash
# crop.sh OUT K x,y,w,h ... : enlarged crops of shots/close.ppm
cd "$(dirname "$0")/../shots"; o=$1; k=$2; shift 2; a=(); for b in "$@"; do a+=("close.ppm:$b"); done; python3 -I ../.tools/crop.py $o.png $k "${a[@]}"
