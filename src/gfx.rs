//! Software canvas, bitmap font, and the vector-ish pixel painter used for all art.
//! Layout uses a 320x240 grid of logical units; everything is drawn with RES real pixels
//! per unit, so shapes, sprites and text all share the same fine pixel size.
use std::sync::OnceLock;

/// Logical screen size, used for layout.
pub const W: i32 = 320;
pub const H: i32 = 240;
/// Real pixels per logical unit, and the real screen size.
pub const RES: i32 = 2;
pub const PW: i32 = W * RES;
pub const PH: i32 = H * RES;
pub type Rgb = u32;

pub const INK: Rgb = 0x1a1430;
pub const CREAM: Rgb = 0xfdf3d8;
pub const DIM: Rgb = 0xa99fc0;
pub const AMBER: Rgb = 0xffc14d;
pub const NAVY: Rgb = 0x2a2350;
pub const RED: Rgb = 0xe8584f;

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        ((x + (y - x) * t).round().clamp(0.0, 255.0) as u32) << s
    };
    f(16) | f(8) | f(0)
}

/// Five-step colour ramp: shadows lean violet, highlights lean candle-yellow.
pub fn ramp(base: Rgb, lvl: u8) -> Rgb {
    match lvl {
        0 => mix(base, 0x2a1f4a, 0.52),
        1 => mix(base, 0x2f2258, 0.26),
        2 => base,
        3 => mix(base, 0xfff0b8, 0.28),
        _ => mix(base, 0xfffbe6, 0.62),
    }
}

#[derive(Clone)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    /// 0xFFrrggbb for opaque pixels, 0 for transparent.
    pub px: Vec<u32>,
}

/// Fast integer blend; `k` runs 0..=256.
#[inline]
pub fn lerp(a: Rgb, b: Rgb, k: u32) -> Rgb {
    let rb = ((a & 0xff00ff) * (256 - k) + (b & 0xff00ff) * k) >> 8 & 0xff00ff;
    let g = ((a & 0xff00) * (256 - k) + (b & 0xff00) * k) >> 8 & 0xff00;
    rb | g
}
fn alpha(t: f32) -> u32 { (t.clamp(0.0, 1.0) * 256.0) as u32 }

