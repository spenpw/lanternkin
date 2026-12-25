//! Procedural tile, prop and character art, drawn at 32 real pixels per tile.
use crate::data::{look, Look};
use crate::engine::gfx::{mix, ramp, Painter, Sprite, INK, RES, S};
use crate::world::houses::{self, region};
use crate::world::maps::{Biome, Map};

/// Tile size in logical units and in real pixels.
pub const T: i32 = 16;
pub const P: i32 = T * RES;

pub fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^ (h >> 13)
}

/// Smooth noise in 0..1 with features about `s` pixels wide.
pub fn cloud(x: i32, y: i32, s: i32) -> f32 {
    let (gx, gy) = (x.div_euclid(s), y.div_euclid(s));
    let e = |v: i32| {
        let t = v.rem_euclid(s) as f32 / s as f32;
        t * t * (3.0 - 2.0 * t)
    };
    let (u, v) = (e(x), e(y));
    let h = |a: i32, b: i32| (hash(a, b) & 255) as f32 / 255.0;
    let top = h(gx, gy) + (h(gx + 1, gy) - h(gx, gy)) * u;
    let low = h(gx, gy + 1) + (h(gx + 1, gy + 1) - h(gx, gy + 1)) * u;
    top + (low - top) * v
}

#[derive(Clone, Copy, PartialEq)]
enum K {
    Grass,
    Path,
    Sand,
    Water,
    Dock,
    Rock,
    Cave,
    Slab,
    CaveWall,
    Floor,
    Wall,
    House,
    Void,
}

fn kind(c: char) -> K {
    match c {
        ':' => K::Path,
        's' | 'n' => K::Sand,
        '~' => K::Water,
        '=' => K::Dock,
        '#' | 'V' => K::Rock,
        'o' | 'u' | '^' => K::Cave,
        'q' => K::Slab,
        '%' => K::CaveWall,
        '_' | 'r' | 'x' | 'k' | 'h' | 'p' | 'b' | 't' | 'c' => K::Floor,
        '|' => K::Wall,
        'R' | 'W' | 'w' | 'D' => K::House,
        ' ' => K::Void,
        _ => K::Grass,
    }
}

