//! Trees, as sprites of their own.
use super::tiles::{blob, hash, put, rect};
use crate::engine::gfx::{mix, ramp, Sprite, INK, RES};

const SIZE: (i32, i32) = (80, 92);
const BARK: [u32; 13] = [
    0x7a5040, 0x8a6048, 0x6a4a40, 0xa8805a, 0x5a4a50, 0x7a5040, 0x5f5260, 0x6a5f88, 0x7a6a50, 0xa08a78, 0x7a9a4a,
    0x4f9a6c, 0x7a5a48,
];

/// How tall a bush is, in units.
pub const BUSH: i32 = 24;

/// The top of a tree, sitting on the ground: 40 units wide, rounded off below, and outlined there like the rest of it.
pub fn bush(kind: usize) -> Sprite {
    let whole = tree(kind);
    let (w, h) = (whole.w, BUSH * RES);
    let inside = |x: i32, y: i32| {
        let sunk = (y - (h - 18)).max(0) as f32 / 18.0;
        let half = w as f32 / 2.0 * (1.0 - sunk * sunk * 0.45);
        (0..w).contains(&x)
            && (0..h).contains(&y)
            && (x as f32 + 0.5 - w as f32 / 2.0).abs() < half
            && whole.px[(y * w + x) as usize] != 0
    };
    let pixel = |i: i32| {
        let (x, y) = (i % w, i / w);
        if !inside(x, y) {
            0
        } else if y > h - 20 && !(inside(x - 2, y) && inside(x + 2, y) && inside(x, y + 2)) {
            0xff000000 | INK
        } else {
            whole.px[(y * w + x) as usize]
        }
    };
    Sprite { w, h, px: (0..w * h).map(pixel).collect() }
}

/// A tree 40 units wide and 46 tall. Kinds: 0 oak, 1 lime, 2 pine, 3 palm, 4 bare, 5 fruit, 6 snowy pine, 7 moon tree,
/// 8 willow, 9 kapok, 10 banana, 11 cactus, 12 thorn tree.
pub fn tree(kind: usize) -> Sprite {
    let (w, h) = SIZE;
    let mut sprite = Sprite { w, h, px: vec![0; (w * h) as usize] };
    match kind {
        2 | 6 => pine(&mut sprite, kind),
        3 => palm(&mut sprite, BARK[kind]),
        4 => bare(&mut sprite, BARK[kind]),
        8 => willow(&mut sprite, BARK[kind]),
        9 => kapok(&mut sprite, BARK[kind]),
        10 => banana(&mut sprite, BARK[kind]),
        11 => cactus(&mut sprite, BARK[kind]),
        12 => thorn(&mut sprite, BARK[kind]),
        _ => leafy(&mut sprite, kind),
    }
    sprite
}

/// A round limb from one point up to another, with its radius at both ends.
fn limb(sprite: &mut Sprite, bark: u32, (x0, y0): (i32, i32), (x1, y1): (i32, i32), (r0, r1): (f32, f32)) {
    let n = (y0 - y1).abs().max((x1 - x0).abs()).max(1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (cx, r) = (x0 as f32 + (x1 - x0) as f32 * t, r0 + (r1 - r0) * t);
        let y = y0 + (y1 - y0) * i / n;
        for xx in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let u = (xx as f32 - cx) / r;
            let c = if u.abs() > 1.0 {
                mix(bark, INK, 0.7)
            } else if hash(xx / 2, y / 5).is_multiple_of(5) {
                ramp(bark, 0)
            } else if u < -0.35 {
                ramp(bark, 3)
            } else if u > 0.4 {
                ramp(bark, 1)
            } else {
                bark
            };
            put(sprite, xx, y, c);
        }
    }
}

