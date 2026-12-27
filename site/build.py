#!/usr/bin/env python3
"""Builds the website into dist/web/about. Run build-web.sh and build-release.sh first."""
import pathlib, shutil, struct, subprocess, zipfile, zlib
R = pathlib.Path(__file__).resolve().parent.parent
O = R / "dist/web/about"; (O / "get").mkdir(parents=True, exist_ok=True); (R / "shots").mkdir(exist_ok=True)
def png(path, w, h, raw, ch):
    rows = b"".join(b"\0" + raw[y*w*ch:(y+1)*w*ch] for y in range(h))
    c = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + c(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6 if ch == 4 else 2, 0, 0, 0)) + c(b"IDAT", zlib.compress(rows, 9)) + c(b"IEND", b""))
run = lambda *a: subprocess.run(["cargo", "run", "-q", "--example", *a], cwd=R, check=True)
run("shots"); run("village"); run("gallery", "shots/site", "4")
isle = "24"; run("look", "shots/site_isle.ppm", isle, "20", "12", "84")
counts = subprocess.run(["cargo", "run", "-q", "--example", "site_assets", str(O)], cwd=R, check=True, capture_output=True, text=True).stdout.split()
png(O / "kin.png", 1024, 768, (O / "kin.rgba").read_bytes(), 4); (O / "kin.rgba").unlink()
for name, n in dict(title=0, dark=5, lit=6, cave=7, battle="site/bt06b", storm="site/bt07b", isle="site_isle", fish="v_fish_reel", race="v_race_1").items():
    head, raw = (R / (f"shots/{n}.ppm" if isinstance(n, str) else f"shots/s{n:02}.ppm")).read_bytes().split(b"\n", 1)
    png(O / f"{name}.png", 640, 480, raw, 3)
def pack(name, files):
    with zipfile.ZipFile(O / f"get/lanternkin-{name}.zip", "w", zipfile.ZIP_DEFLATED) as z:
        for src, dst in files: z.write(R / "dist" / src, dst)
pack("linux", [("linux/lanternkin", "lanternkin")]); pack("windows", [("windows/lanternkin.exe", "lanternkin.exe")])
for a in ("arm", "intel"): pack(f"macos-{a}", [(f"macos-{a}/lanternkin", "lanternkin")])
shutil.copy(R / "dist/linux/lanternkin.deb", O / "get/lanternkin.deb")
pack("r36s", [("r36s/Lanternkin.sh", "Lanternkin.sh"), ("r36s/lanternkin/lanternkin", "lanternkin/lanternkin")])
# Count non-blank lines; the page's own markup is left out of the game's numbers.
G = {"Rust": ["src/**/*.rs", "core/src/**/*.rs", "tests/*.rs", "examples/*.rs"], "JavaScript": ["web/*.js"], "HTML and CSS": ["web/*.html"], "Shell and Python": ["*.sh", "ports/*.sh", "web/*.py"]}
n = {k: sum(sum(1 for l in f.read_text().splitlines() if l.strip()) for g in v for f in R.glob(g)) for k, v in G.items()}
tot = sum(n.values()); col = dict(zip(n, ["#f07a3c", "#ffd86a", "#7fc8f0", "#9fd08a"]))
web = sum(f.stat().st_size for f in (R / "dist/web").iterdir() if f.is_file())
dl = max((f.stat().st_size for f in (O / "get").iterdir()), default=0) // 100000 + 1  # tenths of a megabyte, rounded up
sub = {**dict(zip(["@KIN@", "@MOVES@", "@KEEPERS@", "@MAPS@", "@QUESTS@"], counts)), "@WEB@": str(round(web / 1000)), "@DL@": f"{dl / 10:g}", "@TOTAL@": f"{round(tot, -2):,}",
    "@BARLABEL@": ", ".join(f"{k} {v} lines" for k, v in n.items()),
    "@BAR@": "".join(f'<s style="flex:{v};background:{col[k]}"></s>' for k, v in n.items()),
    "@KEY@": " &nbsp; ".join(f'<b><u style="background:{col[k]}"></u>{k} {v:,}</b>' for k, v in n.items())}
t = (R / "site/index.html").read_text()
for a, b in sub.items(): t = t.replace(a, b)
(O / "index.html").write_text(t); print(n, tot, web)
