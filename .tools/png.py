import sys,zlib,struct,glob
# usage: png.py out.png cols files... : montage at 2x
out,cols,fs=sys.argv[1],int(sys.argv[2]),sys.argv[3:]; one=cols==-1; cols=abs(cols)
ims=[]
for f in fs:
    d=open(f,'rb').read(); h,b=d.split(b'\n',1); _,w,hh,_=h.split(); ims.append((int(w),int(hh),b))
w,h=ims[0][:2]; k=1 if one or cols>2 else 2
rows=-(-len(ims)//cols); W,H=w*cols*k,h*rows*k
buf=bytearray()
for y in range(H):
    buf.append(0); r,yy=divmod(y//k,h)
    for c in range(cols):
        i=r*cols+c
        line=ims[i][2][yy*w*3:(yy+1)*w*3] if i<len(ims) else bytes(w*3)
        buf+= line if k==1 else b''.join(line[j:j+3]*2 for j in range(0,w*3,3))
ch=lambda t,d: struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
open(out,'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+ch(b'IDAT',zlib.compress(bytes(buf)))+ch(b'IEND',b''))