/// Drooping boughs in tiers, with snow on them for the snowy kind.
fn pine(sprite: &mut Sprite, kind: usize) {
    limb(sprite, BARK[kind], (40, 89), (40, 60), (5.0, 4.0));
    for (cy, rw, rh) in [(76, 30, 26), (60, 26, 24), (45, 21, 22), (31, 15, 20), (20, 9, 16)] {
        for y in cy - rh..=cy + 4 {
            for x in (40 - rw - 3)..=(40 + rw + 3) {
                let x: i32 = x;
                let t = (y - (cy - rh)) as f32 / rh as f32;
                let half = rw as f32 * t.powf(0.8);
                let d = (x - 40) as f32;
                let saw = ((x + 200) % 7 - 3).abs() as f32 * 0.9 + (hash(x / 7, cy) % 3) as f32;
                let low = cy as f32 + 3.5 - saw - (d.abs() / rw as f32) * 3.0;
                if d.abs() > half + 1.2 || y as f32 > low + 1.4 {
                    continue;
                }
                let base = if kind == 6 { 0x4f7a80 } else { 0x3f7a5a };
                let edge = d.abs() > half - 0.2 || y as f32 > low;
                let l = -d / rw as f32 * 0.6 + (0.6 - t) * 0.9 + ((hash(x / 3, y / 4) % 5) as f32 - 2.0) * 0.16;
                let c = if edge {
                    mix(base, INK, 0.62)
                } else if kind == 6 && (t < 0.42 || (l > 0.35 && !hash(x / 4, y / 3).is_multiple_of(3))) {
                    if d > 3.0 {
                        0xc8d8ec
                    } else {
                        0xf4faff
                    }
                } else if l > 0.45 {
                    ramp(base, 3)
                } else if l > -0.15 {
                    base
                } else if l > -0.6 {
                    ramp(base, 1)
                } else {
                    ramp(base, 0)
                };
                put(sprite, x, y, c);
            }
        }
    }
}

/// A leaning palm with three coconuts.
fn palm(sprite: &mut Sprite, bark: u32) {
    limb(sprite, bark, (34, 89), (38, 60), (4.6, 3.6));
    limb(sprite, bark, (38, 60), (46, 30), (3.6, 3.0));
    for i in 0..10 {
        let y = 86 - i * 6;
        let x = if y > 60 { 34 + (89 - y) * 4 / 29 } else { 38 + (60 - y) * 8 / 30 };
        rect(sprite, x - 4, y, 9, 1, ramp(bark, 0));
    }
    for (i, a) in [200f32, 168., 230., 140., 262., 18., 340., 300., 48.].into_iter().enumerate() {
        let (sn, cs) = a.to_radians().sin_cos();
        let base = if i % 2 == 0 { 0x4f9a5c } else { 0x3f8656 };
        for k in 0..34 {
            let t = k as f32 / 34.0;
            let (x, y) = (46.0 + cs * t * 33.0, 28.0 + sn * t * 17.0 + t * t * 19.0);
            let wd = ((t * 3.14).sin() * 6.0) as i32 + 1;
            for q in -wd..=wd {
                if (k + q.abs()) % 4 == 3 && q.abs() > 1 {
                    continue;
                }
                put(
                    sprite,
                    x as i32,
                    y as i32 + q,
                    if q == 0 {
                        ramp(base, 3)
                    } else if q.abs() == wd {
                        mix(base, INK, 0.55)
                    } else if q < 0 {
                        ramp(base, 3)
                    } else {
                        ramp(base, 1)
                    },
                );
            }
        }
    }
    for (x, y) in [(43, 32), (49, 33), (46, 36)] {
        blob(sprite, x, y, 3, 3, 0x8a5a40);
    }
}

/// A low crown, and long strings of leaves that hang from it nearly to the ground.
fn willow(sprite: &mut Sprite, bark: u32) {
    limb(sprite, bark, (41, 89), (38, 58), (7.0, 5.4));
    limb(sprite, bark, (38, 60), (26, 34), (4.0, 2.4));
    limb(sprite, bark, (39, 60), (53, 32), (4.0, 2.4));
    let (dark, lite) = (0x5a8248, 0xa4bc5c);
    // Strings from the back to the front. Each starts on the dome of the crown and falls.
    for row in 0..4 {
        for i in 0..13 {
            let luck = hash(i, row * 7 + 3) as i32 & 0xffff;
            let across = (i - 6) as f32 / 6.4;
            let reach = 34.0 - row as f32 * 5.0;
            let x = 40.0 + across * reach;
            let top = 14.0 + across * across * 20.0 + row as f32 * 7.0;
            let long = 38.0 - row as f32 * 5.0 - across.abs() * 4.0 + (luck % 11) as f32;
            for step in 0..long as i32 {
                let t = step as f32 / long;
                let y = top as i32 + step;
                let lean = across * 5.0 * t;
                let wide = (3.4 * (1.0 - t * t * 0.75)) as i32 + (step % 5 == 0) as i32;
                for q in -wide - 1..=wide {
                    let shade = across * 0.5 + t * 0.9 - row as f32 * 0.16 + q as f32 * 0.1;
                    let c = if q == -wide - 1 || step + 1 == long as i32 {
                        mix(dark, INK, 0.5)
                    } else if shade < 0.05 {
                        ramp(lite, 3)
                    } else if shade < 0.42 {
                        lite
                    } else if shade < 0.8 {
                        mix(dark, lite, 0.45)
                    } else {
                        dark
                    };
                    let vein = (step + q.abs() * 2 + luck) % 6 == 0;
                    put(sprite, (x + lean) as i32 + q, y, if vein { ramp(c, 1) } else { c });
                }
            }
        }
    }
    // The dome that they hang from.
    for y in 4..34i32 {
        for x in 8..72i32 {
            let (u, v) = ((x - 40) as f32 / 30.0, (y - 27) as f32 / 21.0);
            let leaf = hash((x + y / 2) / 4, y / 3);
            let d = (u * u + v * v).sqrt() + (leaf % 7) as f32 * 0.03;
            if d > 1.0 || v > 0.1 + (leaf % 4) as f32 * 0.07 {
                continue;
            }
            let l = -u * 0.5 - v * 0.8 + ((leaf >> 4) % 5) as f32 * 0.1;
            let c = if d > 0.93 {
                mix(dark, INK, 0.5)
            } else if l > 0.85 {
                ramp(lite, 3)
            } else if l > 0.3 {
                lite
            } else {
                mix(dark, lite, 0.45)
            };
            put(sprite, x, y, c);
        }
    }
}

