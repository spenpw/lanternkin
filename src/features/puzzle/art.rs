//! What puzzle rooms look like: pieces drawn at 32 real pixels per tile, lit from the upper left like everything else.
use crate::engine::gfx::*;
use crate::features::puzzle::{Emblem, Live, Piece::*, Ray};
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{blob, block, cloud, hash, put, rect, P};
use std::sync::OnceLock;

/// Something that stands up and has to be drawn in depth order.
#[derive(Clone, Copy)]
pub(crate) enum Thing {
    Part(usize),
    Ball(usize),
    Rolling,
}

const BRONZE: u32 = 0xb87f45;
const STONE: u32 = 0xa79cb4;
pub(crate) const MARK: [u32; 4] = [0xffc14d, 0xe8584f, 0x5fb0f0, 0x7fd070];

struct Art {
    plate: [Sprite; 2],
    hole: Sprite,
    plug: Sprite,
    slot: Sprite,
    gate: [[Sprite; 2]; 4],
    mirror: Vec<Sprite>,
    lever: Vec<Sprite>,
    wheel: Sprite,
    lens: [Sprite; 4],
    prism: Sprite,
    crystal: [Sprite; 2],
    bowl: Vec<Sprite>,
    bell: Sprite,
    tablet: Sprite,
    chest: [Sprite; 2],
}

fn art() -> &'static Art {
    static A: OnceLock<Art> = OnceLock::new();
    A.get_or_init(|| {
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        use S::*;
        Art {
            plate: [plate(false), plate(true)],
            hole: hole(),
            plug: plug(),
            slot: slot(),
            gate: std::array::from_fn(|m| [gate(m, false), gate(m, true)]),
            mirror: (0..9).map(mirror).collect(),
            lever: (0..5)
                .map(|f| {
                    let x = 5.0 + f as f32 * 2.5;
                    paint(
                        20,
                        &[STONE, 0x5a4e6c, BRONZE, 0xe8584f],
                        &[
                            E(10., 15.5, 7.6, 3.6, 0., 0),
                            M(10., 14.4, 5., 1.1, 0., 1),
                            L(10., 14.2, 1.2, x, 5.4, 0.9, 2),
                            E(x, 4.4, 2.1, 2.1, 0., 3),
                        ],
                    )
                })
                .collect(),
            wheel: wheel(),
            lens: std::array::from_fn(|d| {
                let base = [
                    E(11., 19.5, 5.2, 2., 0., 1),
                    L(11., 18.5, 1.6, 11., 15.5, 1.6, 1),
                    E(11., 10., 5.6, 5.8, 0., 0),
                    E(11., 3.6, 2.4, 1.4, 0., 1),
                ];
                let (x, y) = [(11., 7.4), (11., 11.6), (6.6, 10.), (15.4, 10.)][d];
                let (rx, ry) = if d < 2 { (3.6, 2.8) } else { (2.6, 3.8) };
                let mut v = base.to_vec();
                v.extend([E(x, y, rx, ry, 0., 2), M(x, y, rx * 0.6, ry * 0.6, 0., 3)]);
                paint(22, &[BRONZE, 0x7a5040, 0xffd86a, 0xfffbe0], &v)
            }),
            prism: paint(
                22,
                &[0x7a708c, 0xbfe4f4, 0xf4fcff, 0xf6a5c0, 0xa8f0c0],
                &[
                    E(11., 18.5, 6., 2.4, 0., 0),
                    P(&[(3.6, 16.6), (11., 2.6), (18.4, 16.6)], 1),
                    P(&[(6.6, 14.8), (11., 6.6), (11., 14.8)], 2),
                    M(13.6, 12.6, 1., 2.4, -28., 3),
                    M(15., 14., 0.7, 1.6, -28., 4),
                ],
            ),
            crystal: [false, true].map(|on| {
                let (a, b) = if on { (0xffd86a, 0xfffbe0) } else { (0x6f6a9a, 0x9a96c4) };
                paint(
                    24,
                    &[BRONZE, a, b, 0x7a5040],
                    &[
                        E(12., 21., 5.4, 2., 0., 3),
                        P(&[(7., 13.), (12., 1.6), (17., 13.), (14.6, 19.5), (9.4, 19.5)], 1),
                        P(&[(9., 13.), (12., 4.4), (12., 18.4), (10.4, 18.4)], 2),
                        P(&[(6., 17.), (12., 20.), (18., 17.), (16., 21.8), (8., 21.8)], 0),
                    ],
                )
            }),
            bowl: [
                Emblem::Sun,
                Emblem::Kettle,
                Emblem::Moon,
                Emblem::Wave,
                Emblem::Leaf,
                Emblem::Brick,
                Emblem::Candle,
            ]
            .iter()
            .map(|e| {
                let mut s = paint(
                    24,
                    &[STONE, 0x5a4e6c, 0x3a2f48],
                    &[
                        L(12., 21.4, 3.8, 12., 17., 2.6, 0),
                        E(12., 13.4, 9.6, 6.6, 0., 0),
                        E(12., 9.4, 10., 2.9, 0., 0),
                        M(12., 9.2, 7.8, 1.7, 0., 2),
                    ],
                );
                emblem(&mut s, 24, 30, *e);
                s
            })
            .collect(),
            bell: paint(
                24,
                &[0x7a5040, BRONZE, 0xffd86a, 0x4a3040],
                &[
                    L(4., 21.5, 1.3, 4., 4.5, 1.2, 0),
                    L(20., 21.5, 1.3, 20., 4.5, 1.2, 0),
                    L(2.6, 4., 1.4, 21.4, 4., 1.4, 0),
                    L(12., 5., 0.8, 12., 7., 0.8, 3),
                    E(12., 17.6, 1.5, 1.5, 0., 3),
                    L(12., 9., 2.8, 12., 13.4, 4., 1),
                    L(6.9, 15.8, 1.1, 17.1, 15.8, 1.1, 1),
                    M(12., 12.6, 5., 0.5, 0., 2),
                    M(10., 10.6, 0.8, 2.4, 10., 2),
                ],
            ),
            tablet: tablet(),
            chest: [chest(false), chest(true)],
        }
    })
}