/// Prerender the whole map's ground in two frames, for moving water and fire.
pub fn ground(map: &Map, flags: &[bool]) -> [Sprite; 2] {
    let (w, h) = (map.w() * P, map.h() * P);
    let rg = region(map.biome);
    let kt = |tx: i32, ty: i32| {
        let (tx, ty) = (tx.clamp(0, map.w() - 1), ty.clamp(0, map.h() - 1));
        // Lamps, reeds and the like stand on whatever surrounds them.
        match map.tile_in(tx, ty, flags) {
            'L' if map.biome == crate::world::maps::Biome::Tower => K::Floor,
            c => kind(c),
        }
    };
    // Pass 1: which terrain each pixel belongs to, with outer corners rounded off.
    let mut km = vec![K::Void; (w * h) as usize];
    for ty in 0..map.h() {
        for tx in 0..map.w() {
            let k = kt(tx, ty);
            let soft = |q: K| matches!(q, K::Grass | K::Sand) && q != k;
            let near = [kt(tx, ty - 1), kt(tx, ty + 1), kt(tx - 1, ty), kt(tx + 1, ty)];
            let rounds = matches!(k, K::Path | K::Sand | K::Water);
            for iy in 0..P {
                for ix in 0..P {
                    let mut q = k;
                    if rounds {
                        let (a, b) = (near[if ix < 16 { 2 } else { 3 }], near[if iy < 16 { 0 } else { 1 }]);
                        if soft(a) && soft(b) {
                            let (dx, dy) =
                                (if ix < 16 { 13 - ix } else { ix - 18 }, if iy < 16 { 13 - iy } else { iy - 18 });
                            if dx > 0 && dy > 0 && dx * dx + dy * dy > 172 {
                                q = a;
                            }
                        }
                    }
                    km[((ty * P + iy) * w + tx * P + ix) as usize] = q;
                }
            }
        }
    }
    let k_at = |x: i32, y: i32| km[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
    let near = |x: i32, y: i32, r: i32, k: K| {
        k_at(x, y - r) != k || k_at(x, y + r) != k || k_at(x - r, y) != k || k_at(x + r, y) != k
    };
    let water = |x: i32, y: i32, phase: i32| -> u32 {
        if near(x, y, 2, K::Water) {
            return if k_at(x, y - 2) != K::Water { 0x2f5f95 } else { 0xd6f2f2 };
        }
        if k_at(x, y - 7) != K::Water {
            return 0x3a72ac;
        }
        if near(x, y, 5, K::Water) {
            return 0x8accE4;
        }
        let row = y.div_euclid(12);
        let along = (x + phase * 7 + row * 23).rem_euclid(64);
        let crest = y.rem_euclid(12) - 5 - (along - 8).abs() / 4;
        if along < 17 && crest == 0 {
            return 0x9ad6ec;
        }
        if along < 17 && crest == 1 {
            return 0x3f80ba;
        }
        if cloud(x, y, 40) > 0.62 {
            0x4588c2
        } else {
            0x4a90c8
        }
    };
    // Pass 2: colour.
    let mut px = vec![0u32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let n = hash(x, y);
            let k = k_at(x, y);
            let (tx, ty, iy) = (x / P, y / P, y % P);
            let c = match k {
                K::Grass => {
                    let g = cloud(x, y, 46) + (n % 100) as f32 * 0.0012;
                    // Land casts a soft lip where it meets something lower.
                    if g > 0.66 {
                        rg.grass[2]
                    } else if g < 0.30 {
                        rg.grass[0]
                    } else {
                        rg.grass[1]
                    }
                }
                K::Path => {
                    if near(x, y, 2, k) {
                        mix(rg.path[0], INK, 0.22)
                    } else if k_at(x, y - 5) != k {
                        mix(rg.path[0], INK, 0.05)
                    } else if n % 211 == 0 {
                        ramp(rg.path[2], 3)
                    } else {
                        let g = cloud(x, y, 22);
                        if g > 0.7 {
                            rg.path[2]
                        } else if g < 0.25 {
                            rg.path[0]
                        } else {
                            rg.path[1]
                        }
                    }
                }
                K::Sand => {
                    if near(x, y, 2, k) {
                        0xd9b97c
                    } else {
                        let r = (y + (cloud(x, 7, 30) * 10.0) as i32).rem_euclid(15);
                        if r == 0 && cloud(x, y, 26) > 0.5 {
                            0xe4c98e
                        } else if n % 173 == 0 {
                            0xfff4d0
                        } else if n % 197 == 0 {
                            0xdcc08a
                        } else {
                            0xf0d8a0
                        }
                    }
                }
                K::Water => water(x, y, 0),
                K::Dock => {
                    let b = y / 11;
                    if y % 11 == 0 {
                        0x5f4030
                    } else if y % 11 == 1 {
                        0xcfa074
                    } else if (n % 9 == 0) && y % 3 == 0 {
                        0x9c6f4c
                    } else if (x + b * 37) % 64 == 0 {
                        0x6d4a35
                    } else {
                        [0xb0825a, 0xb88a62, 0xa97b54][(hash(b, 3) % 3) as usize]
                    }
                }
                K::Cave => {
                    let g = cloud(x, y, 34);
                    if n % 149 == 0 {
                        0x9a8fa8
                    } else if g > 0.68 {
                        0x877a9a
                    } else if g < 0.28 {
                        0x766a8a
                    } else {
                        0x7f7492
                    }
                }
                K::Slab => {
                    // Fitted flagstones, one or two to a tile, chipped at the corners and swept clean.
                    let split = hash(tx * 7, ty * 5) % 4;
                    let (ix, sx, sy, sw, sh) = (
                        x % P,
                        x % P % if split == 1 { 16 } else { P },
                        iy % if split == 2 { 16 } else { P },
                        if split == 1 { 16 } else { P },
                        if split == 2 { 16 } else { P },
                    );
                    let id = hash(tx * 2 + ix / sw, ty * 2 + iy / sh);
                    let base = [0x8a82a0, 0x928aa8, 0x857d9a, 0x8e86a2][(id % 4) as usize];
                    let edge = sx.min(sy).min(sw - 1 - sx).min(sh - 1 - sy);
                    let corner = sx.min(sw - 1 - sx) + sy.min(sh - 1 - sy);
                    if near(x, y, 2, k) {
                        0x4f4668
                    } else if edge == 0 || corner < 3 {
                        0x5d5476
                    } else if sy == 1 || sx == 1 {
                        0xa8a0ba
                    } else if sy == sh - 2 || sx == sw - 2 {
                        0x766d8c
                    } else if cloud(x, y, 9) > 0.86 {
                        ramp(base, 1)
                    } else if n % 97 == 0 {
                        0xa49cb6
                    } else {
                        base
                    }
                }
                K::Rock | K::CaveWall => {
                    let (top, side) = match (k, map.biome) {
                        (K::CaveWall, _) => (0x4a4260, 0x635878),
                        (_, Biome::Ash) => (0x4f4048, 0x7a4a44),
                        (_, Biome::Foundry) => (0x7a6458, 0x8f5a42),
                        (_, Biome::Fell) => (0x8f94a0, 0x6f7288),
                        (_, Biome::Snow) => (0xb4c6dc, 0x7f98ba),
                        _ => (0xa58f86, 0x7f6a6a),
                    };
                    if kt(tx, ty + 1) != k && ty + 1 < map.h() {
                        // Cliff face: courses of rounded stones under a bright lip.
                        if iy < 5 {
                            if iy < 2 {
                                ramp(top, 3)
                            } else {
                                ramp(top, 2)
                            }
                        } else if iy == 5 {
                            ramp(side, 0)
                        } else if iy > 29 {
                            ramp(side, 0)
                        } else {
                            let row = (iy - 6) / 8;
                            let bx = (x + row * 9 + (hash(row, ty) % 7) as i32).rem_euclid(18);
                            let by = (iy - 6) % 8;
                            if bx == 0 || by == 7 {
                                ramp(side, 0)
                            } else if by == 0 || bx == 1 {
                                ramp(side, 3)
                            } else if by > 4 || bx > 14 {
                                ramp(side, 1)
                            } else {
                                side
                            }
                        }
                    } else {
                        let g = cloud(x, y, 20);
                        if near(x, y, 2, k) {
                            ramp(top, 3)
                        } else if g > 0.72 {
                            mix(top, 0xffffff, 0.06)
                        } else if g < 0.26 {
                            mix(top, INK, 0.12)
                        } else {
                            top
                        }
                    }
                }
                K::Floor => {
                    let b = y / 11;
                    if y % 11 == 0 || (x + b * 29) % 58 == 0 {
                        0xa07048
                    } else if y % 11 == 1 {
                        0xdcae80
                    } else if n % 7 == 0 && (y + b) % 4 == 0 {
                        0xc28f62
                    } else {
                        [0xcb996a, 0xd0a072, 0xc69464][(hash(b, (x + b * 29) / 58) % 3) as usize]
                    }
                }
                K::Wall => {
                    if kt(tx, ty + 1) != K::Wall && ty + 1 < map.h() {
                        if iy < 3 {
                            0x5a3f4a
                        } else if iy == 3 {
                            0xd4bd92
                        } else if iy == 21 {
                            0xc49068
                        } else if iy == 22 {
                            0x7a4e3a
                        } else if iy > 22 {
                            if x % 11 == 0 {
                                0x8a5f48
                            } else if x % 11 == 1 {
                                0xbd8a62
                            } else if iy > 29 {
                                0x7a4e3a
                            } else {
                                0xa87450
                            }
                        } else if x % 16 < 2 {
                            0xe8d4aa
                        } else if (x % 16 - 8).abs() + (iy % 12 - 6).abs() < 2 {
                            0xe0c490
                        } else {
                            0xf2e2bc
                        }
                    } else {
                        0x3a2f48
                    }
                }
                K::House | K::Void => rg.grass[1],
            };
            px[(y * w + x) as usize] = 0xff000000 | c;
        }
    }
    let mut a = Sprite { w, h, px };
    let mut b = a.clone();
    for y in 0..h {
        for x in 0..w {
            if k_at(x, y) == K::Water {
                b.px[(y * w + x) as usize] = 0xff000000 | water(x, y, 1);
            }
        }
    }
    for (phase, s) in [&mut a, &mut b].into_iter().enumerate() {
        for ty in 0..map.h() {
            for tx in 0..map.w() {
                detail(s, map, flags, tx, ty, phase as i32);
            }
        }
        houses::all(s, map, phase as i32, map.biome == Biome::Star && !flags[map.lit_by]);
    }
    [a, b]
}

