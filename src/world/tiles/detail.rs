//! What stands or lies on a tile, painted over its ground: flowers, fences, rugs, furniture.
use super::{blades, blob, block, cloud, hash, kind, put, rect, Terrain, P};
use crate::engine::gfx::{mix, ramp, Sprite, INK};
use crate::world::houses::region;
use crate::world::maps::{Biome, Map};

/// The tile being painted: where it is on the map and, in pixels, in the picture.
struct Spot<'a> {
    map: &'a Map,
    flags: &'a [bool],
    tx: i32,
    ty: i32,
    x: i32,
    y: i32,
    letter: char,
    /// Always the same for the same tile, so that its look never changes.
    luck: u32,
    /// Which of the two pictures of moving things this is.
    phase: i32,
}

impl Spot<'_> {
    /// The letter of a tile near this one.
    fn next(&self, dx: i32, dy: i32) -> char {
        self.map.tile_in(self.tx + dx, self.ty + dy, self.flags)
    }
}

pub(super) fn detail(sprite: &mut Sprite, map: &Map, flags: &[bool], tx: i32, ty: i32, phase: i32) {
    let letter = map.tile_in(tx, ty, flags);
    let spot = Spot { map, flags, tx, ty, x: tx * P, y: ty * P, letter, luck: hash(tx, ty), phase };
    match letter {
        '.' | ',' if map.biome == Biome::Desert => stones(sprite, &spot),
        '.' if kind(letter) == Terrain::Grass => loose_tufts(sprite, &spot),
        ',' if matches!(map.biome, Biome::Ash | Biome::Foundry) => embers(sprite, &spot),
        ',' => flowers(sprite, &spot),
        '"' => tall_grass(sprite, &spot),
        'n' => blades(sprite, spot.x, spot.y, true, map.biome),
        'V' => cave_mouth(sprite, &spot),
        '*' => sea_rock(sprite, &spot),
        'u' => pebbles(sprite, &spot),
        'f' => fence(sprite, &spot),
        'r' => rug(sprite, &spot),
        'x' => mat(sprite, &spot),
        'k' => bookcase(sprite, &spot),
        'h' => hearth(sprite, &spot),
        'p' => potted_plant(sprite, &spot),
        'b' => bed(sprite, &spot),
        't' | 'c' => table(sprite, &spot),
        _ => {}
    }
}

/// Loose tufts keep open lawns from looking flat.
fn loose_tufts(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    for i in 0..2 {
        let h = hash(spot.tx * 5 + i, spot.ty * 3 + 1);
        if !h.is_multiple_of(3) {
            continue;
        }
        let (gx, gy) = (x + 4 + (h >> 4) as i32 % 22, y + 8 + (h >> 10) as i32 % 20);
        for (dx, len) in [(-3, 3), (0, 5), (3, 4)] {
            for k in 0..len {
                put(
                    sprite,
                    gx + dx + dx.signum() * (k / 2),
                    gy - k,
                    if k + 1 == len {
                        region(spot.map.biome).tuft[1]
                    } else {
                        region(spot.map.biome).tuft[0]
                    },
                );
            }
        }
    }
}

/// On open sand a stone now and then, and where the map says so a few of them with a small dry flower between.
fn stones(sprite: &mut Sprite, spot: &Spot) {
    let (x, y, luck) = (spot.x, spot.y, spot.luck as i32 & 0xffff);
    if spot.letter == '.' {
        if luck % 9 == 0 {
            blob(sprite, x + 6 + luck / 9 % 20, y + 8 + luck / 180 % 16, 2 + luck % 2, 2, 0xb8765c);
        }
        return;
    }
    for (i, (dx, dy)) in [(7, 11), (23, 9), (18, 24)].into_iter().enumerate() {
        blob(sprite, x + dx, y + dy, 4 - i as i32 % 2, 3, [0xc87a5c, 0xb0685a, 0xd89a78][i]);
    }
    for (dx, tall) in [(-3, 5), (0, 8), (3, 6)] {
        for up in 0..tall {
            put(sprite, x + 13 + dx + dx.signum() * up / 3, y + 20 - up, 0x86a084);
        }
        rect(sprite, x + 12 + dx + dx.signum() * tall / 3, y + 19 - tall, 3, 2, 0xff9ab0);
    }
}