/// Tall and pale on fins of root, with a flat top, and creepers in flower hanging out of it.
fn kapok(sprite: &mut Sprite, bark: u32) {
    for (foot, top) in [(24, 36), (57, 44)] {
        limb(sprite, bark, (foot, 90), (top, 66), (2.2, 4.4));
    }
    limb(sprite, bark, (40, 90), (40, 40), (7.6, 5.2));
    limb(sprite, bark, (39, 56), (18, 36), (3.4, 2.2));
    limb(sprite, bark, (41, 54), (62, 34), (3.4, 2.2));
    let shades = (0x1f6f56, 0x4aa65a);
    let clumps = [
        (17, 36, 15, 10),
        (63, 35, 15, 10),
        (40, 38, 20, 9),
        (26, 22, 19, 12),
        (55, 21, 19, 12),
        (40, 14, 22, 11),
    ];
    for (i, &clump) in clumps.iter().enumerate() {
        leaves(sprite, i, clump, shades);
    }
    // Creepers, each with a flower at the end of it.
    for (i, (x, top, long)) in [(12, 40, 22), (22, 44, 13), (57, 43, 17), (67, 40, 24)].into_iter().enumerate() {
        for step in 0..long {
            let sway = (step as f32 * 0.35 + i as f32).sin() as i32;
            rect(sprite, x + sway - 1, top + step, 3, 1, mix(shades.0, INK, 0.45));
            put(sprite, x + sway, top + step, if step % 5 < 2 { shades.1 } else { shades.0 });
        }
        blob(sprite, x, top + long, 3, 3, [0xff7ab0, 0xffb04a][i % 2]);
        put(sprite, x, top + long, 0xfff2a0);
    }
}

/// No trunk to speak of, only leaves the size of doors, all from one foot.
fn banana(sprite: &mut Sprite, stalk: u32) {
    limb(sprite, stalk, (40, 89), (40, 58), (5.6, 4.2));
    // From the back to the front: which way each leaf goes, how long it is, and how far it droops.
    for (i, (angle, long, droop)) in [
        (-98f32, 50f32, 0f32),
        (-128., 46., 10.),
        (-54., 46., 10.),
        (-154., 42., 24.),
        (-26., 42., 24.),
        (-112., 34., 4.),
        (-70., 34., 6.),
    ]
    .into_iter()
    .enumerate()
    {
        paddle(
            sprite,
            (40.0, 60.0 - (i / 5) as f32 * 4.0),
            (angle.to_radians(), long, droop),
            [0x2f8a58, 0x3f9c56, 0x58b85c][i % 3],
        );
    }
}