pub fn put(sprite: &mut Sprite, x: i32, y: i32, c: u32) {
    if x >= 0 && y >= 0 && x < sprite.w && y < sprite.h {
        sprite.px[(y * sprite.w + x) as usize] = 0xff000000 | c;
    }
}

pub fn rect(sprite: &mut Sprite, x: i32, y: i32, w: i32, h: i32, c: u32) {
    for yy in y..y + h {
        for xx in x..x + w {
            put(sprite, xx, yy, c);
        }
    }
}

/// Bevelled box: outline, light top-left, dark bottom-right.
pub fn block(sprite: &mut Sprite, x: i32, y: i32, w: i32, h: i32, c: u32) {
    rect(sprite, x, y, w, h, mix(c, INK, 0.7));
    rect(sprite, x + 1, y + 1, w - 2, h - 2, ramp(c, 1));
    rect(sprite, x + 1, y + 1, w - 3, h - 3, ramp(c, 3));
    rect(sprite, x + 2, y + 2, w - 4, h - 4, c);
}

/// Small shaded pebble or leaf.
pub fn blob(sprite: &mut Sprite, cx: i32, cy: i32, rx: i32, ry: i32, c: u32) {
    for y in -ry - 1..=ry + 1 {
        for x in -rx - 1..=rx + 1 {
            let (u, v) = (x as f32 / (rx as f32 + 0.3), y as f32 / (ry as f32 + 0.3));
            let d = u * u + v * v;
            if d <= 1.0 {
                put(
                    sprite,
                    cx + x,
                    cy + y,
                    if u + v < -0.6 {
                        ramp(c, 3)
                    } else if u + v > 0.7 {
                        ramp(c, 1)
                    } else {
                        c
                    },
                );
            } else if (x as f32 / (rx as f32 + 1.3)).powi(2) + (y as f32 / (ry as f32 + 1.3)).powi(2) <= 1.0 {
                put(sprite, cx + x, cy + y, mix(c, INK, 0.6));
            }
        }
    }
}

/// One tile of tall grass or reeds, over transparent or painted ground.
pub fn blades(sprite: &mut Sprite, x: i32, y: i32, reeds: bool, biome: Biome) {
    let g = region(biome).tall;
    let (dark, body, tip) = if reeds { (0x7c7a44, 0xa8a452, 0xd6cc72) } else { (g[0], g[1], g[2]) };
    for row in 0..3 {
        for i in 0..5 {
            let j = hash(i + row * 5, 11) as i32 & 3;
            let (bx, by) = (x + 2 + i * 6 + (row & 1) * 3, y + 11 + row * 10);
            let lean = if (i + row) % 2 == 0 { 1 } else { -1 };
            let len = 11 + j;
            for k in 0..len {
                let t = k as f32 / len as f32;
                let off = (t * t * 4.0) as i32 * lean;
                let wd = if t < 0.45 {
                    3
                } else if t < 0.8 {
                    2
                } else {
                    1
                };
                for q in 0..wd {
                    put(
                        sprite,
                        bx + off + q,
                        by - k,
                        if t > 0.72 {
                            tip
                        } else if q == 0 {
                            body
                        } else {
                            dark
                        },
                    );
                }
            }
            if !reeds && (i * 3 + row) % 7 == 0 {
                let t = bx + 4 * lean;
                rect(sprite, t, by - len - 1, 2, 3, g[3]);
            }
            if reeds && (i + row) % 3 == 0 {
                rect(sprite, bx + 2 * lean, by - len - 3, 2, 5, 0x9a6440);
            }
        }
    }
}

