#!/bin/bash
# repack.sh CONVBIN DIR: cuts the program in DIR into 15 KB pieces, which fit into the gaps of a full archive. Real calculators stop answering when sent the 64 KB ones
# that the toolchain makes, as each of those needs a whole empty block of the archive.
set -euo pipefail
cd "$2"
python3 -I - <<'P'
import glob, sys
parts = sorted(glob.glob('LANTERN.8xp.*.8xv'))
if not parts: sys.exit('The program is no longer in pieces: leave out repack.sh.')
out = b'\xef\x7b' # the mark of a program, which the pieces leave out
for p in parts:
    b = open(p, 'rb').read()
    out += b[74:74 + int.from_bytes(b[72:74], 'little')]
open('whole.bin', 'wb').write(out)
P
rm LANTERN.8xp*
"$1" -r -k 8xp -m 15000 -u -n LANTERN -j bin -i whole.bin -o LANTERN.8xp > /dev/null
rm whole.bin