/// A mirror in one of its nine positions, and a lens-lamp shining one way, for puzzles built elsewhere.
pub(crate) fn glass(f: usize) -> &'static Sprite {
    &art().mirror[f]
}

pub(crate) fn lens(d: u8) -> &'static Sprite {
    &art().lens[d as usize]
}

fn blank(w: i32, h: i32) -> Sprite {
    Sprite { w, h, px: vec![0; (w * h) as usize] }
}

/// A round bronze plate set in the flags; it sinks and glows under a boulder.
pub(super) fn plate(down: bool) -> Sprite {
    let mut s = blank(P, P);
    for y in 0..P {
        for x in 0..P {
            let (u, v) = (x as f32 - 15.5, y as f32 - 15.5);
            let r = (u * u + v * v).sqrt();
            let c = if r > 14.6 {
                continue;
            } else if r > 13.6 {
                0x4f4668
            } else if r > 10.4 {
                let c = if down { 0x9a6a3c } else { BRONZE };
                if (u + v < 0.0) != down {
                    ramp(c, 3)
                } else {
                    ramp(c, 1)
                }
            } else if r > 9.6 {
                0x5a3a30
            } else if down {
                if r < 4.0 {
                    0xfff0b0
                } else {
                    0xe8a850
                }
            } else if r < 4.6 && r > 3.2 {
                0xd8a860
            } else if u + v < -7.0 {
                0x9a7048
            } else {
                0x86603f
            };
            put(&mut s, x, y, c);
        }
    }
    for (dx, dy) in [(0, -12), (0, 12), (-12, 0), (12, 0)] {
        rect(&mut s, 15 + dx, 15 + dy, 2, 2, if down { 0xffe08a } else { 0x5a3a30 });
    }
    s
}

pub(super) fn hole() -> Sprite {
    let mut s = blank(P, P);
    for y in 0..P {
        for x in 0..P {
            let (u, v) = ((x as f32 - 15.5) / 15.4, (y as f32 - 15.5) / 15.0);
            let r = (u.powi(4) + v.powi(4)).powf(0.25) + cloud(x, y, 7) * 0.09;
            if r > 1.03 {
                continue;
            }
            // The far wall of the shaft catches a little light before it falls away.
            let wall = y as f32 / 32.0;
            put(
                &mut s,
                x,
                y,
                if r > 0.97 {
                    0x3f3658
                } else if r > 0.88 {
                    if v < 0.0 {
                        0x6a6080
                    } else {
                        0xb0a8c0
                    }
                } else if wall < 0.52 {
                    mix(
                        if (x + (y / 6) * 7) % 13 == 0 || y % 6 == 0 { 0x342b4c } else { 0x4a4066 },
                        0x0f0a20,
                        wall * 1.8,
                    )
                } else {
                    0x0f0a20
                },
            );
        }
    }
    s
}