pub struct Canvas {
    pub px: Vec<u32>,
    /// Real-pixel offset added to every drawing call; lets sprites sit between logical units.
    pub org: (i32, i32),
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Canvas {
    pub fn new() -> Self {
        Canvas { px: vec![0xff000000; (PW * PH) as usize], org: (0, 0) }
    }
    /// One real pixel, in real coordinates.
    #[inline]
    pub fn dot(&mut self, x: i32, y: i32, c: Rgb) {
        let (x, y) = (x + self.org.0, y + self.org.1);
        if x >= 0 && y >= 0 && x < PW && y < PH {
            self.px[(y * PW + x) as usize] = 0xff000000 | c;
        }
    }
    #[inline]
    pub fn blend_dot(&mut self, x: i32, y: i32, c: Rgb, k: u32) {
        let (x, y) = (x + self.org.0, y + self.org.1);
        if x >= 0 && y >= 0 && x < PW && y < PH {
            let i = (y * PW + x) as usize;
            self.px[i] = 0xff000000 | lerp(self.px[i] & 0xffffff, c, k);
        }
    }
    pub fn clear(&mut self, c: Rgb) {
        self.px.fill(0xff000000 | c);
    }
    /// Rectangle in real pixels.
    pub fn fine(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let (x, y) = (x + self.org.0, y + self.org.1);
        let (x0, x1) = (x.clamp(0, PW), (x + w).clamp(0, PW));
        if x0 >= x1 { return; }
        for yy in y.max(0)..(y + h).min(PH) {
            self.px[(yy * PW + x0) as usize..(yy * PW + x1) as usize].fill(0xff000000 | c);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.fine(x * RES, y * RES, w * RES, h * RES, c);
    }
    /// Rounded box in real pixels.
    pub fn rounded(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: Rgb) {
        for yy in 0..h {
            let d = if yy < r { r - yy } else if yy >= h - r { yy - (h - r) + 1 } else { 0 };
            let f = d as f32 - 0.5;
            let inset = if d > 0 { r - ((r * r) as f32 - f * f).max(0.0).sqrt().round() as i32 } else { 0 };
            self.fine(x + inset, y + yy, w - inset * 2, 1, c);
        }
    }
    /// Highlight behind a selected menu row.
    pub fn select(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.rounded(x * RES, y * RES, w * RES, h * RES, 5, 0x7a68c0);
        self.rounded(x * RES + 1, y * RES + 2, w * RES - 2, h * RES - 3, 4, 0x5a4a9a);
    }
    /// Focus pip, centred on (x, y).
    pub fn pip(&mut self, x: i32, y: i32, c: Rgb) {
        for d in -6i32..=6 { let r = 6 - d.abs(); self.fine(x * RES - r, y * RES + d, r * 2 + 1, 1, INK); }
        for d in -4i32..=4 { let r = 4 - d.abs(); self.fine(x * RES - r, y * RES + d, r * 2 + 1, 1, if d < -1 { ramp(c, 3) } else { c }); }
    }
    /// Little coloured tab marking a move's type.
    pub fn chip(&mut self, x: i32, y: i32, c: Rgb) {
        self.rounded(x * RES - 1, y * RES - 1, 14, 20, 4, INK);
        self.rounded(x * RES, y * RES, 12, 18, 3, c);
        self.fine(x * RES + 2, y * RES + 1, 8, 2, ramp(c, 3));
    }
    pub fn fade(&mut self, c: Rgb, t: f32) {
        let k = alpha(t);
        if k > 0 {
            for p in self.px.iter_mut() {
                *p = 0xff000000 | lerp(*p & 0xffffff, c, k);
            }
        }
    }
    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: Rgb, t: f32) {
        let (rx, ry, k) = ((rx * RES) as f32 + 0.5, (ry * RES) as f32 + 0.5, alpha(t));
        for y in -(ry as i32)..=ry as i32 {
            let v = y as f32 / ry;
            let half = (rx * (1.0 - v * v).max(0.0).sqrt()) as i32;
            if k >= 256 {
                self.fine(cx * RES - half, cy * RES + y, half * 2 + 1, 1, c);
            } else {
                for x in -half..=half { self.blend_dot(cx * RES + x, cy * RES + y, c, k); }
            }
        }
    }
    pub fn blit(&mut self, s: &Sprite, x: i32, y: i32, flip: bool) {
        self.blit_fx(s, x, y, flip, 0, 0.0, s.h)
    }
    /// Blit with tint `c` at strength `t`, showing only the first `rows` logical rows.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_fx(&mut self, s: &Sprite, x: i32, y: i32, flip: bool, c: Rgb, t: f32, rows: i32) {
        let (x, y, k) = (x * RES + self.org.0, y * RES + self.org.1, alpha(t));
        let (sx0, sx1) = ((-x).clamp(0, s.w), (PW - x).clamp(0, s.w));
        for sy in (-y).max(0)..(rows * RES).min(s.h).min(PH - y) {
            let row = &s.px[(sy * s.w) as usize..((sy + 1) * s.w) as usize];
            let out = ((y + sy) * PW + x) as isize;
            for sx in sx0..sx1 {
                let p = row[if flip { s.w - 1 - sx } else { sx } as usize];
                if p != 0 {
                    self.px[(out + sx as isize) as usize] = if k > 0 { lerp(p & 0xffffff, c, k) | 0xff000000 } else { p };
                }
            }
        }
    }
    /// Rounded lantern-frame window.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (x, y, w, h) = (x * RES, y * RES, w * RES, h * RES);
        self.rounded(x, y, w, h, 9, INK);
        self.rounded(x + 2, y + 2, w - 4, h - 4, 8, 0xb9793f);
        self.rounded(x + 2, y + 2, w - 4, 3, 1, 0xdfa35c);
        self.rounded(x + 5, y + 5, w - 10, h - 10, 5, INK);
        self.rounded(x + 6, y + 6, w - 12, h - 12, 5, NAVY);
        self.fine(x + 11, y + 6, w - 22, 1, 0x4a3f7c);
        for (cx, cy) in [(x + 6, y + 6), (x + w - 7, y + 6), (x + 6, y + h - 7), (x + w - 7, y + h - 7)] {
            for d in -3i32..=3 { let r = 3 - d.abs(); self.fine(cx - r, cy + d, r * 2 + 1, 1, if d < 0 { 0xffe08a } else { AMBER }); }
        }
    }
    /// Centred text with no shadow, for bright backgrounds.
    pub fn text_flat(&mut self, cx: i32, y: i32, s: &str, c: Rgb) {
        let mut x = (cx - text_w(s) / 2) * RES;
        for ch in s.chars() {
            if ch != ' ' {
                let g = glyph(ch);
                for (r, row) in g.fine.iter().enumerate() {
                    for (b, on) in row.iter().enumerate() { if *on { self.dot(x + b as i32, (y + g.top) * RES + r as i32, c); } }
                }
            }
            x += text_w(ch.encode_utf8(&mut [0; 4])) * RES;
        }
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: Rgb) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            cx += self.glyph(cx, y, ch, c);
        }
        cx
    }
    fn glyph(&mut self, x: i32, y: i32, ch: char, c: Rgb) -> i32 {
        if ch == ' ' {
            return 4;
        }
        let g = glyph(ch);
        let (x, y) = (x * RES, (y + g.top) * RES);
        for (off, col) in [(2, INK), (1, INK), (0, c)] {
            for (r, row) in g.fine.iter().enumerate() {
                for (b, on) in row.iter().enumerate() {
                    if *on { self.dot(x + b as i32 + off, y + r as i32 + off, col); }
                }
            }
        }
        g.w + 1
    }
    pub fn text_center(&mut self, cx: i32, y: i32, s: &str, c: Rgb) {
        self.text(cx - text_w(s) / 2, y, s, c);
    }
    pub fn text_right(&mut self, rx: i32, y: i32, s: &str, c: Rgb) {
        self.text(rx - text_w(s), y, s, c);
    }
    pub fn text_big(&mut self, cx: i32, y: i32, s: &str, k: i32, c: Rgb) {
        let mut x = (cx - text_w(s) * k / 2) * RES;
        for ch in s.chars() {
            if ch == ' ' {
                x += 4 * k * RES;
                continue;
            }
            let g = glyph(ch);
            let (mut grid, mut left) = (g.fine.clone(), k);
            // One extra smoothing pass; more would melt the letterforms.
            if left % 2 == 0 { grid = smooth(&grid); left /= 2; }
            let oy = (y + g.top * k) * RES;
            for pass in 0..2 {
                for (r, row) in grid.iter().enumerate() {
                    for (b, on) in row.iter().enumerate() {
                        if !on { continue; }
                        let (px, py) = (x + b as i32 * left, oy + r as i32 * left);
                        if pass == 0 { self.fine(px - 4, py - 3, left + 8, left + 10, INK); }
                        else { self.fine(px, py, left, left, mix(CREAM, c, (g.top * k * RES + r as i32 * left) as f32 / (18 * k) as f32)); }
                    }
                }
            }
            x += (g.w + 1) * k * RES;
        }
    }
    pub fn bar(&mut self, x: i32, y: i32, w: i32, frac: f32, c: Rgb) {
        let (x, y, w) = (x * RES, y * RES, w * RES);
        self.rounded(x - 2, y - 2, w + 4, 12, 4, INK);
        self.rounded(x, y, w, 8, 3, 0x4a3f70);
        let f = (w as f32 * frac.clamp(0.0, 1.0)).ceil() as i32;
        if f > 0 {
            self.rounded(x, y, f, 8, 3.min(f / 2), c);
            self.fine(x + 2, y + 1, f - 4, 2, ramp(c, 3));
            self.fine(x + 2, y + 6, f - 4, 1, ramp(c, 1));
        }
    }
    pub fn hp_bar(&mut self, x: i32, y: i32, w: i32, frac: f32) {
        let c = if frac > 0.5 { 0x6fcf6a } else if frac > 0.22 { 0xf2b63c } else { RED };
        self.bar(x, y, w, frac, c);
    }
}

