import struct,sys
R='/home/paul/.local/opt/cemu/run/'
def px(p):
    b=open(p,'rb').read(); off,=struct.unpack_from('<I',b,10); w,h=struct.unpack_from('<ii',b,18); s=(w*3+3)&~3
    return [b[off+(h-1-y if h>0 else y)*s:][:w*3] for y in range(abs(h))]
n=sys.argv[1:]; g=[px(R+i+'.bmp') for i in n]; rows=[]
for i in range(0,len(g),2): rows+=[a+b for a,b in zip(g[i],g[i+1])]
open(R+'sheet.bmp','wb').write(b'BM'+struct.pack('<IHHI',54+1920*len(rows),0,0,54)+struct.pack('<IiiHHIIiiII',40,640,-len(rows),1,24,0,0,0,0,0,0)+b''.join(rows))
