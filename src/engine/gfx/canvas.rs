//! The screen, and pictures to put on it.
use super::*;

#[derive(Clone)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    /// 0xFFrrggbb for opaque pixels, 0 for transparent.
    pub px: Vec<u32>,
}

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
        if x0 >= x1 {
            return;
        }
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
            let d = if yy < r {
                r - yy
            } else if yy >= h - r {
                yy - (h - r) + 1
            } else {
                0
            };
            let f = d as f32 - 0.5;
            let inset = if d > 0 {
                r - ((r * r) as f32 - f * f).max(0.0).sqrt().round() as i32
            } else {
                0
            };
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
        for d in -6i32..=6 {
            let r = 6 - d.abs();
            self.fine(x * RES - r, y * RES + d, r * 2 + 1, 1, INK);
        }
        for d in -4i32..=4 {
            let r = 4 - d.abs();
            self.fine(x * RES - r, y * RES + d, r * 2 + 1, 1, if d < -1 { ramp(c, 3) } else { c });
        }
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

    /// Lays coloured air over the whole picture: white changes nothing, and black hides everything.
    pub fn tint(&mut self, c: Rgb) {
        let (r, g, b) = ((c >> 16 & 255) + 1, (c >> 8 & 255) + 1, (c & 255) + 1);
        for p in self.px.iter_mut() {
            let red = ((*p >> 16 & 255) * r) >> 8;
            let green = ((*p >> 8 & 255) * g) >> 8;
            let blue = ((*p & 255) * b) >> 8;
            *p = 0xff000000 | red << 16 | green << 8 | blue;
        }
    }

    /// Light of this colour falls on whatever is drawn there, and fades out towards the edge. At a strength of 1, the
    /// middle comes out up to three times as bright.
    pub fn glow(&mut self, cx: i32, cy: i32, reach: i32, c: Rgb, strength: f32) {
        if strength <= 0.0 {
            return;
        }
        let (cx, cy, reach) = (cx * RES + self.org.0, cy * RES + self.org.1, reach * RES);
        let gain = [16, 8, 0].map(|s| ((c >> s & 255) as f32 * 1.9 * strength) as i32);
        // This runs for many lights a frame on handhelds: one division for each light, and no branches within a row.
        let full = reach * reach;
        let scale = (1 << 24) / full.max(1);
        for y in (cy - reach).max(0)..(cy + reach).min(PH) {
            let row = full - (y - cy) * (y - cy);
            let half = (row as f32).sqrt() as i32;
            let (from, to) = ((cx - half).clamp(0, PW), (cx + half + 1).clamp(0, PW));
            let pixels = &mut self.px[(y * PW + from) as usize..(y * PW + to) as usize];
            for (x, p) in (from - cx..).zip(pixels) {
                let near = ((row - x * x).max(0) * scale) >> 16;
                let near = (near * near) >> 8;
                let lit = |s: u32, gain: i32| {
                    let v = (*p >> s & 255) as i32;
                    ((v + ((v * gain * near) >> 16)).min(255) as u32) << s
                };
                *p = 0xff000000 | lit(16, gain[0]) | lit(8, gain[1]) | lit(0, gain[2]);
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
                for x in -half..=half {
                    self.blend_dot(cx * RES + x, cy * RES + y, c, k);
                }
            }
        }
    }

    pub fn blit(&mut self, sprite: &Sprite, x: i32, y: i32, flip: bool) {
        self.blit_fx(sprite, x, y, flip, 0, 0.0, sprite.h)
    }

    /// Blit a sprite whose every pixel is opaque, whole rows at a time. The ground is blitted
    /// this way every frame, and on a handheld the row copies are several times quicker than
    /// asking each pixel separately whether it has anything to say.
    pub fn blit_solid(&mut self, sprite: &Sprite, x: i32, y: i32) {
        let (x, y) = (x * RES + self.org.0, y * RES + self.org.1);
        let (sx0, sx1) = ((-x).clamp(0, sprite.w), (PW - x).clamp(0, sprite.w));
        for sy in (-y).max(0)..sprite.h.min(PH - y) {
            let (from, to) = ((sy * sprite.w + sx0) as usize, (sy * sprite.w + sx1) as usize);
            let out = ((y + sy) * PW + x + sx0) as usize;
            self.px[out..out + to - from].copy_from_slice(&sprite.px[from..to]);
        }
    }

    /// Blit something tall that stands in front of whoever is at `who` (in real pixels on the screen), thinning it out
    /// around them so they can still be made out. The more of them it hides, the more it thins.
    pub fn blit_thin(&mut self, sprite: &Sprite, lx: i32, ly: i32, who: (i32, i32)) {
        let (x, y) = (lx * RES + self.org.0, ly * RES + self.org.1);
        let solid = |px: i32, py: i32| {
            (0..sprite.w).contains(&(px - x))
                && (0..sprite.h).contains(&(py - y))
                && sprite.px[((py - y) * sprite.w + px - x) as usize] != 0
        };
        let hidden =
            (0..12).filter(|i| solid(who.0 + (i % 3 - 1) * 9, who.1 + (i / 3) * 10 - 16)).count() as f32 / 12.0;
        if hidden == 0.0 {
            return self.blit(sprite, lx, ly, false);
        }
        // Outside 26 pixels of whoever is hidden behind, the thinning comes to nothing, so
        // those pixels go down whole and only the few near them pay for a square root.
        let (r, r2) = (26.0f32, 26 * 26);
        for sy in (-y).max(0)..sprite.h.min(PH - y) {
            let dy = y + sy - who.1;
            let dy2 = dy * dy;
            let row = &sprite.px[(sy * sprite.w) as usize..((sy + 1) * sprite.w) as usize];
            let base = ((y + sy) * PW) as usize;
            for sx in (-x).max(0)..sprite.w.min(PW - x) {
                let p = row[sx as usize];
                if p == 0 {
                    continue;
                }
                let dx = x + sx - who.0;
                let out = base + (x + sx) as usize;
                self.px[out] = if dx * dx + dy2 >= r2 {
                    p
                } else {
                    let d = ((dx * dx + dy2) as f32).sqrt() / r;
                    let k = alpha(((1.0 - d) * 2.5).clamp(0.0, 1.0) * hidden * 0.88);
                    if k > 0 {
                        lerp(p & 0xffffff, self.px[out] & 0xffffff, k) | 0xff000000
                    } else {
                        p
                    }
                };
            }
        }
    }

    /// Blit with tint `c` at strength `t`, showing only the first `rows` logical rows.
    pub fn blit_fx(&mut self, sprite: &Sprite, x: i32, y: i32, flip: bool, c: Rgb, t: f32, rows: i32) {
        let (x, y, k) = (x * RES + self.org.0, y * RES + self.org.1, alpha(t));
        let (sx0, sx1) = ((-x).clamp(0, sprite.w), (PW - x).clamp(0, sprite.w));
        for sy in (-y).max(0)..(rows * RES).min(sprite.h).min(PH - y) {
            let row = &sprite.px[(sy * sprite.w) as usize..((sy + 1) * sprite.w) as usize];
            let out = ((y + sy) * PW + x) as isize;
            for sx in sx0..sx1 {
                let p = row[if flip { sprite.w - 1 - sx } else { sx } as usize];
                if p != 0 {
                    self.px[(out + sx as isize) as usize] =
                        if k > 0 { lerp(p & 0xffffff, c, k) | 0xff000000 } else { p };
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
            for d in -3i32..=3 {
                let r = 3 - d.abs();
                self.fine(cx - r, cy + d, r * 2 + 1, 1, if d < 0 { 0xffe08a } else { AMBER });
            }
        }
    }

    /// Centred text with no shadow, for bright backgrounds.
    pub fn text_flat(&mut self, cx: i32, y: i32, s: &str, c: Rgb) {
        let mut x = (cx - text_w(s) / 2) * RES;
        for ch in s.chars() {
            if ch != ' ' {
                let g = glyph(ch);
                for (r, row) in g.fine.iter().enumerate() {
                    for (b, on) in row.iter().enumerate() {
                        if *on {
                            self.dot(x + b as i32, (y + g.top) * RES + r as i32, c);
                        }
                    }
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
                    if *on {
                        self.dot(x + b as i32 + off, y + r as i32 + off, col);
                    }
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
            if left % 2 == 0 {
                grid = smooth(&grid);
                left /= 2;
            }
            let oy = (y + g.top * k) * RES;
            for pass in 0..2 {
                for (r, row) in grid.iter().enumerate() {
                    for (b, on) in row.iter().enumerate() {
                        if !on {
                            continue;
                        }
                        let (px, py) = (x + b as i32 * left, oy + r as i32 * left);
                        if pass == 0 {
                            self.fine(px - 4, py - 3, left + 8, left + 10, INK);
                        } else {
                            self.fine(
                                px,
                                py,
                                left,
                                left,
                                mix(CREAM, c, (g.top * k * RES + r as i32 * left) as f32 / (18 * k) as f32),
                            );
                        }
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
        let c = if frac > 0.5 {
            0x6fcf6a
        } else if frac > 0.22 {
            0xf2b63c
        } else {
            RED
        };
        self.bar(x, y, w, frac, c);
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