/// A pit once a boulder has filled it: its back lies level with the floor.
fn plug() -> Sprite {
    let mut s = hole();
    for y in 0..P {
        for x in 0..P {
            let (u, v) = ((x as f32 - 15.5) / 13.6, (y as f32 - 15.5) / 13.4);
            let r = (u.powi(4) + v.powi(4)).powf(0.25);
            if r > 1.0 {
                continue;
            }
            let g = cloud(x + 40, y, 11);
            put(
                &mut s,
                x,
                y,
                if r > 0.93 {
                    0x4a4060
                } else if u + v < -1.05 {
                    0xb4aabf
                } else if u + v > 1.15 {
                    0x7c7290
                } else if g > 0.72 {
                    0x8b8199
                } else {
                    0x9a90a8
                },
            );
        }
    }
    for (x, y) in [
        (9, 13),
        (10, 13),
        (11, 14),
        (12, 14),
        (13, 15),
        (14, 16),
        (14, 17),
        (15, 18),
        (20, 9),
        (21, 10),
        (21, 11),
        (22, 12),
    ] {
        put(&mut s, x, y, 0x5d5476);
        put(&mut s, x, y + 1, 0xb4aabf);
    }
    s
}

/// The sill a gate rises from.
fn slot() -> Sprite {
    let mut s = blank(P, P);
    rect(&mut s, 0, 20, P, 9, 0x4f4668);
    rect(&mut s, 0, 21, P, 7, 0x766d8c);
    rect(&mut s, 0, 21, P, 1, 0xa8a0ba);
    for i in 0..5 {
        rect(&mut s, 3 + i * 6, 23, 3, 3, 0x1f1838);
        rect(&mut s, 3 + i * 6, 26, 3, 1, 0x9a92ac);
    }
    s
}

/// Iron bars with the gate's mark in the middle, seen from the front or end-on in a side passage.
pub(super) fn gate(m: usize, side: bool) -> Sprite {
    let mut s = blank(P, 50);
    let bar = |s: &mut Sprite, x: i32, y: i32, h: i32| {
        rect(s, x - 1, y + 1, 5, h, INK);
        rect(s, x, y, 3, h, 0x5f6684);
        rect(s, x, y, 1, h, 0x9aa4c4);
        rect(s, x + 2, y, 1, h, 0x414664);
        for k in 0..4 {
            rect(s, x + 1 - k / 2, y - 4 + k, 1 + k / 2 * 2, 1, if k < 2 { 0xffd98a } else { BRONZE });
        }
    };
    if side {
        // Two ranks of bars tied by a rail that runs away from us.
        for i in 0..5 {
            for x in [9, 20] {
                bar(&mut s, x, 5 + i * 8, 13);
            }
        }
        for x in [8, 19] {
            rect(&mut s, x, 20, 5, 5, BRONZE);
            rect(&mut s, x, 36, 5, 5, BRONZE);
        }
    } else {
        for i in 0..5 {
            bar(&mut s, 3 + i * 6, 8, 36);
        }
        for y in [13, 36] {
            rect(&mut s, 0, y - 1, P, 6, INK);
            rect(&mut s, 0, y, P, 4, 0x5f6684);
            rect(&mut s, 0, y, P, 1, 0x9aa4c4);
            for i in 0..5 {
                rect(&mut s, 4 + i * 6, y + 1, 1, 2, 0xd8a860);
            }
        }
    }
    let (cx, cy) = (16, 25);
    for y in -10..=10 {
        for x in -10..=10 {
            let d = x * x + y * y;
            if d <= 104 {
                put(
                    &mut s,
                    cx + x,
                    cy + y,
                    if d > 84 {
                        INK
                    } else if d > 56 {
                        if x + y < 0 {
                            0xe0ac68
                        } else {
                            0x8f5f38
                        }
                    } else {
                        0x352c4c
                    },
                );
            }
        }
    }
    mark(&mut s, cx, cy, m);
    s
}

/// The four gate marks differ in shape as well as colour.
pub(crate) fn mark(sprite: &mut Sprite, cx: i32, cy: i32, m: usize) {
    let c = MARK[m];
    for y in -6i32..=6 {
        for x in -6i32..=6 {
            let on = match m {
                0 => {
                    (x.abs() <= 3 && (-2..=4).contains(&y))
                        || (x.abs() <= 1 && (-5..=-4).contains(&y))
                        || (x.abs() <= 4 && y == -3)
                        || (x.abs() <= 4 && y == 5)
                }
                1 => (8..=26).contains(&(x * x + y * y)),
                2 => x.abs() + y.abs() <= 5,
                _ => (-4..=4).contains(&y) && x.abs() * 2 <= y + 5,
            };
            if on {
                put(
                    sprite,
                    cx + x,
                    cy + y,
                    if m == 0 && x.abs() <= 1 && (-1..=3).contains(&y) {
                        0xfffbe0
                    } else if x + y < -2 {
                        ramp(c, 3)
                    } else {
                        c
                    },
                );
            }
        }
    }
}

