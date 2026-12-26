# sv.py SAVE OUT place x y dir [+flag|-flag]...: a save from the bot, moved and changed
import sys
b=bytearray(open(sys.argv[1],'rb').read()[:-4]); a=sys.argv[3:]
b[4:8]=bytes(int(v) for v in a[:4]); o=12+28+3
if a[4:] and a[4]=="strong": b[77+2]=50; b[86]=100; b[87]=0; a.pop(4)
for f in a[4:]:
    n=int(f[1:]); b[o+n//8]=b[o+n//8]|1<<n%8 if f[0]=='+' else b[o+n//8]&~(1<<n%8)&255
s=0x811c9dc5
for c in b: s=(s^c)*0x01000193&0xffffffff
open(sys.argv[2],'wb').write(bytes(b)+s.to_bytes(4,'little'))