pub struct Glyph {
    w: i32,
    top: i32,
    /// Shape at RES times the drawn size, with stair-steps rounded off.
    fine: Vec<Vec<bool>>,
}

/// Scale2x: doubles a bitmap while smoothing diagonals and corners.
fn smooth(g: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let at = |x: i32, y: i32| y >= 0 && x >= 0 && g.get(y as usize).and_then(|r| r.get(x as usize)).copied().unwrap_or(false);
    let (w, h) = (g[0].len() as i32, g.len() as i32);
    let mut out = vec![vec![false; w as usize * 2]; h as usize * 2];
    for y in 0..h {
        for x in 0..w {
            let (e, b, d, f, n) = (at(x, y), at(x, y - 1), at(x - 1, y), at(x + 1, y), at(x, y + 1));
            let (i, j) = (x as usize * 2, y as usize * 2);
            // Rounding a corner off is always fine; filling one in is only for true diagonals,
            // otherwise the joints of letters like "t" clog up.
            let pick = |v: bool, dx: i32, dy: i32| if v && !e && at(x + dx, y + dy) { e } else { v };
            out[j][i] = if d == b && b != f && d != n { pick(d, -1, -1) } else { e };
            out[j][i + 1] = if b == f && b != d && f != n { pick(f, 1, -1) } else { e };
            out[j + 1][i] = if d == n && d != b && n != f { pick(d, -1, 1) } else { e };
            out[j + 1][i + 1] = if n == f && d != n && b != f { pick(f, 1, 1) } else { e };
        }
    }
    out
}

fn glyph(ch: char) -> &'static Glyph {
    static F: OnceLock<Vec<Option<Glyph>>> = OnceLock::new();
    let f = F.get_or_init(|| {
        let mut v: Vec<Option<Glyph>> = (0..128).map(|_| None).collect();
        for l in include_str!("font.txt").lines().filter(|l| l.len() > 4) {
            let ch = l.as_bytes()[0] as usize;
            let top = (l.as_bytes()[2] - b'0') as i32;
            let rows: Vec<&str> = l[4..].trim().split('/').collect();
            let bits: Vec<Vec<bool>> = rows.iter().map(|r| r.bytes().map(|b| b == b'#').collect()).collect();
            v[ch] = Some(Glyph { w: rows[0].len() as i32, top, fine: smooth(&bits) });
        }
        v
    });
    f.get(ch as usize).and_then(|g| g.as_ref()).unwrap_or_else(|| f[b'?' as usize].as_ref().unwrap())
}

pub fn has_glyph(ch: char) -> bool {
    ch == ' ' || ch == '\n' || ch == '?' || (ch.is_ascii() && !std::ptr::eq(glyph(ch), glyph('?')))
}

pub fn text_w(s: &str) -> i32 {
    s.chars().map(|c| if c == ' ' { 4 } else { glyph(c).w + 1 }).sum()
}

pub fn wrap(s: &str, w: i32) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let cand = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if text_w(&cand) > w && !line.is_empty() {
                out.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = cand;
            }
        }
        out.push(line);
    }
    out
}

// ---------------------------------------------------------------- painter