/// A tall glass on a turntable, in nine steps from '\' (0) to '/' (8).
pub(super) fn mirror(f: i32) -> Sprite {
    let mut s = blank(P, 48);
    blob(&mut s, 16, 36, 14, 8, 0x6a6080);
    blob(&mut s, 16, 34, 13, 7, STONE);
    blob(&mut s, 16, 34, 9, 4, 0x8a8098);
    for a in 0..8 {
        let q = a as f32 * 0.785 + f as f32 * 0.1;
        put(&mut s, 16 + (q.cos() * 11.0) as i32, 34 + (q.sin() * 5.5) as i32, 0x5a4e6c);
    }
    let slope = (f - 4) as f32 / 4.0 * 0.62;
    for x in 2..30 {
        let base = 34 - ((x as f32 - 15.5) * slope).round() as i32;
        let (l, r) = (x - 2, 29 - x);
        for k in 0..26 {
            let c = if l == 0 || r == 0 || k == 0 || k == 25 {
                INK
            } else if l < 3 || r < 3 || !(3..=22).contains(&k) {
                if k > 22 || l < 3 {
                    0xe0ac68
                } else {
                    0x8f5f38
                }
            } else {
                let g = (x + k) % 28;
                if (6..10).contains(&g) || g == 12 {
                    0xf4fcff
                } else if k > 13 {
                    0xa8d4ec
                } else {
                    0x7fb4d8
                }
            };
            put(&mut s, x, base - k, c);
        }
    }
    s
}

pub(super) fn wheel() -> Sprite {
    let mut s = blank(P + 8, 48);
    block(&mut s, 12, 34, 16, 10, 0x8a8098);
    rect(&mut s, 17, 22, 6, 13, INK);
    rect(&mut s, 18, 22, 4, 13, 0x7a5040);
    s
}

fn tablet() -> Sprite {
    let mut s = blank(P, 44);
    for y in 2..42 {
        for x in 3..29i32 {
            let top = (x - 16).abs() > y + 4 || (15..18).contains(&x) && y < 2;
            if top {
                continue;
            }
            let edge = x == 3 || x == 28 || y == 41 || y == 2 || (x - 16).abs() > y + 3;
            let g = cloud(x, y + 9, 9);
            put(
                &mut s,
                x,
                y,
                if edge {
                    INK
                } else if x < 6 || y < 5 {
                    ramp(STONE, 3)
                } else if x > 25 || y > 38 {
                    ramp(STONE, 1)
                } else if g > 0.74 {
                    0x958aa4
                } else {
                    STONE
                },
            );
        }
    }
    mark(&mut s, 16, 11, 0);
    for (r, y) in [20, 25, 30].into_iter().enumerate() {
        let mut x = 8;
        while x < 23 {
            let w = 2 + (hash(x, r as i32) % 4) as i32;
            rect(&mut s, x, y, w.min(24 - x), 2, 0x5a4e6c);
            rect(&mut s, x, y + 2, w.min(24 - x), 1, 0xc8bed2);
            x += w + 2;
        }
    }
    for (x, y) in [(5, 39), (9, 40), (24, 40), (27, 38)] {
        blob(&mut s, x, y, 3, 2, 0x5f8a62);
    }
    s
}

pub(super) fn chest(open: bool) -> Sprite {
    let mut s = blank(P, 40);
    block(&mut s, 3, 20, 26, 17, 0x8a5a3c);
    for k in [9, 21] {
        rect(&mut s, k, 21, 3, 15, BRONZE);
        rect(&mut s, k, 21, 1, 15, 0xe0ac68);
    }
    if open {
        block(&mut s, 3, 6, 26, 11, 0x744a34);
        rect(&mut s, 4, 16, 24, 6, INK);
        rect(&mut s, 6, 17, 20, 4, 0x3a2434);
        put(&mut s, 13, 18, 0xf6a5c0);
        put(&mut s, 14, 18, 0xf6a5c0);
        put(&mut s, 13, 19, 0xf0a030);
        put(&mut s, 15, 19, 0x67b066);
        put(&mut s, 16, 19, 0x67b066);
    } else {
        block(&mut s, 2, 11, 28, 12, 0x9c6844);
        rect(&mut s, 4, 13, 24, 1, 0xd09a6a);
        for k in [9, 21] {
            rect(&mut s, k, 12, 3, 10, BRONZE);
            rect(&mut s, k, 12, 1, 10, 0xe0ac68);
        }
        block(&mut s, 12, 18, 8, 9, 0xf2c06a);
        rect(&mut s, 15, 21, 2, 3, INK);
    }
    s
}