/// One leaf of it, with a pale rib and torn edges. Given: its foot, then its angle, length and droop, and its colour.
fn paddle(sprite: &mut Sprite, (x, y): (f32, f32), (angle, long, droop): (f32, f32, f32), leaf: u32) {
    let (s, c) = angle.sin_cos();
    let half = |t: f32| 8.6 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.55) + 0.4;
    // First all of it a little larger in ink, then the leaf.
    for ink in [true, false] {
        for step in 0..=(long * 2.0) as i32 {
            let t = step as f32 / (long * 2.0);
            let (cx, cy) = (x + c * long * t, y + s * long * t + droop * t * t);
            let wide = half(t) + if ink { 1.4 } else { 0.0 };
            for across in (-wide * 2.0) as i32..=(wide * 2.0) as i32 {
                let k = across as f32 / 2.0;
                let (px, py) = ((cx - s * k).round() as i32, (cy + c * k).round() as i32);
                let torn = (step / 2) % 9 == 0 && k.abs() > wide * 0.45;
                let shade = if ink {
                    mix(leaf, INK, 0.6)
                } else if k.abs() < 0.8 {
                    0xcdeb8c
                } else if torn {
                    ramp(leaf, 0)
                } else if (k * c.signum() < 0.0) == (s < 0.2) {
                    if (step / 2 + k.abs() as i32) % 4 == 0 {
                        leaf
                    } else {
                        ramp(leaf, 3)
                    }
                } else if (step / 2 + k.abs() as i32) % 4 == 0 {
                    ramp(leaf, 1)
                } else {
                    leaf
                };
                put(sprite, px, py, shade);
            }
        }
    }
}

/// A tall cactus with its arms up, and a flower on top of each.
fn cactus(sprite: &mut Sprite, skin: u32) {
    // The far arm, the trunk, and the near arm: elbow first, then up.
    let arms = [((40, 62), (18, 58), (17, 32), 5.6), ((40, 70), (63, 66), (64, 44), 6.0)];
    for (from, elbow, tip, r) in arms {
        rib(sprite, skin, from, elbow, r);
        rib(sprite, skin, elbow, tip, r);
    }
    rib(sprite, skin, (40, 88), (40, 16), 9.4);
    for (x, y) in [(17, 27), (40, 7), (64, 38)] {
        for (dx, dy) in [(-5, 0), (5, 0), (-3, -4), (3, -4), (0, -5)] {
            blob(sprite, x + dx, y + dy + 1, 3, 2, 0xff7a98);
        }
        blob(sprite, x, y, 2, 2, 0xffe08a);
    }
}

/// A thick green limb with rounded ends, folds down its length, and thorns.
fn rib(sprite: &mut Sprite, skin: u32, (x0, y0): (i32, i32), (x1, y1): (i32, i32), r: f32) {
    let n = (y0 - y1).abs().max((x1 - x0).abs()).max(1);
    let reach = r as i32 + 2;
    for ink in [true, false] {
        let r = if ink { r + 1.5 } else { r };
        for i in 0..=n {
            let (cx, cy) = (x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n);
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    if ((dx * dx + dy * dy) as f32) > r * r {
                        continue;
                    }
                    let side = dx as f32 / r;
                    let fold = (dx + 40) % 5 == 0;
                    let shade = if ink {
                        mix(skin, INK, 0.62)
                    } else if fold {
                        ramp(skin, 1)
                    } else if side < -0.4 {
                        ramp(skin, 3)
                    } else if side > 0.45 {
                        ramp(skin, 1)
                    } else {
                        skin
                    };
                    let thorn = !ink && fold && (cy + dy) % 7 == 0;
                    put(sprite, cx + dx, cy + dy, if thorn { 0xf4ecc8 } else { shade });
                }
            }
        }
    }
}

/// Crooked, and as flat on top as a table: there's shade under it.
fn thorn(sprite: &mut Sprite, bark: u32) {
    limb(sprite, bark, (42, 89), (37, 66), (5.0, 3.8));
    limb(sprite, bark, (37, 66), (43, 44), (3.8, 3.0));
    limb(sprite, bark, (38, 64), (20, 42), (2.8, 1.8));
    limb(sprite, bark, (42, 54), (62, 38), (2.6, 1.6));
    limb(sprite, bark, (43, 46), (40, 32), (2.6, 1.6));
    let shades = (0x6a8250, 0xa8b064);
    for (i, clump) in
        [(18, 39, 16, 6), (62, 36, 16, 6), (40, 38, 18, 6), (28, 31, 18, 7), (53, 29, 18, 7), (40, 25, 17, 6)]
            .into_iter()
            .enumerate()
    {
        leaves(sprite, i, clump, shades);
    }
}