/// Drawing primitives. Coordinates are in an abstract 80x80 space, scaled to the target size.
/// Body shapes that share a palette colour melt into one another, so a head, neck, torso and
/// legs read as a single creature rather than a stack of parts.
#[derive(Clone, Copy)]
pub enum S {
    /// Ellipse: cx, cy, rx, ry, rotation in degrees, palette index
    E(f32, f32, f32, f32, f32, u8),
    /// Tapered limb: x0, y0, r0, x1, y1, r1, palette index
    L(f32, f32, f32, f32, f32, f32, u8),
    /// Sharp-cornered shape with a bevelled surface
    P(&'static [(f32, f32)], u8),
    /// The same with its points inline: points, how many, palette index
    Q([(f32, f32); 6], u8, u8),
    /// Marking (ellipse) painted only on what is already there, keeping its shading
    M(f32, f32, f32, f32, f32, u8),
    /// Flat disc on what is already there: x, y, rx, ry, palette index, light level 0-4
    D(f32, f32, f32, f32, u8, u8),
    /// Eye: x, y, radius
    I(f32, f32, f32),
    /// Eye with a slanted lid: x, y, radius, slant (positive frowns), how far the lid is down 0-1
    J(f32, f32, f32, f32, f32),
    /// Smile: centre x, y, half width
    U(f32, f32, f32),
    /// Flame: base x, base y, height, palette index
    F(f32, f32, f32, u8),
    /// Everything after this point is made of the given stuff
    K(Stuff),
}

/// Surface materials: they texture the shading and roughen the outline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stuff { Smooth, Fur, Feather, Scale, Rock, Leaf, Metal, Wool }

const EMPTY: u8 = 0;
const BODY: u8 = 1;
const EDGE: u8 = 2;
/// Finished colour: eyes, flames, mouths.
const FLAT: u8 = 3;
const FAR: f32 = 1e6;

#[derive(Clone, Copy)]
struct Px { col: Rgb, lit: f32, kind: u8, own: u8, stuff: Stuff }

pub struct Painter {
    pub n: i32,
    k: f32,
    /// Real pixels per eightieth of the sprite: the scale of texture, seams and shadows.
    u: f32,
    px: Vec<Px>,
    /// Signed distance to everything drawn so far in each palette colour.
    near: Vec<Vec<f32>>,
    pal: Vec<Rgb>,
    stuff: Stuff,
}

fn hash(x: i32, y: i32) -> f32 {
    let h = (x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263))) as u32;
    let h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 1023) as f32 / 1023.0
}

impl Stuff {
    /// How the surface catches light at a point in art units.
    fn grain(self, x: f32, y: f32) -> f32 {
        match self {
            Stuff::Smooth | Stuff::Metal => 0.0,
            Stuff::Fur => {
                // Overlapping tufts combed back and down.
                let (u, v) = (x * 0.94 + y * 0.34, y * 0.94 - x * 0.34);
                let c = (u / 2.1).floor();
                let f = (u / 2.1 - c - 0.5).abs();
                let t = (v / 5.2 + hash(c as i32, 3) * 1.0 + f * 0.7).fract();
                (t.abs() - 0.5) * 0.27
            }
            Stuff::Wool => { let (a, b) = ((x * 0.95 + (y * 0.6).sin()).sin(), (y * 0.95 + (x * 0.7).cos()).sin()); a * b * 0.26 }
            Stuff::Feather | Stuff::Scale => {
                // Clusters of overlapping scallops, with bare patches between.
                let (w, h, amp) = if self == Stuff::Feather { (4.6, 4.8, 0.30) } else { (3.8, 3.4, 0.26) };
                if ((x * 0.33 + 1.0).sin() + (y * 0.37 + x * 0.12).cos()) < -0.1 { return 0.0; }
                let row = (y / h).floor();
                let fx = (x / w + (row as i32 & 1) as f32 * 0.5).rem_euclid(1.0) * 2.0 - 1.0;
                let e = y / h - row - (0.25 + 0.65 * (1.0 - fx * fx).max(0.0).sqrt());
                if e.abs() < 0.13 { -amp } else if (-0.35..0.0).contains(&e) { amp * 0.45 } else { 0.0 }
            }
            Stuff::Rock => {
                // Chipped facets.
                let (gx, gy) = ((x / 7.5).floor() as i32, (y / 6.5).floor() as i32);
                let (mut best, mut second, mut id) = (9.0f32, 9.0f32, 0.0);
                for i in -1..=1 { for j in -1..=1 {
                    let (cx, cy) = (gx + i, gy + j);
                    let (qx, qy) = ((cx as f32 + hash(cx, cy)) * 7.5, (cy as f32 + hash(cx + 91, cy)) * 6.5);
                    let d = ((x - qx) / 7.5).hypot((y - qy) / 6.5);
                    if d < best { (second, best, id) = (best, d, hash(cx, cy + 57)); } else if d < second { second = d; }
                } }
                (id - 0.5) * 0.5 - if second - best < 0.07 { 0.28 } else { 0.0 }
            }
            Stuff::Leaf => {
                let v = (x * 0.55 + y * 0.8) / 4.6;
                let f = (v.fract().abs() - 0.5).abs();
                if f < 0.07 { -0.24 } else { (hash(v.floor() as i32, 8) - 0.5) * 0.2 }
            }
        }
    }
    /// How far the outline bristles outwards, in art units.
    fn bristle(self, x: f32, y: f32) -> f32 {
        match self {
            Stuff::Fur => { let c = (x * 0.8 + y * 0.6) / 2.9; let f = c.fract().abs(); (1.0 - f) * f.min(0.25) * 4.0 * 0.95 * (0.5 + hash(c.floor() as i32, 5)) - 0.35 }
            Stuff::Wool => ((x * 0.85).sin() + (y * 0.85).cos()) * 0.55,
            Stuff::Feather => { let c = (y * 0.9 - x * 0.35) / 4.6; let f = c.fract().abs(); (1.0 - f) * f.min(0.2) * 5.0 * 0.6 - 0.2 }
            Stuff::Rock => (hash((x / 5.0).floor() as i32, (y / 5.0).floor() as i32) - 0.5) * 0.9,
            Stuff::Leaf => { let c = (x + y) / 3.4; (0.5 - (c.fract().abs() - 0.5).abs()) * 0.8 - 0.2 }
            _ => 0.0,
        }
    }
}