/// Small carved signs, eleven pixels across.
pub(super) fn emblem(sprite: &mut Sprite, cx: i32, cy: i32, e: Emblem) {
    let pic: [&str; 9] = match e {
        Emblem::Sun => [
            "..........#",
            ".....#.....",
            ".#...#...#.",
            "..#.....#..",
            "....###....",
            "...#####...",
            "##.#####.##",
            "...........",
            "###########",
        ],
        Emblem::Kettle => [
            "....###....",
            "...#...#...",
            "..#.....#..",
            "...#####..#",
            "#.########.",
            ".#########.",
            "..#######..",
            "...#####...",
            "..#.....#..",
        ],
        Emblem::Moon => [
            "....####...",
            "...###.....",
            "..###......",
            "..###....#.",
            "..###...###",
            "..####...#.",
            "...####..#.",
            "....######.",
            "......##...",
        ],
        Emblem::Wave => [
            "...####....",
            "..##..##...",
            ".##....#...",
            ".##...##..#",
            ".###....###",
            "..#######..",
            "...........",
            "###..###..#",
            "..###..###.",
        ],
        Emblem::Leaf => [
            "........##.",
            ".....####..",
            "...######..",
            "..###.###..",
            "..##.####..",
            "..#.####...",
            "..#.##.....",
            ".#.........",
            "#..........",
        ],
        Emblem::Brick => [
            "####.######",
            "####.######",
            "...........",
            "##.######.#",
            "##.######.#",
            "...........",
            "#####.#####",
            "#####.#####",
            "...........",
        ],
        Emblem::Candle => [
            ".....#.....",
            "....##.....",
            "....###....",
            ".....#.....",
            "...#####...",
            "...#.###...",
            "...#.###...",
            "...#####...",
            ".#########.",
        ],
    };
    let sun = matches!(e, Emblem::Sun);
    for (y, r) in pic.iter().enumerate() {
        for (x, b) in r.bytes().enumerate() {
            if b == b'#' && !(sun && y == 0) {
                put(sprite, cx - 5 + x as i32, cy - 4 + y as i32, 0x443858);
                put(
                    sprite,
                    cx - 5 + x as i32,
                    cy - 3 + y as i32,
                    if r_at(&pic, x, y + 1) { 0x443858 } else { 0xcfc6d8 },
                );
            }
        }
    }
}

fn r_at(p: &[&str; 9], x: usize, y: usize) -> bool {
    p.get(y).is_some_and(|r| r.as_bytes()[x] == b'#')
}

/// How a boulder lies after rolling part of a tile. Rolling right brings its left side up and over.
pub(crate) fn rolled(m: [[f32; 3]; 3], d: u8, part: f32) -> [[f32; 3]; 3] {
    let (dx, dy) = delta(d);
    let (s, c) = ((part * P as f32 / BALL) * (dx + dy) as f32).sin_cos();
    let r = if dx != 0 {
        [[c, 0., s], [0., 1., 0.], [-s, 0., c]]
    } else {
        [[1., 0., 0.], [0., c, s], [0., -s, c]]
    };
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| r[i][k] * m[k][j]).sum()))
}

const BALL: f32 = 14.5;
/// A boulder is a real little globe, so its cracks and its moss turn as it rolls.
pub(crate) fn ball(cv: &mut Canvas, cx: i32, cy: i32, size: f32, dim: f32, m: &[[f32; 3]; 3]) {
    let b = BALL * size;
    for y in -(b as i32) - 1..=b as i32 + 1 {
        for x in -(b as i32) - 1..=b as i32 + 1 {
            let (u, v) = (x as f32 / b, y as f32 / b);
            let d = u * u + v * v;
            if d > 1.0 {
                if ((b + 1.4) / b).powi(2) >= d {
                    cv.dot(cx + x, cy + y, INK);
                }
                continue;
            }
            let w = (1.0 - d).sqrt();
            let q: [f32; 3] = std::array::from_fn(|j| m[0][j] * u + m[1][j] * v + m[2][j] * w);
            let light = -0.5 * u - 0.62 * v + 0.6 * w;
            let vein = cloud((q[0] * 21.0 + q[2] * 9.0) as i32 + 300, (q[1] * 21.0 - q[2] * 13.0) as i32 + 300, 8);
            let crack = cloud(
                (q[1] * 18.0 + q[2] * 11.0) as i32 + 700,
                (q[0] * 18.0 - q[1] * 9.0 + q[2] * 6.0) as i32 + 500,
                13,
            );
            let moss = q[0] * 0.55 - q[1] * 0.6 + q[2] * 0.58 + (vein - 0.5) * 0.5 > 0.86;
            let base = if moss {
                if vein > 0.5 {
                    0x7f9a6c
                } else {
                    0x6c8860
                }
            } else if (0.47..0.53).contains(&crack) {
                0x6a5e80
            } else if vein > 0.74 {
                0x857a94
            } else if vein < 0.2 {
                0xb8aec0
            } else {
                0xa094ac
            };
            let c = ramp(
                base,
                if light > 0.86 {
                    4
                } else if light > 0.58 {
                    3
                } else if light > 0.05 {
                    2
                } else if light > -0.32 {
                    1
                } else {
                    0
                },
            );
            cv.dot(cx + x, cy + y, if dim > 0.0 { mix(c, 0x0f0a20, dim) } else { c });
        }
    }
}