fn detail(sprite: &mut Sprite, map: &Map, flags: &[bool], tx: i32, ty: i32, phase: i32) {
    let (x, y) = (tx * P, ty * P);
    let c = map.tile_in(tx, ty, flags);
    let n = |dx: i32, dy: i32| map.tile_in(tx + dx, ty + dy, flags);
    let hs = hash(tx, ty);
    match c {
        '.' if kind(c) == K::Grass => {
            for i in 0..2 {
                // Loose tufts keep open lawns from looking flat.
                let h = hash(tx * 5 + i, ty * 3 + 1);
                if h % 3 != 0 {
                    continue;
                }
                let (gx, gy) = (x + 4 + (h >> 4) as i32 % 22, y + 8 + (h >> 10) as i32 % 20);
                for (dx, len) in [(-3, 3), (0, 5), (3, 4)] {
                    for k in 0..len {
                        put(
                            sprite,
                            gx + dx + dx.signum() * (k / 2),
                            gy - k,
                            if k + 1 == len { region(map.biome).tuft[1] } else { region(map.biome).tuft[0] },
                        );
                    }
                }
            }
        }
        ',' if matches!(map.biome, Biome::Ash | Biome::Foundry) => {
            // Nothing blooms here: a few stones, some still glowing.
            for (i, (fx, fy)) in [(8, 10), (21, 17), (12, 24)].into_iter().enumerate() {
                blob(sprite, x + fx, y + fy + 1, 5, 3, 0x2f2430);
                blob(sprite, x + fx, y + fy, 4, 3, 0x6f5f66);
                if (hs as usize + i) % 3 == 0 {
                    rect(sprite, x + fx - 1, y + fy - 1, 3, 1, 0xff9a4a);
                    put(sprite, x + fx + 1, y + fy, 0xffd36b);
                }
            }
        }
        ',' => {
            let col = [0xf6a5c0, 0xfff2a0, 0xc9b8ff][(hs % 3) as usize];
            for (fx, fy) in [(8, 10), (22, 17), (12, 25)] {
                for k in 0..5 {
                    put(sprite, x + fx, y + fy + 2 + k, 0x4a8a58);
                }
                put(sprite, x + fx + 2, y + fy + 4, 0x67b066);
                put(sprite, x + fx + 1, y + fy + 5, 0x67b066);
                for (dx, dy) in [(0, -3), (3, -1), (2, 2), (-2, 2), (-3, -1)] {
                    rect(sprite, x + fx + dx - 1, y + fy + dy - 1, 3, 3, ramp(col, 1));
                    rect(sprite, x + fx + dx - 1, y + fy + dy - 1, 2, 2, col);
                }
                rect(sprite, x + fx - 1, y + fy - 1, 3, 3, 0xf0a030);
                put(sprite, x + fx - 1, y + fy - 1, 0xffd36b);
            }
        }
        '"' => {
            for yy in 0..P {
                for xx in 0..P {
                    // Rounded patch edges, so meadows don't end in square steps.
                    let (a, b) = (n(if xx < 16 { -1 } else { 1 }, 0) == '"', n(0, if yy < 16 { -1 } else { 1 }) == '"');
                    let (dx, dy) = (if xx < 16 { 9 - xx } else { xx - 22 }, if yy < 16 { 9 - yy } else { yy - 22 });
                    if !a && !b && dx > 0 && dy > 0 && dx * dx + dy * dy > 81 {
                        continue;
                    }
                    put(
                        sprite,
                        x + xx,
                        y + yy,
                        if cloud(x + xx, y + yy, 14) > 0.55 {
                            mix(region(map.biome).tall[1], region(map.biome).grass[1], 0.35)
                        } else {
                            mix(region(map.biome).tall[1], region(map.biome).grass[0], 0.2)
                        },
                    );
                }
            }
            blades(sprite, x, y, false, map.biome)
        }
        'n' => blades(sprite, x, y, true, map.biome),
        'V' => {
            for yy in 0..P {
                for xx in 0..P {
                    // A dark mouth ringed with fitted stones.
                    let inside = |r: i32| {
                        let (dx, dy) = (xx - 16, (yy - 15).min(0));
                        dx * dx + dy * dy < r * r
                    };
                    if inside(9) {
                        put(sprite, x + xx, y + yy, mix(0x0f0a20, 0x3a2f58, (yy as f32 / 32.0).powi(3)));
                    } else if inside(14) {
                        let an = ((yy as f32 - 15.0).min(0.0)).atan2(xx as f32 - 16.0);
                        let seam = if yy > 15 { yy % 8 == 0 } else { (an * 5.0).fract().abs() < 0.12 };
                        put(
                            sprite,
                            x + xx,
                            y + yy,
                            if seam {
                                0x4a4058
                            } else if !inside(13) {
                                0x5f5468
                            } else if inside(10) {
                                0x6f6478
                            } else {
                                0x9f94a4
                            },
                        );
                    }
                }
            }
        }
        'u' => {
            for i in 0..8 {
                let h = hash(tx * 9 + i, ty * 7);
                let r = 2 + (h >> 16) as i32 % 3;
                blob(
                    sprite,
                    x + 4 + (h % 25) as i32,
                    y + 5 + ((h >> 8) % 24) as i32,
                    r + 1,
                    r - 1,
                    if i % 4 == 0 { 0xc06a4a } else { 0x968aa8 },
                );
            }
        }
        'f' => {
            let side = |q: char| q == 'f';
            for (on, x0) in [(side(n(-1, 0)), 0), (side(n(1, 0)), 16)] {
                if on {
                    for k in [12, 20] {
                        rect(sprite, x + x0, y + k, 16, 4, 0xc89c74);
                        rect(sprite, x + x0, y + k, 16, 1, 0xf0cfa4);
                        rect(sprite, x + x0, y + k + 4, 16, 1, 0x5f4030);
                    }
                }
            }
            for k in [5, 21] {
                block(sprite, x + k, y + 7, 7, 23, 0xd8b088);
                rect(sprite, x + k + 1, y + 6, 5, 1, 0xf0cfa4);
            }
        }
        'r' => {
            let (l, r, u, d) = (n(-1, 0) != 'r', n(1, 0) != 'r', n(0, -1) != 'r', n(0, 1) != 'r');
            for yy in 0..P {
                for xx in 0..P {
                    let e = [(l, xx), (r, 31 - xx), (u, yy), (d, 31 - yy)]
                        .iter()
                        .filter(|q| q.0)
                        .map(|q| q.1)
                        .min()
                        .unwrap_or(99);
                    let (gx, gy) = ((xx % 16 - 8).abs(), (yy % 16 - 8).abs());
                    let col = if e < 1 {
                        0x6a2a40
                    } else if e < 4 {
                        0xf2c06a
                    } else if e < 5 {
                        0x7f3048
                    } else if gx + gy == 7 {
                        0xc25a68
                    } else if gx + gy < 3 {
                        0xf2c06a
                    } else if (xx + yy) % 2 == 0 {
                        0xa8455a
                    } else {
                        0xa24156
                    };
                    put(sprite, x + xx, y + yy, col);
                }
            }
        }
        'x' => {
            block(sprite, x + 2, y + 2, 28, 26, 0x5f8a6a);
            for yy in 0..18 {
                for xx in 0..20 {
                    put(sprite, x + 6 + xx, y + 6 + yy, if (xx + yy) % 4 < 2 { 0x86b088 } else { 0x78a27c });
                }
            }
        }
        'k' => {
            block(sprite, x, y - 12, P, 42, 0x7a5040);
            rect(sprite, x + 3, y - 9, 26, 36, 0x3f2a30);
            for r in 0..3 {
                let base = y - 9 + (r + 1) * 12;
                let mut bx = x + 3;
                let mut i = 0;
                while bx < x + 27 {
                    let h = hash(tx * 16 + i, ty * 3 + r);
                    let (bw, bh) = (3 + (h % 2) as i32, 7 + (h >> 3) as i32 % 3);
                    let col = [0xc65a45, 0x4a7fc0, 0xe0b050, 0x5fa060, 0x9a70c0, 0xe8dcc0][(h >> 6) as usize % 6];
                    rect(sprite, bx, base - bh, bw, bh, ramp(col, 1));
                    rect(sprite, bx, base - bh, bw - 1, bh, col);
                    rect(sprite, bx, base - bh + 2, bw - 1, 1, ramp(col, 4));
                    bx += bw;
                    i += 1;
                }
                rect(sprite, x + 2, base, 28, 2, 0xa87450);
            }
        }
        'h' => {
            rect(sprite, x, y - 28, P, 58, 0x6a5f70);
            for r in 0..8 {
                for i in 0..3 {
                    let bx = x + i * 12 - (r % 2) * 6;
                    let (a, b) = (bx.max(x), (bx + 11).min(x + P));
                    let col = [0x9a8f9e, 0x8f8294, 0xa59aa6][(hash(tx * 3 + i, r) % 3) as usize];
                    rect(sprite, a, y - 27 + r * 7, b - a, 6, ramp(col, 1));
                    rect(sprite, a, y - 27 + r * 7, b - a, 5, col);
                    rect(sprite, a, y - 27 + r * 7, b - a, 1, ramp(col, 3));
                }
            }
            rect(sprite, x, y - 8, P, 5, 0x8a5a40);
            rect(sprite, x, y - 8, P, 2, 0xb87850);
            rect(sprite, x, y - 3, P, 1, INK);
            rect(sprite, x, y - 2, P, 28, 0x2a1f30);
            for i in 0..2 {
                blob(sprite, x + 8 + i * 16, y + 22, 7, 2, 0x7a4a38);
            }
            for i in 0..P {
                let f = (cloud((x + i) * 3, phase * 97 + 5, 17) * 19.0) as i32 + 4;
                for k in 0..f {
                    put(
                        sprite,
                        x + i,
                        y + 22 - k,
                        if k * 3 < f {
                            0xfff6b8
                        } else if k * 3 < f * 2 {
                            0xffb845
                        } else {
                            0xf06a3a
                        },
                    );
                }
            }
            rect(sprite, x, y + 25, P, 5, 0x8f8294);
            rect(sprite, x, y + 25, P, 1, 0xc0b4c2);
            rect(sprite, x, y + 30, P, 1, 0x4a4050);
        }
        'p' => {
            for (dx, dy, r) in [(9, 9, 5), (23, 8, 5), (16, 2, 6), (11, 0, 4), (22, 0, 4), (16, 11, 6)] {
                blob(sprite, x + dx, y + dy, r - 1, r, 0x4f9f62);
                put(sprite, x + dx, y + dy - 1, 0x8fd488);
                put(sprite, x + dx, y + dy, 0x8fd488);
            }
            for k in 0..12 {
                rect(sprite, x + 8 + k / 4, y + 18 + k, 16 - k / 4 * 2, 1, if k == 11 { 0x7a3a2a } else { 0xb5603f });
                rect(sprite, x + 9 + k / 4, y + 18 + k, 3, 1, 0xd98a66);
            }
            block(sprite, x + 6, y + 15, 20, 5, 0xd07f55);
        }
        'b' => {
            let (l, r, u) = (n(-1, 0) != 'b', n(1, 0) != 'b', n(0, -1) != 'b');
            rect(sprite, x, y, P, P, 0x5f8fd0);
            for yy in 0..P {
                for xx in 0..P {
                    if (xx + yy) % 8 == 0 || (xx + 32 - yy) % 8 == 0 {
                        put(sprite, x + xx, y + yy, 0x6f9edb);
                    }
                }
            }
            if u {
                rect(sprite, x, y, P, 5, 0x8a5a40);
                rect(sprite, x, y, P, 1, 0xb87850);
                rect(sprite, x, y + 5, P, 15, 0xe4dfe8);
                block(sprite, x + 5, y + 6, 22, 12, 0xfdf3e0);
                rect(sprite, x, y + 20, P, 4, 0xa9c8f0);
                rect(sprite, x, y + 24, P, 1, 0x4a76b0);
            }
            if l {
                rect(sprite, x, y, 3, P, 0x6d4a35);
            }
            if r {
                rect(sprite, x + 29, y, 3, P, 0x6d4a35);
            }
            if n(0, 1) != 'b' {
                rect(sprite, x, y + 27, P, 5, 0x8a5a40);
                rect(sprite, x, y + 27, P, 1, 0xb87850);
            }
        }
        't' | 'c' => {
            let open = n(0, 1) != c;
            for yy in 0..P {
                for xx in 0..P {
                    put(
                        sprite,
                        x + xx,
                        y + yy,
                        if open && yy > 22 {
                            if xx % 11 == 0 {
                                0x7a4e36
                            } else {
                                0xa0683f
                            }
                        } else if (yy + hash(tx, yy / 5) as i32 % 3) % 9 == 0 && hash(xx / 5, y + yy) % 3 != 0 {
                            0xb97f4c
                        } else {
                            0xc88d58
                        },
                    );
                }
            }
            if n(0, -1) != c {
                rect(sprite, x, y, P, 2, 0xecc08c);
            }
            if n(-1, 0) != c {
                rect(sprite, x, y, 1, P, 0x6d4a35);
            }
            if n(1, 0) != c {
                rect(sprite, x + 31, y, 1, P, 0x6d4a35);
            }
            if open {
                rect(sprite, x, y + 21, P, 1, 0xe6b27a);
                rect(sprite, x, y + 22, P, 1, 0x6d4a35);
                rect(sprite, x, y + 31, P, 1, 0x4f3428);
            }
            if hs % 2 == 0 {
                blob(sprite, x + 13, y + 11, 5, 4, 0xfdf3e0);
                blob(sprite, x + 13, y + 10, 3, 1, 0x8a5a40);
                rect(sprite, x + 19, y + 10, 2, 3, 0xe4d6c0);
            } else if hs % 5 == 1 {
                blob(sprite, x + 16, y + 11, 8, 4, 0xe0a868);
                for i in 0..3 {
                    rect(sprite, x + 11 + i * 4, y + 9, 1, 4, 0xb07840);
                }
            }
        }
        _ => {}
    }
}