/// Rocks standing out of the sea, wet and dark at the foot, with the water breaking round them.
fn sea_rock(sprite: &mut Sprite, spot: &Spot) {
    let (x, y, luck) = (spot.x, spot.y, spot.luck as i32 & 0xffff);
    let side = if luck & 1 == 0 { 1 } else { -1 };
    let peaks = [
        (16 + side * 7, 22, 6 + luck / 2 % 3, 12 + luck / 6 % 5),
        (16 - side * 3, 26, 10 + luck / 30 % 3, 20 + luck / 90 % 5),
        (16 + side * 9, 28, 5, 7 + luck / 450 % 3),
    ];
    for (middle, foot, half, tall) in peaks {
        for i in -half - 3..=half + 3 {
            let far = i * i * 100 / ((half + 3) * (half + 3));
            if far <= 100 && (i + spot.phase * 2 + luck).rem_euclid(5) != 0 {
                let dip = (100 - far) / 34;
                rect(sprite, x + middle + i, y + foot + dip - 1, 1, 2, 0xd8f2fa);
            }
        }
        for row in 0..tall {
            // Broad shoulders under a blunt top, and never quite straight.
            let down = (row + 1) as f32 / tall as f32;
            let rough = |salt: i32| hash(row / 3 + salt, luck) as i32 % 3 - 1;
            let wide = (half as f32 * down.powf(0.6)) as i32;
            let (left, right) = (-wide + rough(1), wide + rough(9));
            let ridge = row / 4 - 2 + rough(5);
            for i in left..=right {
                let base = if row > tall - 5 { 0x5a5668 } else { 0x8d8894 };
                let shade = if i == left || i == right || row == 0 {
                    mix(base, INK, 0.6)
                } else if row < 3 || i == left + 1 {
                    ramp(base, 3)
                } else if i > ridge + 2 || (i + row) % 7 == 0 && row > 5 {
                    ramp(base, 1)
                } else {
                    base
                };
                put(sprite, x + middle + i, y + foot - tall + row, shade);
            }
        }
    }
}

/// Where nothing blooms: a few stones, some still glowing.
fn embers(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    for (i, (fx, fy)) in [(8, 10), (21, 17), (12, 24)].into_iter().enumerate() {
        blob(sprite, x + fx, y + fy + 1, 5, 3, 0x2f2430);
        blob(sprite, x + fx, y + fy, 4, 3, 0x6f5f66);
        if (spot.luck as usize + i).is_multiple_of(3) {
            rect(sprite, x + fx - 1, y + fy - 1, 3, 1, 0xff9a4a);
            put(sprite, x + fx + 1, y + fy, 0xffd36b);
        }
    }
}