/// Branches and a few last leaves.
fn bare(sprite: &mut Sprite, bark: u32) {
    limb(sprite, bark, (40, 89), (38, 58), (6.0, 4.4));
    limb(sprite, bark, (38, 58), (44, 34), (4.4, 2.8));
    limb(sprite, bark, (44, 34), (40, 12), (2.8, 1.0));
    limb(sprite, bark, (38, 60), (20, 40), (3.2, 2.0));
    limb(sprite, bark, (20, 40), (16, 22), (2.0, 0.8));
    limb(sprite, bark, (22, 42), (8, 36), (1.6, 0.7));
    limb(sprite, bark, (43, 44), (60, 32), (2.8, 1.6));
    limb(sprite, bark, (60, 32), (66, 16), (1.6, 0.7));
    limb(sprite, bark, (56, 35), (72, 32), (1.4, 0.7));
    limb(sprite, bark, (43, 28), (54, 14), (1.8, 0.7));
    limb(sprite, bark, (30, 50), (28, 32), (1.6, 0.7));
    for (x, y) in [(16, 22), (8, 36), (66, 16), (72, 32), (54, 14), (40, 12), (28, 32)] {
        for i in 0..4 {
            let h = hash(x + i, y);
            blob(sprite, x + (h % 7) as i32 - 3, y + (h >> 4) as i32 % 6 - 2, 2, 1, 0x8a9a6a);
        }
    }
}

/// A round crown of leaf clumps, for some kinds with fruit or little moons in it.
fn leafy(sprite: &mut Sprite, kind: usize) {
    limb(sprite, BARK[kind], (40, 89), (40, 62), (6.4, 4.8));
    limb(sprite, BARK[kind], (33, 90), (38, 82), (2.4, 3.4));
    limb(sprite, BARK[kind], (48, 90), (43, 82), (2.4, 3.4));
    limb(sprite, BARK[kind], (40, 66), (27, 50), (3.0, 2.0));
    limb(sprite, BARK[kind], (41, 64), (55, 50), (3.0, 2.0));
    let (dark, lite) = match kind {
        0 => (0x3f8656, 0x5fa85e),
        1 => (0x4f9050, 0x7aba5c),
        5 => (0x4a9050, 0x86c45a),
        _ => (0x5a5aa0, 0xa898e0),
    };
    // Clumps back to front, each a ragged mass of leaves lit from the upper left.
    let clumps = [
        (22, 52, 17, 14),
        (59, 52, 17, 14),
        (40, 57, 17, 12),
        (15, 38, 13, 13),
        (65, 38, 13, 13),
        (28, 26, 17, 16),
        (53, 25, 17, 15),
        (40, 15, 15, 13),
        (40, 38, 21, 17),
    ];
    for (i, &clump) in clumps.iter().enumerate() {
        leaves(sprite, i, clump, (dark, lite));
    }
    let bits: &[u32] = match kind {
        5 => &[0xe0504a, 0xf0b040],
        7 => &[0xfff0a0, 0xd8d0ff],
        _ => &[],
    };
    if !bits.is_empty() {
        for i in 0..13 {
            let a = hash(i, 77);
            let (x, y) = (12 + (a % 56) as i32, 10 + (a >> 8) as i32 % 50);
            if sprite.px[(y * SIZE.0 + x) as usize] != 0 {
                blob(sprite, x, y, 2, 2, bits[i as usize % bits.len()]);
            }
        }
    }
}

/// A ragged mass of leaves, lit from the upper left. Given: a number to vary it, its middle and half its size, and its shades.
fn leaves(sprite: &mut Sprite, i: usize, (cx, cy, rx, ry): (i32, i32, i32, i32), (dark, lite): (u32, u32)) {
    let (w, h) = SIZE;
    for y in cy - ry - 4..=cy + ry + 4 {
        for x in cx - rx - 4..=cx + rx + 4 {
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            let (u, v) = ((x - cx) as f32 / rx as f32, (y - cy) as f32 / ry as f32);
            // Leaf-sized cells push the outline in and out.
            let leaf = hash((x + y / 3) / 4 + i as i32 * 31, (y + x / 5) / 3);
            let d = (u * u + v * v).sqrt() + ((leaf % 9) as f32 - 4.0) * 0.022;
            if d > 1.1 {
                continue;
            }
            let at = (y * w + x) as usize;
            if d > 1.0 {
                if sprite.px[at] == 0 || v > 0.1 {
                    put(sprite, x, y, mix(dark, INK, 0.58));
                }
                continue;
            }
            let l = -u * 0.55 - v * 0.8 + ((leaf >> 4) % 7) as f32 * 0.11 - 0.33;
            let vein = (x + y * 2 + leaf as i32 % 3) % 9 == 0;
            let c = if l > 0.72 {
                ramp(lite, 3)
            } else if l > 0.34 {
                lite
            } else if l > -0.08 {
                mix(dark, lite, 0.4)
            } else if l > -0.5 {
                dark
            } else {
                ramp(dark, 1)
            };
            put(sprite, x, y, if vein && l > -0.3 { ramp(c, 1) } else { c });
        }
    }
}
