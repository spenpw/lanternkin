"""Convert CEmu's 24-bit BMP screenshots to PNG: png.py IN.bmp OUT.png"""
import struct, sys, zlib
b = open(sys.argv[1], 'rb').read()
off, = struct.unpack_from('<I', b, 10); w, h = struct.unpack_from('<ii', b, 18)
stride = (w * 3 + 3) & ~3; rows = []
for y in range(abs(h)):
    r = b[off + (abs(h)-1-y if h > 0 else y) * stride:][:w*3]
    o = bytearray(w*3); o[0::3], o[1::3], o[2::3] = r[2::3], r[1::3], r[0::3]
    rows.append(b'\0' + bytes(o))
c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
open(sys.argv[2], 'wb').write(b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', w, abs(h), 8, 2, 0, 0, 0)) + c(b'IDAT', zlib.compress(b''.join(rows))) + c(b'IEND', b''))