/// Standing props drawn in depth order with characters.
/// Loose grass or reeds in a region's colours, drawn over feet that stand in it.
pub fn tuft(reeds: bool, biome: Biome) -> Sprite {
    let mut s = Sprite { w: P, h: P, px: vec![0; (P * P) as usize] };
    blades(&mut s, 0, 0, reeds, biome);
    s
}

pub struct Props {
    pub tree: [Sprite; 8],
    pub lamp: [Sprite; 2],
    pub sign: Sprite,
    pub item: Sprite,
    pub beacon: [Sprite; 3],
    pub crystal: Sprite,
    pub grass: Sprite,
    pub reeds: Sprite,
}

impl Props {
    pub fn new() -> Self {
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        use S::*;
        let lamp = |on: bool| {
            paint(
                28,
                &[0x4a3f66, if on { 0xffd86a } else { 0x6a6a8a }, 0x8a7a9a, if on { 0xfffbe0 } else { 0x8a8aa8 }],
                &[
                    E(14., 26., 3.4, 1.4, 0., 0),
                    L(14., 25., 0.9, 14., 13., 0.9, 0),
                    E(14., 13., 2.4, 1., 0., 2),
                    E(14., 8.4, 3.6, 4., 0., 1),
                    M(14., 9., 1.5, 2.2, 0., 3),
                    P(&[(9., 5.2), (14., 0.8), (19., 5.2)], 0),
                    E(14., 1., 0.9, 0.9, 0., 2),
                ],
            )
        };
        let beacon = |k: i32| {
            let mut v = vec![
                P(&[(7., 40.), (12., 26.), (28., 26.), (33., 40.)], 0),
                M(20., 30., 13., 0.5, 0., 1),
                M(20., 34.5, 13., 0.5, 0., 1),
                M(16., 32.2, 0.4, 2., 0., 1),
                M(24., 32.2, 0.4, 2., 0., 1),
                M(20., 37., 0.4, 2.2, 0., 1),
                M(12., 37., 0.4, 2.2, 0., 1),
                M(28., 37., 0.4, 2.2, 0., 1),
                E(20., 25., 11., 4., 0., 2),
                M(20., 24., 8.4, 2.3, 0., 1),
            ];
            if k > 0 {
                let o = (k - 1) as f32;
                v.extend([
                    F(15.5 - o * 0.5, 25., 13. + o * 2., 3),
                    F(25. + o * 0.5, 25., 14. - o * 2., 3),
                    F(20. + o, 25.4, 24. - o * 2., 3),
                ]);
            }
            paint(40, &[0xa89cab, 0x6a5f78, 0xc89c5a, 0xff9a3d], &v)
        };
        Props {
            tree: std::array::from_fn(houses::tree),
            lamp: [lamp(false), lamp(true)],
            sign: paint(
                20,
                &[0xd2a670, 0x7a5040],
                &[
                    L(10., 18., 1.3, 10., 11., 1.3, 1),
                    P(
                        &[
                            (2., 4.5),
                            (3.5, 3.),
                            (16.5, 3.),
                            (18., 4.5),
                            (18., 11.),
                            (16.5, 12.5),
                            (3.5, 12.5),
                            (2., 11.),
                        ],
                        0,
                    ),
                    M(10., 6., 5.4, 0.45, 0., 1),
                    M(9., 8., 4.4, 0.45, 0., 1),
                    M(10., 10., 5., 0.45, 0., 1),
                ],
            ),
            item: paint(
                16,
                &[0xd05f8a, 0xffd86a, 0xf0a0c0],
                &[
                    E(8., 10., 5., 4.4, 0., 0),
                    M(6.2, 8.6, 1.3, 0.9, -30., 2),
                    P(&[(5., 3.), (8., 4.6), (11., 3.), (10.2, 6.4), (5.8, 6.4)], 0),
                    E(8., 6.3, 2.6, 0.9, 0., 1),
                ],
            ),
            beacon: [beacon(0), beacon(1), beacon(2)],
            crystal: paint(
                22,
                &[0x8f7fe0, 0xc9b8ff, 0xf0e8ff],
                &[
                    P(&[(3., 20.), (2., 13.), (5., 8.), (8., 13.), (9., 20.)], 0),
                    P(&[(13., 20.), (14., 12.), (18., 7.), (20.5, 13.), (20., 20.)], 0),
                    P(&[(7., 20.), (7., 7.), (11., 1.5), (15., 7.), (15., 20.)], 1),
                    P(&[(8.6, 18.5), (8.6, 8.), (10.6, 4.6), (10.6, 18.5)], 2),
                ],
            ),
            grass: tuft(false, Biome::Meadow),
            reeds: tuft(true, Biome::Meadow),
        }
    }
}