/// Three small flowers.
fn flowers(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    let col = [0xf6a5c0, 0xfff2a0, 0xc9b8ff][(spot.luck % 3) as usize];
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

/// A patch of tall grass with rounded edges, so meadows don't end in square steps.
fn tall_grass(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    for yy in 0..P {
        for xx in 0..P {
            let (a, b) =
                (spot.next(if xx < 16 { -1 } else { 1 }, 0) == '"', spot.next(0, if yy < 16 { -1 } else { 1 }) == '"');
            let (dx, dy) = (if xx < 16 { 9 - xx } else { xx - 22 }, if yy < 16 { 9 - yy } else { yy - 22 });
            if !a && !b && dx > 0 && dy > 0 && dx * dx + dy * dy > 81 {
                continue;
            }
            put(
                sprite,
                x + xx,
                y + yy,
                if cloud(x + xx, y + yy, 14) > 0.55 {
                    mix(region(spot.map.biome).tall[1], region(spot.map.biome).grass[1], 0.35)
                } else {
                    mix(region(spot.map.biome).tall[1], region(spot.map.biome).grass[0], 0.2)
                },
            );
        }
    }
    blades(sprite, x, y, false, spot.map.biome)
}

/// A dark mouth ringed with fitted stones.
fn cave_mouth(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    for yy in 0..P {
        for xx in 0..P {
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

/// Loose stones on a cave floor.
fn pebbles(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    for i in 0..8 {
        let h = hash(spot.tx * 9 + i, spot.ty * 7);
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

/// Posts, with rails towards any fence next door.
fn fence(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    let side = |q: char| q == 'f';
    for (on, x0) in [(side(spot.next(-1, 0)), 0), (side(spot.next(1, 0)), 16)] {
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

/// A woven rug with a border along its open sides.
fn rug(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    let (l, r, u, d) =
        (spot.next(-1, 0) != 'r', spot.next(1, 0) != 'r', spot.next(0, -1) != 'r', spot.next(0, 1) != 'r');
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

/// A green doormat.
fn mat(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    block(sprite, x + 2, y + 2, 28, 26, 0x5f8a6a);
    for yy in 0..18 {
        for xx in 0..20 {
            put(sprite, x + 6 + xx, y + 6 + yy, if (xx + yy) % 4 < 2 { 0x86b088 } else { 0x78a27c });
        }
    }
}

/// Three shelves of books.
fn bookcase(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    block(sprite, x, y - 12, P, 42, 0x7a5040);
    rect(sprite, x + 3, y - 9, 26, 36, 0x3f2a30);
    for r in 0..3 {
        let base = y - 9 + (r + 1) * 12;
        let mut bx = x + 3;
        let mut i = 0;
        while bx < x + 27 {
            let h = hash(spot.tx * 16 + i, spot.ty * 3 + r);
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

/// A stone hearth with a moving fire.
fn hearth(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    rect(sprite, x, y - 28, P, 58, 0x6a5f70);
    for r in 0..8 {
        for i in 0..3 {
            let bx = x + i * 12 - (r % 2) * 6;
            let (a, b) = (bx.max(x), (bx + 11).min(x + P));
            let col = [0x9a8f9e, 0x8f8294, 0xa59aa6][(hash(spot.tx * 3 + i, r) % 3) as usize];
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
        let f = (cloud((x + i) * 3, spot.phase * 97 + 5, 17) * 19.0) as i32 + 4;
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

/// A leafy plant in a clay pot.
fn potted_plant(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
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

/// A bed of any size: pillow at the top, boards round the open sides.
fn bed(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    let (l, r, u) = (spot.next(-1, 0) != 'b', spot.next(1, 0) != 'b', spot.next(0, -1) != 'b');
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
    if spot.next(0, 1) != 'b' {
        rect(sprite, x, y + 27, P, 5, 0x8a5a40);
        rect(sprite, x, y + 27, P, 1, 0xb87850);
    }
}

/// A table or counter of any size, some with a plate or a loaf on top.
fn table(sprite: &mut Sprite, spot: &Spot) {
    let (x, y) = (spot.x, spot.y);
    let open = spot.next(0, 1) != spot.letter;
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
                } else if (yy + hash(spot.tx, yy / 5) as i32 % 3) % 9 == 0 && !hash(xx / 5, y + yy).is_multiple_of(3) {
                    0xb97f4c
                } else {
                    0xc88d58
                },
            );
        }
    }
    if spot.next(0, -1) != spot.letter {
        rect(sprite, x, y, P, 2, 0xecc08c);
    }
    if spot.next(-1, 0) != spot.letter {
        rect(sprite, x, y, 1, P, 0x6d4a35);
    }
    if spot.next(1, 0) != spot.letter {
        rect(sprite, x + 31, y, 1, P, 0x6d4a35);
    }
    if open {
        rect(sprite, x, y + 21, P, 1, 0xe6b27a);
        rect(sprite, x, y + 22, P, 1, 0x6d4a35);
        rect(sprite, x, y + 31, P, 1, 0x4f3428);
    }
    if spot.luck.is_multiple_of(2) {
        blob(sprite, x + 13, y + 11, 5, 4, 0xfdf3e0);
        blob(sprite, x + 13, y + 10, 3, 1, 0x8a5a40);
        rect(sprite, x + 19, y + 10, 2, 3, 0xe4d6c0);
    } else if spot.luck % 5 == 1 {
        blob(sprite, x + 16, y + 11, 8, 4, 0xe0a868);
        for i in 0..3 {
            rect(sprite, x + 11 + i * 4, y + 9, 1, 4, 0xb07840);
        }
    }
}
