import sys,subprocess
# crop.py out.png k file:x,y,w,h ...  -> enlarged crops side by side (same size)
out,k=sys.argv[1],int(sys.argv[2]); fs=[]
for i,a in enumerate(sys.argv[3:]):
    f,b=a.rsplit(':',1); x,y,w,h=map(int,b.split(','))
    raw=open(f,'rb').read().split(b'\n',1)[1]; o=bytearray()
    for yy in range(h*k):
        r=((y+yy//k)*640+x)*3
        for xx in range(w): o+=raw[r+xx*3:r+xx*3+3]*k
    n=f'/tmp/crop{i}.ppm'; open(n,'wb').write(b'P6 %d %d 255\n'%(w*k,h*k)+bytes(o)); fs.append(n)
subprocess.run([sys.executable,__file__.replace('crop','png'),out,'-1']+fs,check=True)
