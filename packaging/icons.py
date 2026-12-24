#!/usr/bin/env python3
"""Redraws the app icons from the game's own art. Run after changing how the kin look."""
import pathlib, struct, subprocess, tempfile, zlib
R = pathlib.Path(__file__).resolve().parent.parent
def icon(path, n, *flags):
    with tempfile.TemporaryDirectory() as d:
        raw = pathlib.Path(d) / "icon"
        subprocess.run(["cargo", "run", "-q", "--example", "icon", str(n), str(raw), *flags], cwd=R, check=True)
        px = raw.read_bytes()
    c = lambda t, b: struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b))
    rows = b"".join(b"\0" + px[y*n*4:(y+1)*n*4] for y in range(n))
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + c(b"IHDR", struct.pack(">IIBBBBB", n, n, 8, 6, 0, 0, 0)) + c(b"IDAT", zlib.compress(rows, 9)) + c(b"IEND", b""))
for n in (32, 48, 64, 128, 256, 512): icon(R / f"packaging/icons/{n}.png", n, "round")
for n in (192, 512): icon(R / f"web/icon-{n}.png", n)  # phones cut their own corners