pub(crate) fn flame(cv: &mut Canvas, x: i32, y: i32, size: i32, c: u32, t: i32) {
    for i in -size..=size {
        let k = 1.0 - (i as f32 / size as f32).powi(2);
        let h = (k * size as f32 * 2.3 * (0.75 + 0.35 * cloud(i * 5 + 90, t * 3, 14))) as i32 + 1;
        let sway = ((t as f32 * 0.11).sin() * 2.0) as i32;
        for j in 0..h {
            let q = j as f32 / h as f32;
            cv.dot(
                x + i + (sway as f32 * q) as i32,
                y - j,
                if q < 0.4 && i.abs() < size / 2 {
                    0xfffbe0
                } else if q < 0.7 {
                    mix(c, 0xfff0b0, 0.45)
                } else {
                    c
                },
            );
        }
    }
}

fn glow_of(e: Emblem) -> u32 {
    match e {
        Emblem::Sun | Emblem::Candle => 0xffc14d,
        Emblem::Kettle | Emblem::Brick => 0xff8a3d,
        Emblem::Moon => 0xa9b8ff,
        Emblem::Wave => 0x6fc8f8,
        Emblem::Leaf => 0x8fe07a,
    }
}

impl Live {
    /// Plates, holes and sills lie under everyone's feet. The canvas origin is the map's corner.
    pub(crate) fn draw_floor(&self, cv: &mut Canvas) {
        if self.parts.is_empty() {
            return;
        }
        let a = art();
        let org = cv.org;
        for (i, &(x, y, p)) in self.parts.iter().enumerate() {
            cv.org = (org.0 + x * P, org.1 + y * P);
            if cv.org.0 < -P || cv.org.1 < -P || cv.org.0 > PW || cv.org.1 > PH {
                continue;
            }
            match p {
                Plate => cv.blit(&a.plate[(self.ease[i] > 2) as usize], 0, 0, false),
                Pit if self.ease[i] >= 10 => cv.blit(&a.plug, 0, 0, false),
                Pit => {
                    cv.blit(&a.hole, 0, 0, false);
                    // A boulder settling in, sinking out of the light.
                    if self.ease[i] > 0 {
                        let k = self.ease[i] as f32 / 10.0;
                        ball(
                            cv,
                            16,
                            15 + self.ease[i] / 3,
                            1.0 - k * 0.12,
                            0.25 * k,
                            &[[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                        );
                    }
                }
                Gate(..) => cv.blit(&a.slot, 0, 0, false),
                _ => {}
            }
        }
        cv.org = org;
    }

    /// Depth, position in real pixels and kind of everything that stands up. `k` runs to 48 as the player walks a tile.
    pub(crate) fn standing(&self, k: i32) -> Vec<(i32, i32, i32, Thing)> {
        let mut v: Vec<_> = self
            .parts
            .iter()
            .enumerate()
            .filter(|(i, p)| !matches!(p.2, Boulder | Plate | Pit) && !matches!(p.2, Friend(..) if self.gone(*i)))
            .map(|(i, p)| (p.1 * P, p.0 * P, p.1 * P, Thing::Part(i)))
            .collect();
        for (i, b) in self.st.at.iter().enumerate() {
            if !self.roll.is_some_and(|r| r.to == *b) {
                v.push((b.1 * P, b.0 * P, b.1 * P, Thing::Ball(i)));
            }
        }
        if let Some(r) = self.roll {
            let (x, y) =
                (r.from.0 * P + (r.to.0 - r.from.0) * P * k / 48, r.from.1 * P + (r.to.1 - r.from.1) * P * k / 48);
            v.push((y, x, y, Thing::Rolling));
        }
        v
    }

    /// The canvas origin is the piece's own tile corner.
    pub(crate) fn draw(&self, cv: &mut Canvas, what: Thing, k: i32, t: i32) {
        let a = art();
        let i = match what {
            Thing::Ball(i) => {
                cv.ellipse(8, 13, 8, 3, INK, 0.32);
                return ball(cv, 16, 13, 1.0, 0.0, &self.spin[i]);
            }
            Thing::Rolling => {
                let Some(r) = self.roll else { return };
                cv.ellipse(8, 13, 8, 3, INK, 0.32);
                // Grit kicked up behind.
                let (dx, dy) = delta(r.d);
                for n in 0..4 {
                    let q = (k + n * 11) % 48;
                    let o = (hash(n, 5) % 17) as i32 - 8;
                    cv.ellipse(
                        8 - dx * (8 + q / 8) + dy.abs() * o / 2,
                        13 - dy * (6 + q / 8) - q / 14 + dx.abs() * o / 5,
                        2 - q / 26,
                        1,
                        0xd8cfe0,
                        0.55 - q as f32 / 100.0,
                    );
                }
                return ball(cv, 16, 13 - (k / 6 % 2), 1.0, 0.0, &rolled(r.spin, r.d, k as f32 / 48.0));
            }
            Thing::Part(i) => i,
        };
        let (x, y, p) = self.parts[i];
        let shade = |cv: &mut Canvas, w: i32| cv.ellipse(8, 13, w, 3, INK, 0.28);
        match p {
            Gate(m, _) => {
                let e = self.ease[i];
                let open = |c: char| solid(c);
                let side = open(MAPS[self.map].tile(x, y - 1)) && open(MAPS[self.map].tile(x, y + 1));
                // Sinks straight down, so only the part still above the sill shows.
                if e < 16 {
                    let down = e * 3 / 2;
                    cv.blit_fx(&a.gate[m as usize][side as usize], 0, -9 + down, false, INK, 0.0, 22 - down);
                }
            }
            Mirror(..) => {
                shade(cv, 8);
                cv.blit(&a.mirror[self.ease[i] as usize], 0, -8, false);
            }
            Lever(k) => {
                shade(cv, 7);
                cv.blit(&a.lever[(self.ease[i] / 2) as usize], -2, -4, false);
                let on: Vec<usize> = (1..4).filter(|m| k >> (m - 1) & 1 == 1).collect();
                for (n, m) in on.iter().enumerate() {
                    let mx = 16 + n as i32 * 16 - (on.len() as i32 - 1) * 8;
                    cv.rounded(mx - 8, 17, 16, 15, 5, INK);
                    cv.rounded(mx - 7, 18, 14, 13, 4, 0x352c4c);
                    let mut s = blank(14, 14);
                    mark(&mut s, 7, 7, *m);
                    let org = cv.org;
                    cv.org = (org.0 + mx - 7, org.1 + 18);
                    cv.blit(&s, 0, 0, false);
                    cv.org = org;
                }
            }
            Wheel => {
                shade(cv, 8);
                cv.blit(&a.wheel, -2, -8, false);
                let q = self.ease[i] as f32 * 0.131;
                let (cx, cy) = (16.0, 6.0);
                for yy in -16..=16 {
                    for xx in -16..=16 {
                        let r = ((xx * xx + yy * yy) as f32).sqrt();
                        let an = (yy as f32).atan2(xx as f32) - q;
                        let spoke = (an * 3.0).sin().abs() * r < 5.5 && r > 3.0;
                        let grip = r > 13.0 && r <= 16.0 && (an * 3.0).sin().abs() < 0.34;
                        let c = if r <= 4.2 {
                            0xffd98a
                        } else if (9.5..=13.0).contains(&r) || spoke && r < 10.0 || grip {
                            if xx + yy < 0 {
                                0xe0ac68
                            } else {
                                BRONZE
                            }
                        } else if r < 14.0 && (r > 8.5 || (an * 3.0).sin().abs() * r < 8.5) {
                            INK
                        } else {
                            continue;
                        };
                        cv.dot(cx as i32 + xx, cy as i32 + yy, c);
                    }
                }
            }
            Lamp(d) => {
                shade(cv, 7);
                cv.blit(&a.lens[d as usize], -3, -7, false);
            }
            Prism => {
                shade(cv, 7);
                cv.blit(&a.prism, -3, -6, false);
            }
            Crystal => {
                let on = self.reached(x, y);
                shade(cv, 6);
                cv.blit(&a.crystal[on as usize], -4, -9 - (on && t / 20 % 2 == 0) as i32, false);
            }
            Bowl(_, e, _) => {
                shade(cv, 8);
                cv.blit(&a.bowl[e as usize], -4, -8, false);
                if self.ease[i] > 0 {
                    flame(cv, 16, 4, 3 + self.ease[i], glow_of(e), t);
                }
            }
            Bell => {
                shade(cv, 9);
                cv.blit(&a.bell, -4, -8, false);
            }
            Tablet(_) => {
                shade(cv, 8);
                cv.blit(&a.tablet, 0, -6, false);
            }
            Chest(..) => {
                shade(cv, 8);
                cv.blit(&a.chest[self.gone(i) as usize], 0, -4, false);
            }
            Friend(kind, ..) => {
                let bob = (t / 28) % 2;
                cv.ellipse(8, 13, 22, 8, 0xffe9a0, 0.18 + 0.05 * (t as f32 * 0.06).sin());
                cv.ellipse(8, 13, 14, 4, INK, 0.35);
                cv.blit(&kin::art::finish(kind as usize, 46, true), -15, -31 - bob, false);
            }
            Boulder | Plate | Pit => {}
        }
    }

    /// Whether light has visibly arrived.
    fn reached(&self, x: i32, y: i32) -> bool {
        self.rays[..self.shown].iter().any(|r| !r.out && (r.x, r.y) == (x, y))
    }

    /// Beams and glows, laid over the finished picture so they shine in the gloom. `cam` is in real pixels.
    pub(crate) fn draw_light(&self, cv: &mut Canvas, cam: (i32, i32), t: i32) {
        if self.parts.is_empty() {
            return;
        }
        for (n, r) in self.rays[..self.shown].iter().enumerate() {
            cv.org = (r.x * P - cam.0, r.y * P - cam.1);
            beam(cv, *r, t);
            // Where the light stops, it splashes.
            let (dx, dy) = delta(r.d);
            let next = Ray { x: r.x + dx, y: r.y + dy, d: r.d, out: false };
            if r.out && !self.rays.contains(&next) || n + 1 == self.shown && self.shown < self.rays.len() {
                cv.ellipse(8 + dx * 8, 6 + dy * 8, 5, 5, 0xffe9a0, 0.4);
                cv.ellipse(8 + dx * 8, 6 + dy * 8, 2, 2, 0xfffbe0, 0.7);
            }
        }
        for (i, &(x, y, p)) in self.parts.iter().enumerate() {
            cv.org = (x * P - cam.0, y * P - cam.1);
            let pulse = 0.03 * (t as f32 * 0.07 + x as f32).sin();
            match p {
                Lamp(_) => cv.ellipse(8, 5, 11, 11, 0xffe08a, 0.22 + pulse),
                Crystal if self.reached(x, y) => {
                    cv.ellipse(8, 3, 15, 15, 0xffe08a, 0.20 + pulse);
                    cv.ellipse(8, 3, 8, 8, 0xfff6c0, 0.22 + pulse);
                }
                Bowl(_, e, _) if self.ease[i] > 0 => {
                    let r = 8 + self.ease[i] * 2;
                    cv.ellipse(8, 0, r, r, glow_of(e), 0.20 + pulse);
                }
                Plate if self.ease[i] > 2 => cv.ellipse(8, 8, 11, 9, 0xffc860, 0.16 + pulse),
                _ => {}
            }
        }
        cv.org = (0, 0);
        if self.flash > 0 {
            cv.fade(0xfff0c0, (self.flash as f32 / 50.0).powi(2) * 0.8);
        }
    }
}

/// Half a tile of light, brightest down the middle, a little above the floor.
pub(crate) fn beam(cv: &mut Canvas, r: Ray, t: i32) {
    const GLOW: [u32; 15] = [14, 26, 40, 58, 84, 130, 190, 226, 190, 130, 84, 58, 40, 26, 14];
    let (dx, dy) = delta(r.d);
    for a in 0..16 {
        let along = if r.out { a } else { a - 16 };
        let run = (r.x * dx + r.y * dy) * P + along;
        let shimmer = if (run - t).rem_euclid(48) < 5 { 30 } else { 0 };
        for (i, g) in GLOW.iter().enumerate() {
            let o = i as i32 - 7;
            let (x, y) = (16 + dx * along + dy * o, 12 + dy * along + dx * o);
            cv.blend_dot(
                x,
                y,
                if o.abs() < 3 { 0xfffbe0 } else { 0xffd86a },
                (g + if o.abs() < 4 { shimmer } else { 0 }).min(256),
            );
        }
    }
}
