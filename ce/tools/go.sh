#!/bin/bash
# go.sh NAME SAVE.bin|- "tokens": U3 D2 L1 R4 walk, a = 2nd, m = mode, b = alpha, wN = wait, s = screenshot, x = clear
n=$1; d=/tmp/lk/d_$n; rm -rf $d; mkdir -p $d; cp ${DIST:-~/dev/lanternkin-ce/ce/dist}/*.8x? $d/
[ "$2" = - ] || ~/.local/opt/ferrisce/.tools/CEdev/bin/convbin -j bin -k 8xv -i $2 -o $d/LKSAVE.8xv -n LKSAVE -r > /dev/null
python3 -I - "$3" <<'P' | bash ~/.local/opt/cemu/run/fight.sh $d /tmp/lk/r_$n; bash ~/.local/opt/cemu/run/sheets.sh /tmp/lk/r_$n
import sys
print('run 2500')
D=dict(U='up',D='down',L='left',R='right')
for t in sys.argv[1].split():
    if t[0] in D: n=int(t[1:]); print(f'keydown {D[t[0]]}\nrun {int((n-.45)*178)}\nkeyup {D[t[0]]}\nrun 330')
    elif t[0]=='w': print('run',t[1:])
    elif t=='s': print('shot')
    else: print('key',dict(a='2nd',m='mode',b='alpha',x='clear',u='up',d='down',l='left',r='right')[t]); print('run 350')
P
