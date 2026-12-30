//! Procedural tile, prop and character art, drawn at 32 real pixels per tile. This file has the
//! brushes and the letters' terrains; the pictures themselves are in the files beside it.
mod detail;
mod ground;
mod person;
mod props;

pub use ground::ground;
pub use person::{hero, hero_palette, person};
pub use props::Props;

use crate::engine::gfx::{mix, ramp, Sprite, INK, RES};
use crate::world::houses::region;
use crate::world::maps::Biome;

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

/// What the ground of a tile is made of.
#[derive(Clone, Copy, PartialEq)]
enum Terrain {
    Grass,
    Path,
    Sand,
    Water,
    Dock,
    Rock,
    /// Sand heaped too high and too steep to climb.
    Dune,
    Cave,
    Slab,
    CaveWall,
    Floor,
    Wall,
    House,
    Void,
}

/// The ground a map letter stands on.
fn kind(c: char) -> Terrain {
    match c {
        ':' => Terrain::Path,
        's' | 'n' => Terrain::Sand,
        '~' | '*' => Terrain::Water,
        '=' => Terrain::Dock,
        '#' | 'V' => Terrain::Rock,
        '&' => Terrain::Dune,
        'o' | 'u' | '^' => Terrain::Cave,
        'q' => Terrain::Slab,
        '%' => Terrain::CaveWall,
        '_' | 'r' | 'x' | 'k' | 'h' | 'p' | 'b' | 't' | 'c' => Terrain::Floor,
        '|' => Terrain::Wall,
        'R' | 'W' | 'w' | 'D' => Terrain::House,
        ' ' => Terrain::Void,
        _ => Terrain::Grass,
    }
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

/// Standing props drawn in depth order with characters.
/// Loose grass or reeds in a region's colours, drawn over feet that stand in it.
pub fn tuft(reeds: bool, biome: Biome) -> Sprite {
    let mut s = Sprite { w: P, h: P, px: vec![0; (P * P) as usize] };
    blades(&mut s, 0, 0, reeds, biome);
    s
}