impl Default for Props {
    fn default() -> Self {
        Self::new()
    }
}

/// The colour of a Bushel hat.
const WICKER: u32 = 0xcf9f5c;
/// People are built from the same painter shapes as the kin, on a 24-unit square.
/// frames[dir][step], dir: up, down, side (facing right); step: standing, left foot, right foot.
pub fn person(l: Look, hero: bool) -> [[Sprite; 3]; 3] {
    use S::*;
    let (style, l) = look::cut(l);
    // 0 hair/hat, 1 coat, 2 skin, 3 trousers, 4 boots, 5 trim, 6 dark coat, 7 blush, 8 hair under hats
    let pal = [
        l[0],
        l[1],
        l[2],
        l[3],
        0x5a3a30,
        0xffc14d,
        mix(l[1], INK, 0.24),
        mix(l[2], 0xe8584f, 0.35),
        0x5f4038,
        0x241a3a,
        0xffffff,
    ];
    let (cap, hard) = (style == look::CAP, style == look::HARD);
    let hood = style == look::HOOD;
    let long = style == look::LONG;
    let ada = style == look::ADA_CUT;
    let bun = style == look::BUN || ada;
    let corrie = matches!(style, look::SATCHEL | look::SATCHEL_BASKET);
    let basket = matches!(style, look::PINT | look::SATCHEL_BASKET) || look::band(style).is_some();
    let hat = hero || cap || hard || basket;
    // The basket's shadow, its weave and band, sacking and the ladle's tin.
    let pal: Vec<u32> = pal
        .into_iter()
        .chain([
            mix(WICKER, INK, 0.42),
            WICKER,
            look::band(style).unwrap_or(mix(WICKER, INK, 0.2)),
            0x3f3f86,
            0xb8bccb,
            0x7a5236,
        ])
        .collect();
    let mk = |dir: usize, step: usize| {
        let mut v: Vec<S> = vec![];
        let hair = if hat && !corrie { 8 } else { 0 };
        let bob = if step == 0 { 0.0 } else { -0.6 };
        // Legs
        if dir < 2 {
            for (i, x) in [10.0f32, 14.0].into_iter().enumerate() {
                let up = if step == i + 1 { 2.0 } else { 0.0 };
                v.push(L(x, 17.5, 1.5, x, 20.6 - up, 1.5, 3));
                v.push(E(x, 21.9 - up, 1.9, 1.3, 0., 4));
            }
        } else {
            let (a, b) = [(0.4, -0.4), (3.0, -3.0), (-2.6, 2.8)][step];
            for (d, lift) in [(b, if step == 2 { 0.0 } else { 0.5 }), (a, 0.0f32)] {
                v.push(L(12., 17.5, 1.6, 12. + d, 20.6 - lift, 1.5, 3));
                v.push(E(12.6 + d, 21.9 - lift, 2.1, 1.3, 0., 4));
            }
        }
        let sw = [0.0, 1.0, -1.0][step];
        if long && dir != 1 {
            v.push(E(if dir == 2 { 10. } else { 12. }, 12. + bob, 4.4, 5., 0., 0));
        }
        if long && dir == 1 {
            v.push(E(12., 11.5 + bob, 5.8, 5., 0., 0));
        }
        // Body
        if dir < 2 {
            v.push(L(7.9, 13.6 + bob, 1.3, 7.2, 16.6 + bob + sw * 0.7, 1.3, 6));
            v.push(E(7.2, 18. + bob + sw * 0.7, 1.1, 1.1, 0., 2));
            v.push(L(16.1, 13.6 + bob, 1.3, 16.8, 16.6 + bob - sw * 0.7, 1.3, 6));
            v.push(E(16.8, 18. + bob - sw * 0.7, 1.1, 1.1, 0., 2));
            v.push(L(12., 13.8 + bob, 3.3, 12., 16.2 + bob, 3.9, 1));
            if dir == 1 {
                v.extend([M(12., 16. + bob, 0.35, 4., 0., 6), M(12., 12.6 + bob, 3., 1., 0., 5)]);
            } else {
                v.push(M(12., 17.4 + bob, 4., 0.6, 0., 6));
            }
        } else {
            v.push(L(12., 13.8 + bob, 2.9, 11.8, 16.2 + bob, 3.4, 1));
            v.push(M(13.4, 12.4 + bob, 2.6, 0.9, 0., 5));
            v.push(L(11.8, 13.8 + bob, 1.3, 12. + sw * 1.8, 16.8 + bob, 1.3, 6));
            v.push(E(12.2 + sw * 2., 18.1 + bob, 1.1, 1.1, 0., 2));
        }
        // Head
        let y = 8.0 + bob;
        if bun {
            v.push(E(if dir == 2 { 8. } else { 12. }, y - 4.9, 2.3, 1.9, 0., 0));
        }
        match dir {
            0 => {
                v.push(E(12., y, 5.4, 5., 0., hair));
                if hood {
                    v.push(M(12., y + 3.6, 4., 0.6, 0., 6));
                }
            }
            1 => {
                v.push(E(12., y - 0.3, 5.6, 5.1, 0., hair));
                v.extend([D(12., y + 1.6, 4.5, 3.3, 2, 1), D(12., y + 1.2, 4.4, 2.9, 2, 2)]);
                if !hood {
                    v.push(M(12., y - 1.5, 4.4, 1.1, 0., hair));
                }
                v.extend([D(9., y + 2.8, 0.8, 0.55, 7, 2), D(15., y + 2.8, 0.8, 0.55, 7, 2)]);
                for x in [10.25, 13.75] {
                    v.extend([D(x, y + 1.25, 0.6, 1.1, 9, 2), D(x, y + 0.75, 0.3, 0.3, 10, 2)]);
                }
                v.push(D(12., y + 3.2, 0.8, 0.3, 7, 1));
            }
            _ => {
                v.push(E(12., y - 0.3, 5.3, 5.1, 0., hair));
                v.extend([D(15., y + 1.6, 3.4, 3.2, 2, 1), D(15.2, y + 1.2, 3.2, 2.9, 2, 2)]);
                v.push(M(14., y - 1.5, 3.6, 1.1, 0., hair));
                v.extend([
                    D(14.2, y + 2.8, 0.8, 0.55, 7, 2),
                    D(15.75, y + 1.25, 0.6, 1.1, 9, 2),
                    D(15.75, y + 0.75, 0.3, 0.3, 10, 2),
                ]);
            }
        }
        // A long coat almost to the ground, over the legs.
        if ada {
            let (x, w) = if dir == 2 { (11.8, 3.3) } else { (12., 4.2) };
            v.push(L(x, 16. + bob, w - 0.5, x + sw * 0.3, 19.2 + bob, w, 1));
            if dir == 1 {
                v.push(M(12., 18. + bob, 0.35, 4., 0., 6));
            }
        }
        // The covered basket on Ada's arm, with a thread of light at the lid.
        if ada && dir > 0 {
            let x = if dir == 2 { 15. } else { 18.2 };
            v.extend([
                L(x - 1.8, 16.2 + bob, 0.45, x, 13.6 + bob, 0.45, 16),
                L(x, 13.6 + bob, 0.45, x + 1.8, 16.2 + bob, 0.45, 16),
                E(x, 18.4 + bob, 2.7, 2., 0., 12),
                M(x, 18.9 + bob, 2.7, 0.35, 0., 11),
                E(x, 16.8 + bob, 2.9, 0.85, 0., 11),
                D(x, 16.9 + bob, 2.2, 0.28, 5, 3),
                E(x, 16.1 + bob, 2.2, 0.8, 0., 1),
            ]);
        }
        if ada && dir == 0 {
            v.push(E(6., 18.2 + bob, 2.4, 2., 0., 12));
            v.push(E(6., 16.8 + bob, 2.6, 0.8, 0., 1));
        }
        // Neckerchief, and the ladle every Pint carries.
        if basket {
            v.push(M(if dir == 2 { 13. } else { 12. }, 13.2 + bob, 3.2, 1.1, 0., 14));
            if dir == 1 {
                v.push(D(12., 14.7 + bob, 1.1, 0.9, 14, 1));
            }
        }
        if style == look::PINT && dir > 0 {
            let x = if dir == 2 { 15.6 + sw * 1.6 } else { 18.2 };
            v.extend([
                L(x, 18. + bob, 0.5, x + 1.2, 12.6 + bob, 0.5, 15),
                E(x + 1.6, 11.6 + bob, 1.7, 1.4, 0., 11),
                D(x + 1.6, 11.3 + bob, 1.2, 0.7, 5, 3),
            ]);
        }
        // Corrie's satchel of manuals.
        if corrie {
            let x = if dir == 2 { 10.4 } else { 7. };
            v.extend([
                L(x + 0.6, 16.6 + bob, 0.5, if dir == 2 { 13. } else { 15.4 }, 12.8 + bob, 0.5, 16),
                E(x, 17.8 + bob, 2.3, 1.9, 0., 16),
                M(x, 17. + bob, 2.3, 0.6, 0., 12),
                M(x + 0.3, 18.2 + bob, 0.5, 0.6, 0., 5),
            ]);
        }
        if corrie && !basket {
            for (x, up, w, t) in [(13.4f32, 5.4f32, 2., -28.), (15., 4.4, 1.6, -40.)] {
                v.push(E(x - if dir == 2 { 1.2 } else { 0. }, y - up, w, 0.9, t, 0));
            }
        }
        if basket {
            let x = if dir == 2 { 12.4 } else { 12. };
            // Upturned wicker, pulled down to the eyebrows: a round top, a woven side and a rolled rim.
            v.push(L(x, y - 5.2, 4.1, x, y - 2.6, 5.4, 12));
            for (dy, w) in [(-6.4f32, 4.4f32), (-4.6, 5.6)] {
                v.push(M(x, y + dy, w, 0.28, 0., 11));
            }
            for d in [-3.4f32, -1.2, 1.2, 3.4] {
                v.push(M(x + d, y - 5.4, 0.26, 3.2, d * 3., 11));
            }
            if look::band(style).is_some() {
                v.push(M(x, y - 3.2, 6.4, 1.25, 0., 13));
            }
            v.push(L(x - 5.4, y - 1.5, 0.95, x + 5.4, y - 1.5, 0.95, 12));
            for i in 0..6 {
                v.push(M(x - 5. + i as f32 * 2., y - 1.5, 0.3, 0.9, 24., 11));
            }
        } else if hat {
            let wide = if hero {
                7.6
            } else if cap {
                5.2
            } else {
                6.
            };
            let x = if dir == 2 { 12.4 } else { 12. };
            v.push(E(x, y - 2.3, wide, if hero { 1.7 } else { 1.3 }, 0., 0));
            v.push(E(12., y - 4.1, if hero { 4.3 } else { 5. }, if cap { 2.1 } else { 2.7 }, 0., 0));
            v.push(M(12., y - 2.9, if hero { 4.4 } else { 5. }, 0.7, 0., if cap { 1 } else { 5 }));
            if hard && dir > 0 {
                v.push(E(if dir == 2 { 16. } else { 12. }, y - 4.6, 1.5, 1.5, 0., 5));
            }
        }
        let mut p = Painter::new(24 * RES, 24.0, &pal);
        p.draw(&v);
        p.finish()
    };
    std::array::from_fn(|d| std::array::from_fn(|s| mk(d, s)))
}