impl Painter {
    pub fn new(n: i32, space: f32, pal: &[Rgb]) -> Self {
        let a = (n * n) as usize;
        Painter { n, k: n as f32 / space, u: n as f32 / 80.0, px: vec![Px { col: 0, lit: 0.0, kind: EMPTY, own: 255, stuff: Stuff::Smooth }; a], near: vec![vec![]; pal.len()], pal: pal.to_vec(), stuff: Stuff::Smooth }
    }
    /// Outline width in real pixels: finer on small sprites, sturdier on portraits.
    fn line(&self) -> f32 { if self.n < 70 { 1.1 } else if self.n < 130 { 1.45 } else { 1.9 } }
    fn flat(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.n || y >= self.n { return; }
        let p = &mut self.px[(y * self.n + x) as usize];
        (p.col, p.kind) = (c, FLAT);
    }
    fn at(&self, x: i32, y: i32) -> Px { self.px[(y * self.n + x) as usize] }
    fn glow(nx: f32, ny: f32, nz: f32) -> f32 { -nx * 0.40 - ny * 0.66 + nz * 0.60 }
    /// `f` returns (signed distance in real pixels, light). `bb` is the bounds in art units.
    /// `melt` shapes blend into earlier shapes of the same colour.
    fn shape(&mut self, col: u8, bb: [f32; 4], melt: bool, joined: bool, f: impl Fn(f32, f32) -> (f32, f32)) {
        let (n, k, u, ow, stuff) = (self.n, self.k, self.u, self.line(), self.stuff);
        let base = self.pal[col as usize];
        let fine = n >= 70;
        let fillet = if melt { 3.4 * u } else { 0.01 };
        let shade = 3.2 * u;
        let pad = (fillet.max(shade) + 3.0) as i32;
        let lim = |v: f32, up: i32| ((v * k) as i32 + up).clamp(0, n);
        let (x0, y0, x1, y1) = (lim(bb[0], -pad), lim(bb[1], -pad), lim(bb[2], pad + 1), lim(bb[3], pad + 1));
        if self.near[col as usize].is_empty() { self.near[col as usize] = vec![FAR; (n * n) as usize]; }
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y * n + x) as usize;
                let (ax, ay) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
                let (mut d, l) = f(ax, ay);
                if d > shade + 2.0 && d > fillet + 2.0 { continue; }
                if fine && melt && d.abs() < 3.0 * u { d -= stuff.bristle(x as f32 / u, y as f32 / u) * u; }
                let old = self.near[col as usize][i];
                // Polynomial smooth minimum: fills the crook where two parts meet.
                let h = (fillet - (d - old).abs()).max(0.0) / fillet;
                let s = d.min(old) - h * h * fillet * 0.25;
                self.near[col as usize][i] = d.min(old);
                let p = &mut self.px[i];
                let mine = p.kind == BODY && p.own == col;
                if s <= 0.0 && d < fillet * 0.8 {
                    let t = if mine && melt { ((d + fillet * 0.55) / (fillet * 1.1)).clamp(0.0, 1.0) } else { 0.0 };
                    let t = t * t * (3.0 - 2.0 * t);
                    let mut lit = l + (p.lit - l) * t;
                    // A soft fold where this part passes in front of an earlier one.
                    if mine && !joined && old < -fillet * 0.35 && d > -0.2 && d < ow { lit -= 0.34 * (0.9 - l).clamp(0.25, 1.0); }
                    // Keep markings already painted on the part being blended into.
                    *p = Px { col: if mine && d > 0.0 { p.col } else { base }, lit, kind: BODY, own: col, stuff };
                } else if s > 0.0 && s <= ow && d < fillet {
                    *p = Px { col: base, lit: l, kind: EDGE, own: col, stuff };
                } else if d > 0.0 && d < shade && p.kind == BODY {
                    // Contact shadow on whatever lies behind, heaviest underneath.
                    p.lit -= 0.42 * (1.0 - d / shade) * (0.45 - l * 0.55).clamp(0.08, 1.0);
                }
            }
        }
    }
    fn poly(&mut self, pts: &[(f32, f32)], c: u8) {
        let k = self.k;
        let (lo, hi) = pts.iter().fold((999f32, -999f32), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let (xa, xb) = pts.iter().fold((999f32, -999f32), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let bevel = ((hi - lo).min(xb - xa) * 0.30).max(0.8);
        let (mx, my) = ((xa + xb) / 2.0, (lo + hi) / 2.0);
        self.shape(c, [xa, lo, xb, hi], false, false, |x, y| {
            let mut inside = false;
            let (mut d, mut nx, mut ny) = (1e9f32, 0.0, 0.0);
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 { inside = !inside; }
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let t = (((x - a.0) * ex + (y - a.1) * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
                let (qx, qy) = (x - a.0 - ex * t, y - a.1 - ey * t);
                let q = qx.hypot(qy);
                if q < d { d = q; (nx, ny) = (qx / q.max(1e-5), qy / q.max(1e-5)); }
            }
            if inside { (nx, ny) = (-nx, -ny); }
            // Bevelled edges around a gently domed middle.
            let e = if inside { (1.0 - d / bevel).max(0.0) } else { 1.0 } * 0.62;
            let (gx, gy) = ((x - mx) / (xb - xa).max(1.0) * 0.8, (y - my) / (hi - lo).max(1.0) * 0.9);
            let (ux, uy) = (nx * e + gx * (1.0 - e), ny * e + gy * (1.0 - e));
            let l = Self::glow(ux, uy, (1.0 - ux * ux - uy * uy).max(0.0).sqrt());
            (if inside { -d * k } else { d * k }, l)
        });
    }
    /// Shrinks and nudges a design so that nothing hangs off the edge of the sprite.
    pub fn fit(shapes: &mut [S]) {
        let (mut x0, mut y0, mut x1, mut y1) = (99f32, 99f32, -99f32, -99f32);
        let mut add = |x: f32, y: f32, a: f32, b: f32| { x0 = x0.min(x - a); x1 = x1.max(x + a); y0 = y0.min(y - b); y1 = y1.max(y + b); };
        for s in shapes.iter() { match *s {
            S::E(x, y, a, b, t, _) => { let (n, c) = t.to_radians().sin_cos(); add(x, y, (a * c).hypot(b * n), (a * n).hypot(b * c)) }
            S::L(x, y, a, u, v, b, _) => { add(x, y, a, a); add(u, v, b, b) }
            S::P(p, _) => for q in p { add(q.0, q.1, 0., 0.) },
            S::Q(p, n, _) => for q in &p[..n as usize] { add(q.0, q.1, 0., 0.) },
            S::F(x, y, h, _) => { add(x, y, h * 0.36, 0.); add(x, y - h * 1.02, 0., 0.) }
            _ => {}
        } }
        let k = (77.4 / (x1 - x0)).min(77.0 / (y1 - y0)).min(1.0);
        let dx = if k < 1.0 || x0 < 1.3 || x1 > 78.7 { (1.3 - x0 * k).max(0.0).max(((78.7 - x0 * k - x1 * k) / 2.0 + 0.65).min(1.3 - x0 * k)).min(78.7 - x1 * k) } else { 0.0 };
        let dx = if x0 >= 1.3 && x1 <= 78.7 && k == 1.0 { 0.0 } else if (x1 - x0) * k > 74.0 { 40.0 - (x0 + x1) / 2.0 * k } else { dx };
        let dy = if k < 1.0 || y0 < 1.3 { (76.0 - y1 * k).max(1.3 - y0 * k) } else { 0.0 };
        if k == 1.0 && dx == 0.0 && dy == 0.0 { return; }
        let (fx, fy) = (|x: f32| x * k + dx, |y: f32| y * k + dy);
        for s in shapes.iter_mut() { *s = match *s {
            S::E(x, y, a, b, t, c) => S::E(fx(x), fy(y), a * k, b * k, t, c),
            S::M(x, y, a, b, t, c) => S::M(fx(x), fy(y), a * k, b * k, t, c),
            S::D(x, y, a, b, c, l) => S::D(fx(x), fy(y), a * k, b * k, c, l),
            S::L(x, y, a, u, v, b, c) => S::L(fx(x), fy(y), a * k, fx(u), fy(v), b * k, c),
            S::Q(p, n, c) => S::Q(p.map(|q| (fx(q.0), fy(q.1))), n, c),
            S::P(p, c) if p.len() <= 6 => { let mut a = [(0.0, 0.0); 6]; for (o, q) in a.iter_mut().zip(p) { *o = (fx(q.0), fy(q.1)); } S::Q(a, p.len() as u8, c) }
            S::I(x, y, r) => S::I(fx(x), fy(y), r * k),
            S::J(x, y, r, a, b) => S::J(fx(x), fy(y), r * k, a, b),
            S::U(x, y, w) => S::U(fx(x), fy(y), w * k),
            S::F(x, y, h, c) => S::F(fx(x), fy(y), h * k, c),
            s => s,
        } }
    }
    pub fn draw(&mut self, shapes: &[S]) {
        let k = self.k;
        let mut last = (0.0, 0.0, 0.0, 255);
        for s in shapes {
            match *s {
                S::K(m) => self.stuff = m,
                S::E(cx, cy, rx, ry, rot, c) => {
                    let (sn, cs) = rot.to_radians().sin_cos();
                    let m = rx.max(ry);
                    self.shape(c, [cx - m, cy - m, cx + m, cy + m], true, false, |x, y| {
                        let (dx, dy) = (x - cx, y - cy);
                        let (u, v) = ((dx * cs + dy * sn) / rx, (-dx * sn + dy * cs) / ry);
                        let r = (u * u + v * v).sqrt();
                        let grad = ((u / rx).powi(2) + (v / ry).powi(2)).sqrt().max(1e-6) / r.max(1e-6);
                        let q = r.max(1.0);
                        let (nx, ny) = ((u * cs - v * sn) / q, (u * sn + v * cs) / q);
                        ((r - 1.0) / grad * k, Self::glow(nx, ny, (1.0 - nx * nx - ny * ny).max(0.0).sqrt()))
                    });
                }
                S::L(x0, y0, r0, x1, y1, r1, c) => {
                    let (ax, ay) = (x1 - x0, y1 - y0);
                    let len2 = (ax * ax + ay * ay).max(1e-6);
                    let m = r0.max(r1);
                    // A limb carrying on from the last one flows on without a seam.
                    let joined = last == (x0, y0, r0, c);
                    last = (x1, y1, r1, c);
                    self.shape(c, [x0.min(x1) - m, y0.min(y1) - m, x0.max(x1) + m, y0.max(y1) + m], m > 1.7, joined, |x, y| {
                        let t = ((x - x0) * ax + (y - y0) * ay) / len2;
                        if joined && t < 0.0 { return (FAR, 0.0); }
                        let t = t.min(1.0).max(0.0);
                        let (px, py) = (x - x0 - ax * t, y - y0 - ay * t);
                        let r = r0 + (r1 - r0) * t;
                        let q = (px.hypot(py) / r).max(1.0);
                        let (nx, ny) = (px / r / q, py / r / q);
                        ((px.hypot(py) - r) * k, Self::glow(nx, ny, (1.0 - nx * nx - ny * ny).max(0.0).sqrt()))
                    });
                }
                S::P(pts, c) => self.poly(pts, c),
                S::Q(pts, n, c) => self.poly(&pts[..n as usize], c),
                S::M(cx, cy, rx, ry, rot, c) => {
                    let (sn, cs) = rot.to_radians().sin_cos();
                    let base = self.pal[c as usize];
                    // Markings on fur and feathers have ragged borders.
                    let rough = self.n >= 70 && matches!(self.stuff, Stuff::Fur | Stuff::Feather | Stuff::Wool) && rx.min(ry) > 2.0;
                    let m = rx.max(ry) + 1.0;
                    let lim = |v: f32| ((v * k) as i32).clamp(0, self.n);
                    for y in lim(cy - m)..lim(cy + m + 1.0) {
                        for x in lim(cx - m)..lim(cx + m + 1.0) {
                            let (ax, ay) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
                            let (dx, dy) = (ax - cx, ay - cy);
                            let (u, v) = ((dx * cs + dy * sn) / rx, (-dx * sn + dy * cs) / ry);
                            let lim = if rough { 1.0 + self.stuff.bristle(x as f32 / self.u, y as f32 / self.u) * 1.1 / rx.min(ry) } else { 1.0 };
                            let p = &mut self.px[(y * self.n + x) as usize];
                            if (u * u + v * v).sqrt() <= lim && p.kind != EMPTY && p.kind != FLAT { p.col = base; }
                        }
                    }
                }
                S::D(cx, cy, rx, ry, c, l) => {
                    let col = ramp(self.pal[c as usize], l);
                    for y in 0..self.n {
                        for x in 0..self.n {
                            let (u, v) = (((x as f32 + 0.5) / k - cx) / rx, ((y as f32 + 0.5) / k - cy) / ry);
                            if u * u + v * v <= 1.0 && matches!(self.at(x, y).kind, BODY | FLAT) { self.flat(x, y, col); }
                        }
                    }
                }
                S::I(cx, cy, r) => self.eye(cx, cy, r, 0.0, 0.0),
                S::J(cx, cy, r, slant, shut) => self.eye(cx, cy, r, slant, shut),
                S::U(cx, cy, hw) => {
                    let n = (hw * k).ceil() as i32;
                    for i in -n..=n {
                        let t = i as f32 / n.max(1) as f32;
                        let x = (cx * k) as i32 + i;
                        let y = ((cy + (1.0 - t * t) * hw * 0.45) * k) as i32;
                        for y in y..y + if self.n >= 130 { 2 } else { 1 } { self.flat(x, y, INK); }
                    }
                }
                S::F(cx, by, h, c) => self.flame(cx, by, h, c),
            }
        }
    }
    /// A proper eye: lid line, white, coloured iris, pupil and two catchlights.
    fn eye(&mut self, cx: f32, cy: f32, r: f32, slant: f32, shut: f32) {
        let k = self.k;
        let rr = r * k;
        let (ox, oy) = (cx * k, cy * k);
        if self.n < 60 || rr < 2.6 {
            let (rx, ry) = ((rr * 0.85).max(0.8), (rr * 1.15).max(1.0));
            for y in (oy - ry - 1.0) as i32..=(oy + ry + 1.0) as i32 { for x in (ox - rx - 1.0) as i32..=(ox + rx + 1.0) as i32 {
                let (u, v) = ((x as f32 + 0.5 - ox) / rx, (y as f32 + 0.5 - oy) / ry);
                if u * u + v * v <= 1.0 { self.flat(x, y, if rr > 1.6 && u + v < -0.75 { 0xffffff } else { INK }); }
            } }
            return;
        }
        let iris = { let c = self.pal.get(3).copied().unwrap_or(0x6a5ac0); let l = (c >> 16 & 255) + (c >> 8 & 255) + (c & 255); if l > 520 { mix(c, 0x6a2f4a, 0.42) } else { c } };
        let (rx, ry) = (rr * 1.0, rr * 1.28);
        let b = 1.0 + 1.3 / rr; // lid line
        for y in (oy - ry * b - 1.0) as i32..=(oy + ry * b + 1.0) as i32 {
            for x in (ox - rx * b - 1.0) as i32..=(ox + rx * b + 1.0) as i32 {
                let (u, v) = ((x as f32 + 0.5 - ox) / rx, (y as f32 + 0.5 - oy) / ry);
                let q = (u * u + v * v).sqrt();
                if q > b { continue; }
                // The upper lid can droop or scowl.
                let lid = -1.0 + shut * 1.1 + slant * u * 0.5;
                if v < lid - 0.16 { continue; }
                let (iu, iv) = ((u - 0.10) / 0.80, (v - 0.10) / 0.82);
                let iq = (iu * iu + iv * iv).sqrt();
                let c = if v < lid + 0.2 || (q > 1.0 && v < 0.35) || (q > 0.9 && v < -0.35) { INK }
                    else if q > 1.0 { continue }
                    else if (iu + 0.34).powi(2) + (iv + 0.42).powi(2) < 0.10 { 0xffffff }
                    else if (iu - 0.36).powi(2) + (iv - 0.46).powi(2) < 0.025 { mix(iris, 0xffffff, 0.75) }
                    else if (iu * iu * 1.7 + iv * iv).sqrt() < 0.55 { 0x1f1634 }
                    else if iq < 1.0 { if iq > 0.84 { mix(iris, INK, 0.6) } else if iv < -0.15 { mix(iris, INK, 0.38) } else if iv > 0.4 { mix(iris, 0xfff4c0, 0.32) } else { iris } }
                    else if v < -0.4 { 0xcfc8e0 } else { 0xffffff };
                self.flat(x, y, c);
            }
        }
    }
    fn flame(&mut self, cx: f32, by: f32, h: f32, c: u8) {
        let k = self.k;
        let base = self.pal[c as usize];
        let line = mix(base, 0x5a1f3a, 0.55);
        let seed = cx * 0.7 + by * 0.31;
        let (x0, x1) = (((cx - h * 0.7) * k) as i32, ((cx + h * 0.7) * k) as i32);
        for y in ((by - h * 1.12) * k) as i32..=(by * k) as i32 {
            for x in x0..=x1 {
                let (ax, ay) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
                let v = (by - ay) / h; // 0 at the base, 1 at the tip
                if v < 0.0 { continue; }
                // Three licking tongues share a root.
                let mut d = 9.0f32;
                for (o, t, w) in [(0.0f32, 1.05f32, 0.30f32), (-0.19, 0.66, 0.19), (0.20, 0.56, 0.17)] {
                    let q = v / t;
                    if q > 1.0 { continue; }
                    let sway = (q * 3.4 + seed + o * 9.0).sin() * 0.09 * q + o * (0.5 + q * 0.75);
                    let half = w * (1.0 - q).powf(0.72) * (q * 4.5 + 0.45).min(1.0);
                    d = d.min(((ax - cx) / h - sway).abs() - half);
                }
                let e = d * h * k;
                if e <= 0.0 {
                    let deep = -d / 0.30;
                    let c = if deep > 0.52 && v < 0.52 { 0xfffbe0 } else if deep > 0.26 && v < 0.76 { mix(base, 0xfff3a0, 0.62) } else if deep > 0.10 { base } else { mix(base, 0xd84a28, 0.35) };
                    self.flat(x, y, c);
                } else if e < self.line() { self.flat(x, y, line); }
            }
        }
    }
    pub fn finish(self) -> Sprite {
        let (n, k) = (self.n, self.u);
        let mut px = vec![0u32; (n * n) as usize];
        for y in 0..n { for x in 0..n {
            let i = (y * n + x) as usize;
            let p = self.px[i];
            px[i] = 0xff000000 | match p.kind {
                EMPTY => { px[i] = 0; continue }
                FLAT => p.col,
                EDGE => {
                    // Outlines take the colour of what they enclose and thin out towards the light.
                    let mut inner = p.col;
                    if x > 0 && self.px[i - 1].kind == BODY { inner = self.px[i - 1].col }
                    mix(inner, INK, if p.lit > 0.55 { 0.62 } else if p.lit > 0.0 { 0.74 } else { 0.84 })
                }
                _ => {
                    let (ax, ay) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
                    let g = if n >= 100 { p.stuff.grain(ax, ay) } else if n >= 64 { p.stuff.grain(ax, ay) * 0.5 } else { 0.0 };
                    // Texture shows most where light turns to shade.
                    let l = p.lit + g * (1.0 - (p.lit - 0.45).abs() * 0.5);
                    let glint = matches!(p.stuff, Stuff::Smooth | Stuff::Metal);
                    if p.stuff == Stuff::Metal && (0.30..0.40).contains(&l) { ramp(p.col, 3) }
                    else { ramp(p.col, if l > if glint { 0.905 } else { 0.985 } { 4 } else if l > 0.68 { 3 } else if l > 0.24 { 2 } else if l > -0.16 { 1 } else { 0 }) }
                }
            };
        } }
        Sprite { w: n, h: n, px }
    }
}

/// Debug helper used by the examples and tests.
pub fn save_ppm(c: &Canvas, path: &str) {
    let mut v = format!("P6 {PW} {PH} 255\n").into_bytes();
    for p in &c.px {
        v.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
    }
    std::fs::write(path, v).expect("write screenshot");
}
