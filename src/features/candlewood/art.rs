//! Draws Candlewood: the glades by candlelight, the meetings, and the keeper's book.
//!
//! Each kin is painted afresh for every mood, by bending the shapes it is made of and changing its eyes, so what it
//! feels can be read from the kin itself. Nothing here decides anything.
use crate::data::SPECIES;
use crate::engine::gfx::*;
use crate::features::candlewood::*;
use crate::world::houses::region;
use crate::world::maps::{Biome, LEFT};
use crate::{
    kin,
    world::tiles::{self, hash, P},
};

use std::{cell::RefCell, collections::HashMap, rc::Rc};

const NIGHT: Rgb = 0x100c26;
const GLOW: Rgb = 0xffd070;

// ---------------------------------------------------------------------------- moods
/// Leans, squashes and stretches a figure about the ground it stands on.
fn bend(v: &mut [S], wide: f32, tall: f32, lean: f32) {
    let at = |x: f32, y: f32| (40.0 + (x - 40.0) * wide + (76.0 - y) * lean, 76.0 - (76.0 - y) * tall);
    let k = (wide * tall).sqrt();
    for s in v.iter_mut() {
        *s = match *s {
            S::E(x, y, a, b, t, c) => {
                let p = at(x, y);
                S::E(p.0, p.1, a * wide, b * tall, t, c)
            }
            S::M(x, y, a, b, t, c) => {
                let p = at(x, y);
                S::M(p.0, p.1, a * wide, b * tall, t, c)
            }
            S::D(x, y, a, b, c, l) => {
                let p = at(x, y);
                S::D(p.0, p.1, a * wide, b * tall, c, l)
            }
            S::L(x, y, a, u, w, b, c) => {
                let (p, q) = (at(x, y), at(u, w));
                S::L(p.0, p.1, a * k, q.0, q.1, b * k, c)
            }
            S::Q(p, n, c) => S::Q(p.map(|q| at(q.0, q.1)), n, c),
            S::P(p, c) if p.len() <= 6 => {
                let mut a = [(0.0, 0.0); 6];
                for (o, q) in a.iter_mut().zip(p) {
                    *o = at(q.0, q.1);
                }
                S::Q(a, p.len() as u8, c)
            }
            S::C(p, n, c) => S::C(p.map(|q| at(q.0, q.1)), n, c),
            S::N(p, n, c) => S::N(p.map(|q| at(q.0, q.1)), n, c),
            S::T(p, n, c) => S::T(
                p.map(|q| {
                    let r = at(q.0, q.1);
                    (r.0, r.1, q.2 * k)
                }),
                n,
                c,
            ),
            S::Y(x, y, a, b, t, l) => {
                let p = at(x, y);
                S::Y(p.0, p.1, a, b, t, l)
            }
            S::G(x, y, w) => {
                let p = at(x, y);
                S::G(p.0, p.1, w)
            }
            S::I(x, y, r) => {
                let p = at(x, y);
                S::I(p.0, p.1, r)
            }
            S::J(x, y, r, a, b) => {
                let p = at(x, y);
                S::J(p.0, p.1, r, a, b)
            }
            S::U(x, y, w) => {
                let p = at(x, y);
                S::U(p.0, p.1, w)
            }
            S::F(x, y, h, c) => {
                let p = at(x, y);
                S::F(p.0, p.1, h * tall, c)
            }
            s => s,
        }
    }
}

/// Eyes of another size, and how far the lids are down.
pub(super) fn eyes(v: &mut [S], big: f32, lid: f32, slant: f32) {
    for s in v.iter_mut() {
        *s = match *s {
            S::Y(x, y, a, b, t, _) => S::Y(x, y, a * big, b * big, t + slant, lid),
            S::J(x, y, r, t, _) => S::J(x, y, r * big, t + slant, lid),
            S::I(x, y, r) => S::I(x, y, r * big),
            s => s,
        }
    }
}

/// Eyes squeezed shut with delight.
fn beam(v: &mut Vec<S>) {
    let mut out = vec![];
    for s in v.drain(..) {
        match s {
            S::Y(x, y, a, ..) | S::J(x, y, a, ..) | S::I(x, y, a) => {
                let a = a.max(1.9) * 1.15;
                for i in -4..=4 {
                    let q = i as f32 / 4.0;
                    out.push(S::D(x + q * a, y - a * 0.35 + q * q * a * 0.85, a * 0.2, a * 0.24, 4, 0));
                }
            }
            s => out.push(s),
        }
    }
    *v = out;
}

const POSES: [Mood; 8] = [
    Mood::Busy,
    Mood::Look,
    Mood::Heed,
    Mood::Dazzled,
    Mood::Afraid,
    Mood::Fond,
    Mood::Coming,
    Mood::Eating,
];

type Poses = HashMap<(usize, Mood, i32, bool), Rc<Sprite>>;
thread_local!(static KIN: RefCell<Poses> = RefCell::new(HashMap::new()));
/// A kin in a mood. All of them face right here, as kin do.
fn posed(kind: usize, mood: Mood, size: i32, gild: bool) -> Rc<Sprite> {
    if let Some(s) = KIN.with(|k| k.borrow().get(&(kind, mood, size, gild)).cloned()) {
        return s;
    }
    let s = Rc::new(kin::art::posed(kind, size, gild, |v| match mood {
        Mood::Busy => {
            bend(v, 1.04, 0.90, 0.12);
            eyes(v, 0.92, 0.78, 0.0);
        }
        Mood::Heed => {
            bend(v, 0.95, 1.05, -0.02);
            eyes(v, 1.12, 0.0, 0.0);
        }
        Mood::Look => eyes(v, 1.14, 0.0, 0.0),
        Mood::Dazzled => {
            bend(v, 1.0, 0.95, -0.20);
            eyes(v, 1.0, 0.78, 0.25);
        }
        Mood::Afraid => {
            bend(v, 1.05, 0.80, -0.10);
            eyes(v, 1.36, 0.0, -0.25);
        }
        Mood::Coming => {
            bend(v, 1.03, 0.97, 0.10);
            eyes(v, 1.05, 0.05, 0.0);
        }
        Mood::Eating => {
            bend(v, 1.05, 0.88, 0.14);
            beam(v);
        }
        Mood::Fond => {
            bend(v, 1.0, 1.0, 0.05);
            beam(v);
        }
    }));
    KIN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() > 48 {
            k.clear();
        }
        k.insert((kind, mood, size, gild), s.clone());
    });
    s
}

/// Where a kin's eyes are, as parts of its sprite's width and height.
fn glints(kind: usize) -> Vec<(f32, f32)> {
    thread_local!(static EYES: RefCell<HashMap<usize, Vec<(f32, f32)>>> = RefCell::new(HashMap::new()));
    EYES.with(|e| {
        e.borrow_mut()
            .entry(kind)
            .or_insert_with(|| {
                let mut out = vec![];
                kin::art::posed(kind, 8, false, |v| {
                    Painter::fit(v);
                    out = v
                        .iter()
                        .filter_map(|s| match *s {
                            S::Y(x, y, ..) | S::J(x, y, ..) | S::I(x, y, _) => Some((x / 80.0, y / 80.0)),
                            _ => None,
                        })
                        .collect();
                });
                out
            })
            .clone()
    })
}

/// How far down its square a kin's head begins, in logical pixels.
fn crown(sprite: &Sprite) -> i32 {
    sprite.px.iter().position(|p| *p != 0).unwrap_or(0) as i32 / sprite.w / RES
}

/// Paints one more mood while the curtain is down, so that no change of mood is ever held up by painting. True when all
/// are ready.
fn warm(kind: usize, size: i32, gild: bool) -> bool {
    let next = KIN.with(|k| POSES.into_iter().find(|m| !k.borrow().contains_key(&(kind, *m, size, gild))));
    if let Some(m) = next {
        posed(kind, m, size, gild);
    }
    next.is_none()
}

// ---------------------------------------------------------------------------- things in the wood
struct Things {
    trees: HashMap<usize, Sprite>,
    stump: Sprite,
    stone: Sprite,
    oak: Sprite,
    ferns: Sprite,
    /// Bushes by food, bare and ripe, and the food itself.
    bush: [[Sprite; 2]; 3],
    food: [Sprite; 3],
    ground: Option<(usize, [Sprite; 2])>,
    scene: Option<(usize, Sprite)>,
    hero: Vec<Sprite>,
}

thread_local!(static THINGS: RefCell<Option<Things>> = const { RefCell::new(None) });

fn paint(n: i32, pal: &[Rgb], sh: &[S]) -> Sprite {
    let mut p = Painter::new(n * RES, n as f32, pal);
    p.draw(sh);
    p.finish()
}

impl Things {
    fn new() -> Things {
        use S::*;
        // 0 leaf, 1 dark leaf, 2 fruit, 3 pale, 4 stem
        let bush = |f: usize, ripe: bool| {
            if f == 2 {
                let mut v = vec![E(12., 21., 9., 2.6, 0., 0)];
                for (x, y, r) in [(7., 19., 0.8f32), (17., 19.5, 0.7), (12., 20., 1.15)] {
                    if ripe {
                        v.extend([
                            L(x, y, 1.5 * r, x, y - 7. * r, 1.2 * r, 3),
                            E(x, y - 8. * r, 5. * r, 3.4 * r, 0., 2),
                            M(x - 1.4 * r, y - 9. * r, 1.1 * r, 0.8 * r, 0., 3),
                            M(x + 1.9 * r, y - 8. * r, 0.8 * r, 0.6 * r, 0., 3),
                        ]);
                    } else {
                        v.push(L(x, y, 1.4 * r, x, y - 2.4 * r, 1.2 * r, 3));
                    }
                }
                return paint(24, &[0x5a9a5c, 0x3f7a4c, 0xf0a83c, 0xfff0c8, 0x7a5a40], &v);
            }
            let mut v = vec![
                L(12., 22., 1.6, 12., 14., 1.2, 4),
                E(7., 15., 5.6, 5., 0., 0),
                E(17., 15., 5.6, 5., 0., 0),
                E(12., 10., 7., 6., 0., 0),
                M(9., 9., 2.6, 1.6, -30., 1),
                M(16., 14., 2.6, 1.6, 30., 1),
                M(6., 16., 2., 1.2, 0., 1),
            ];
            if ripe {
                for (x, y) in [(8., 8.), (14.5, 6.5), (12., 12.5), (5., 14.), (18., 12.), (15.5, 17.), (9., 17.5)] {
                    if f == 0 {
                        v.extend([E(x, y, 1.7, 1.7, 0., 2), M(x - 0.5, y - 0.6, 0.5, 0.5, 0., 3)]);
                    } else {
                        v.extend([E(x, y + 0.6, 1.9, 2.1, 0., 2), M(x, y - 0.8, 1.9, 1., 0., 3)]);
                    }
                }
            }
            paint(
                24,
                &if f == 0 {
                    [0x4f9462, 0x356f50, 0x7a6ae0, 0xd8d0ff, 0x6d4a3a]
                } else {
                    [0x86a84a, 0x5f8038, 0xb8763c, 0xe8d098, 0x6d4a3a]
                },
                &v,
            )
        };
        let food = |f: usize| match f {
            0 => paint(
                12,
                &[0x7a6ae0, 0xd8d0ff, 0x4f9462],
                &[
                    E(4., 7.6, 2.8, 2.8, 0., 0),
                    E(8.2, 7.2, 2.8, 2.8, 0., 0),
                    E(6., 4.8, 2.8, 2.8, 0., 0),
                    M(5.2, 4., 0.8, 0.7, 0., 1),
                    M(3.2, 6.8, 0.7, 0.6, 0., 1),
                    M(7.4, 6.4, 0.7, 0.6, 0., 1),
                    E(6.6, 1.9, 1.8, 0.9, -20., 2),
                ],
            ),
            1 => paint(
                12,
                &[0xc07c3e, 0xe8c888, 0x86a84a],
                &[
                    E(6., 7., 3.8, 4., 0., 0),
                    M(6., 9.6, 2.4, 1.2, 0., 1),
                    M(4.6, 6., 0.8, 1.4, 0., 1),
                    E(6., 3.6, 4., 1.8, 0., 2),
                    L(6., 3., 0.7, 6.4, 1.2, 0.6, 2),
                ],
            ),
            _ => paint(
                12,
                &[0xf0a83c, 0xfff0c8, 0xfff0c8],
                &[
                    L(6., 10.4, 1.7, 6., 6., 1.4, 1),
                    E(6., 4.6, 4.8, 3., 0., 0),
                    M(4.4, 3.8, 1., 0.7, 0., 2),
                    M(7.8, 4.6, 0.8, 0.6, 0., 2),
                ],
            ),
        };
        let mut frond = vec![];
        for (x, u, h) in [(4., -3., 15.), (24., 3., 15.), (9., -4., 21.), (19., 4., 21.), (14., 0., 23.)] {
            frond.push(L(x, 27., 1.2, x + u, 27. - h, 0.8, 1));
            for i in 1..6 {
                let k = i as f32 / 6.;
                let (cx, cy) = (x + u * k, 27. - h * k);
                let w = 4.6 * (1.1 - k);
                frond.extend([E(cx - w * 0.7, cy, w, 1.4, 24., 0), E(cx + w * 0.7, cy, w, 1.4, -24., 0)]);
            }
        }
        Things {
            trees: HashMap::new(),
            stump: paint(
                34,
                &[0x7a5640, 0xd8b484, 0xf4ecd8, 0xff9a3d, 0x4f9462],
                &[
                    P(&[(4., 31.), (8., 18.), (26., 18.), (30., 31.)], 0),
                    E(17., 18., 10., 4.4, 0., 1),
                    M(17., 18., 6.4, 2.6, 0., 0),
                    M(17., 18., 4.6, 1.8, 0., 1),
                    L(12., 18., 1.6, 12., 12., 1.5, 2),
                    L(21., 17.6, 1.4, 21., 14., 1.3, 2),
                    L(16.6, 19.5, 1.7, 16.6, 9., 1.6, 2),
                    L(12., 19., 1., 11., 25., 0.8, 2),
                    L(21., 19., 0.9, 22., 23., 0.7, 2),
                    E(6., 30., 3.4, 1.5, 0., 4),
                    E(28., 30.4, 3.2, 1.4, 0., 4),
                ],
            ),
            stone: paint(
                28,
                &[0x8a90a8, 0xb0b6c8, 0x5f9a72, 0x5a5f78],
                &[
                    P(&[(6., 26.), (7., 9.), (11., 3.), (18., 2.), (22., 8.), (22., 26.)], 0),
                    M(12., 8., 3., 4., 10., 1),
                    M(8., 23., 4., 3., 0., 2),
                    M(20., 24., 3., 2., 0., 2),
                    M(14.4, 13., 4., 4., 0., 3),
                    M(14.4, 13.4, 3., 3., 0., 0),
                    M(14.4, 16.6, 1.1, 1.1, 0., 3),
                ],
            ),
            oak: paint(
                84,
                &[0x6a4c3c, 0x8a6850, 0x1a1026, 0x5f9a5c, 0x3f7a4c, 0xffc860],
                &[
                    L(20., 60., 8., 8., 80., 3., 0),
                    L(64., 60., 8., 76., 80., 3., 0),
                    L(34., 70., 6., 28., 81., 3., 0),
                    L(52., 70., 6., 58., 81., 3., 0),
                    P(&[(16., 79.), (22., 40.), (20., 18.), (64., 20.), (62., 42.), (68., 79.)], 0),
                    P(&[(20., 24.), (24., 10.), (31., 19.), (38., 6.), (46., 18.), (55., 9.), (64., 26.)], 0),
                    M(28., 40., 2., 14., 4., 1),
                    M(56., 36., 2., 12., -4., 1),
                    M(60., 60., 1.6, 9., -6., 1),
                    M(23., 62., 1.6, 9., 8., 1),
                    E(42., 58., 12., 18., 0., 1),
                    M(42., 59., 9.6, 15.4, 0., 2),
                    L(20., 30., 4., 4., 16., 2., 0),
                    L(64., 30., 4., 78., 20., 2., 0),
                    E(6., 14., 6., 4.4, 0., 3),
                    E(12., 9., 5., 3.6, 0., 3),
                    E(78., 16., 5., 4., 0., 3),
                    E(72., 12., 4., 3., 0., 3),
                    M(6., 15., 3., 1.6, 0., 4),
                    M(77., 17., 3., 1.4, 0., 4),
                    E(26., 78., 6., 2.2, 0., 3),
                    E(62., 79., 7., 2., 0., 3),
                ],
            ),
            ferns: paint(28, &[0x4a8a66, 0x2f6450], &frond),
            bush: std::array::from_fn(|f| [bush(f, false), bush(f, true)]),
            food: std::array::from_fn(food),
            ground: None,
            scene: None,
            hero: vec![],
        }
    }

    /// Draws only the part of something tall that falls within a box, all in real pixels.
    fn over(&mut self, c: &mut Canvas, q: Tall, x: i32, y: i32, [x0, y0, x1, y1]: [i32; 4]) {
        let s = match q {
            Tall::Tree(k) => self.trees.entry(k).or_insert_with(|| crate::world::trees::tree(k)),
            Tall::Stump => &self.stump,
            Tall::Stone => &self.stone,
            Tall::Oak => &self.oak,
        };
        let (l, r) = (x0.max(x).max(0), x1.min(x + s.w).min(PW));
        for yy in y0.max(y).max(0)..y1.min(y + s.h).min(PH) {
            for xx in l..r {
                let p = s.px[((yy - y) * s.w + xx - x) as usize];
                if p != 0 {
                    c.px[(yy * PW + xx) as usize] = p;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------- the glades
/// Night everywhere but round the flame, in dithered steps like the lamplight in caves. `r` is in logical pixels.
fn gloom(c: &mut Canvas, lx: i32, ly: i32, r: f32, t: i32) {
    const B: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
    let fl = (t as f32 * 0.09).sin() * 2.0;
    let r = r * RES as f32;
    let edge: [[i32; 4]; 16] = std::array::from_fn(|b| {
        std::array::from_fn(|q| {
            let d = ((q as f32 + 1.0 - B[b] / 16.0) / 5.5 + 0.5) * r - fl;
            (d * d) as i32
        })
    });
    let far = edge.iter().map(|e| e[3]).max().unwrap_or(0);
    for y in 0..PH {
        let dy2 = (y - ly) * (y - ly);
        let row = &mut c.px[(y * PW) as usize..((y + 1) * PW) as usize];
        let cells = &edge[((y & 3) * 4) as usize..((y & 3) * 4 + 4) as usize];
        for (x, p) in row.iter_mut().enumerate() {
            let d2 = (x as i32 - lx) * (x as i32 - lx) + dy2;
            let (w, k) = if d2 >= far {
                (NIGHT, 192)
            } else {
                let e = &cells[x & 3];
                [(GLOW, 34), (NIGHT, 46), (NIGHT, 96), (NIGHT, 148), (NIGHT, 192)]
                    [(d2 >= e[0]) as usize + (d2 >= e[1]) as usize + (d2 >= e[2]) as usize + (d2 >= e[3]) as usize]
            };
            *p = 0xff000000 | lerp(*p & 0xffffff, w, k);
        }
    }
}

/// A small flame at a real pixel, `h` high.
pub(super) fn flame(c: &mut Canvas, x: i32, y: i32, h: i32, t: i32) {
    let sway = ((t as f32 * 0.17).sin() * h as f32 * 0.10) as i32;
    for i in 0..h {
        let k = i as f32 / h as f32;
        let w = ((1.0 - k).powf(0.7) * (0.35 + k * 1.6).min(1.0) * h as f32 * 0.30) as i32;
        let s = (sway as f32 * k * k) as i32;
        c.fine(x - w + s, y - i, w * 2 + 1, 1, 0xffa23c);
        if k < 0.72 {
            let q = w * 5 / 9;
            c.fine(x - q + s, y - i, q * 2 + 1, 1, if k < 0.45 { 0xfffbe0 } else { 0xffe07a });
        }
    }
}

fn firefly(c: &mut Canvas, x: f32, y: f32, t: i32, n: i32) {
    let a = t as f32 * 0.021 + n as f32 * 2.4;
    let lit = ((t as f32 * 0.05 + n as f32 * 1.9).sin() * 0.5 + 0.5).powi(2);
    let (x, y) = ((x + a.cos() * 7.0 + (a * 1.7).sin() * 3.0) as i32, (y + (a * 1.3).sin() * 5.0) as i32);
    c.ellipse(x, y, 3, 3, 0xd8ff9a, lit * 0.35);
    if lit > 0.12 {
        c.fine(x * RES, y * RES, 2, 2, 0xf4ffc8);
    }
}

#[derive(Clone, Copy)]
enum Tall {
    Tree(usize),
    Stump,
    Stone,
    Oak,
}

/// What is always standing on a tile, and where its picture goes from the tile's corner in logical pixels.
fn scenery(at: usize, tx: i32, ty: i32) -> Option<(Tall, i32, i32)> {
    let m = ground(at);
    let ex = m.find('E').map_or(0, |e| e.0);
    match m.raw(tx, ty) {
        'O' => Some((Tall::Oak, -34, -64)),
        'S' => Some((Tall::Stump, -9, -17)),
        'M' => Some((Tall::Stone, -6, -12)),
        // The oak fills its own patch, and nothing grows across the way out, or you would vanish behind it.
        _ if at == 3 && (8..=12).contains(&tx) && (7..=8).contains(&ty) || ty > 12 && (tx - ex).abs() < 2 => None,
        'T' | ' ' => Some((
            Tall::Tree(region(m.biome).trees[hash(tx, ty + at as i32 * 31).is_multiple_of(4) as usize]),
            -12,
            -30,
        )),
        _ => None,
    }
}

/// A whole glade with everything that never changes, in the two phases of its water.
fn plant(at: usize, th: &mut Things) -> [Sprite; 2] {
    let m = ground(at);
    tiles::ground(m, &[]).map(|g| {
        let mut c = Canvas::new();
        c.blit(&g, 0, 0, false);
        for ty in 0..m.h() + 2 {
            for tx in -1..m.w() + 1 {
                if let Some((q, dx, dy)) = scenery(at, tx, ty) {
                    c.org = (tx * P, ty * P);
                    let (rx, ry) = match q {
                        Tall::Tree(_) | Tall::Stone => (11, 4),
                        Tall::Stump => (16, 4),
                        Tall::Oak => (40, 6),
                    };
                    c.ellipse(8, 14, rx, ry, INK, 0.27);
                    c.org = (0, 0);
                    th.over(&mut c, q, tx * P + dx * RES, ty * P + dy * RES, [0, 0, PW, PH]);
                }
            }
        }
        Sprite { w: PW, h: PH, px: c.px }
    })
}

fn draw_glade(c: &mut Canvas, visit: &Visit, hero: &[[Sprite; 3]; 3], th: &mut Things, t: i32) {
    let at = visit.lit.at;
    if th.ground.as_ref().is_none_or(|g| g.0 != at) {
        th.ground = Some((at, plant(at, th)));
    }
    if let Some((_, g)) = &th.ground {
        c.px.copy_from_slice(&g[(t / 32 % 2) as usize].px);
    }
    let k = if visit.stride > 0 { visit.stride } else { 48 };
    let (hx, hy) = (
        visit.from.0 * P + (visit.x - visit.from.0) * P * k / 48,
        visit.from.1 * P + (visit.y - visit.from.1) * P * k / 48,
    );
    let list = standing(visit, (hx, hy));
    for (_, x, y, thing) in list {
        c.org = (x, y);
        let off = draw_one(c, thing, visit, hero, th, hx, t);
        c.org = (0, 0);
        // The glade itself is painted once, so whatever stands in front of this is painted over it again.
        let (x, y) = (x + off, y);
        for ty in y / P..=y / P + 3 {
            for tx in x / P - 3..=x / P + 4 {
                if ty * P <= y {
                    continue;
                }
                if let Some((q, dx, dy)) = scenery(at, tx, ty) {
                    th.over(c, q, tx * P + dx * RES, ty * P + dy * RES, [x - 28, y - 60, x + 60, y + 36]);
                }
            }
        }
    }
    c.org = (0, 0);
    gloom(c, hx + 16, hy + 12, visit.glow(), t);
    eyes_in_the_dark(c, visit, (hx, hy), t);
    lights(c, visit, (hx, hy), th, t);
    hud(c, visit, None, th, t);
    if at != STUMP {
        let q = GLADES[at];
        c.text_center(160, 8, q, CREAM);
    }
    if visit.note.0 > 0 && visit.pause.is_none() {
        draw_note(c, &visit.note.1);
    }
}

/// A thing in the glade: a bush (which, and whether ripe), ferns over a way out, you, or a kin that lives here.
enum Thing {
    Bush(usize, bool),
    Ferns,
    Hero,
    Stay(usize),
}

/// Everything that stands in the glade, from the back to the front.
/// How far down it is, then where it is, in real pixels.
fn standing(visit: &Visit, (hx, hy): (i32, i32)) -> Vec<(i32, i32, i32, Thing)> {
    let mut list: Vec<(i32, i32, i32, Thing)> = vec![];
    for (ty, r) in visit.map().rows.iter().enumerate() {
        for (tx, q) in r.char_indices() {
            let (x, y) = (tx as i32 * P, ty as i32 * P);
            if let Some((f, ripe)) = visit.bush(q) {
                list.push((y, x, y, Thing::Bush(f, ripe)));
            }
            if let Some((_, false)) = visit.mouth(q) {
                list.push((y, x, y, Thing::Ferns));
            }
        }
    }
    for (i, s) in visit.stay.iter().enumerate() {
        list.push((s.y * P, s.x * P, s.y * P, Thing::Stay(i)));
    }
    list.push((hy, hx, hy, Thing::Hero));
    list.sort_by_key(|e| e.0);
    list
}

/// Draws one of them at the origin. Returns how far it has run from there, in real pixels.
fn draw_one(c: &mut Canvas, thing: Thing, visit: &Visit, hero: &[[Sprite; 3]; 3], th: &Things, hx: i32, t: i32) -> i32 {
    let mut off = 0;
    match thing {
        Thing::Bush(f, ripe) => {
            c.ellipse(8, 13, 9, 3, INK, 0.25);
            c.blit(&th.bush[f][ripe as usize], -4, -9, false);
        }
        Thing::Ferns => c.blit(&th.ferns, -6, -12, false),
        Thing::Stay(i) => {
            let s = &visit.stay[i];
            let run = if s.flee > 0 { s.flee * 3 * if s.x * P < hx { -1 } else { 1 } } else { 0 };
            off = run * RES;
            let away = s.x * P >= hx; // it has its back to you
            c.ellipse(8 + run, 13, 8, 2, INK, 0.28);
            let hop = if s.flee > 0 { (s.flee / 4 % 2) * 4 } else { (t / 28 + i as i32) % 2 };
            c.blit(&kin::art::sprite(SHY[s.who].kind, 28), -6 + run, -12 - hop, !away);
            if s.alarm > 0 && s.flee == 0 {
                mark(c, 8, -28 - (t / 16) % 2);
            }
        }
        Thing::Hero => {
            c.ellipse(8, 13, 6, 2, INK, 0.28);
            let st = if visit.stride > 0 && visit.stride < 34 { 1 + visit.steps % 2 } else { 0 };
            c.blit(&hero[[0, 1, 2, 2][visit.dir as usize]][st as usize], -4, -9, visit.dir == LEFT);
            let (lx, ly) = [(13, 5), (0, 6), (0, 6), (13, 6)][visit.dir as usize];
            c.fine(lx * RES - 1, ly * RES + 4, 6, 9, INK);
            c.fine(lx * RES, ly * RES + 4, 4, 8, 0xfff0d0);
            if visit.shaded {
                c.ellipse(lx + 1, ly + 1, 2, 2, 0xe4a080, 1.0);
            } else {
                flame(c, lx * RES + 2, ly * RES + 3, 11, t);
            }
        }
    }
    off
}

/// What gives off its own light shows through the dark.
fn eyes_in_the_dark(c: &mut Canvas, visit: &Visit, (hx, hy): (i32, i32), t: i32) {
    let far = |x: i32, y: i32| (((x * P - hx).pow(2) + (y * P - hy).pow(2)) as f32).sqrt() / RES as f32 / visit.glow();
    for s in &visit.stay {
        if s.flee > 0 || far(s.x, s.y) < 0.85 {
            continue;
        }
        if (t + s.who as i32 * 37) % 170 < 8 {
            continue;
        }
        let (kind, away) = (SHY[s.who].kind, s.x * P >= hx);
        for (ex, ey) in glints(kind) {
            let ex = if away { ex } else { 1.0 - ex };
            let (x, y) = (
                s.x * P - 12 + (ex * 56.0) as i32,
                s.y * P - 24 - (t / 28 + (s.who % 2) as i32) % 2 * RES + (ey * 56.0) as i32,
            );
            c.ellipse(x / RES, y / RES, 3, 3, 0xfff0a0, 0.18);
            c.fine(x - 1, y - 2, 3, 5, 0xfff6c0);
            c.fine(x - 2, y - 1, 5, 3, 0xfff6c0);
        }
    }
}

/// Fireflies at the ways on, in some glades, and the candles on the old stump.
fn lights(c: &mut Canvas, visit: &Visit, (hx, hy): (i32, i32), th: &Things, t: i32) {
    let (at, m) = (visit.lit.at, visit.map());
    for ty in 0..m.h() {
        for tx in 0..m.w() {
            if let Some((_, true)) = visit.mouth(m.raw(tx, ty)) {
                c.ellipse(tx * 16 + 8, ty * 16 + 8, 13, 10, GLOW, 0.13);
                for n in 0..4 {
                    firefly(c, tx as f32 * 16.0 + 8.0, ty as f32 * 16.0 + 4.0, t, n + tx + ty * 3);
                }
            }
        }
    }
    match at {
        1 => {
            for n in 0..5 {
                firefly(c, 90.0 + n as f32 * 30.0, 100.0 + (n % 2) as f32 * 22.0, t, n);
            }
        }
        4 => {
            for n in 0..7 {
                firefly(c, 60.0 + n as f32 * 34.0, 60.0 + (n * 37 % 110) as f32, t, n * 3);
            }
        }
        STUMP => {
            let (x, y) = (9 * 16, 7 * 16);
            if hy <= 7 * P || (hx - 9 * P).abs() > 40 || hy > 9 * P {
                c.blit_fx(&th.stump, x - 9, y - 17, false, NIGHT, 0.12, 34);
            }
            c.ellipse(x + 8, y - 2, 30, 22, GLOW, 0.10);
            c.ellipse(x + 8, y - 6, 16, 12, GLOW, 0.14);
            for (n, (fx, fy, h)) in [(12, 9, 11), (17, 6, 14), (21, 11, 10)].into_iter().enumerate() {
                flame(c, (x - 9 + fx) * RES, (y - 17 + fy) * RES + 3, h, t + n as i32 * 9);
            }
        }
        _ => {}
    }
}

/// A line of story over the bottom of the glade.
fn draw_note(c: &mut Canvas, note: &str) {
    let lines = wrap(note, 282);
    let h = 14 + lines.len() as i32 * 15;
    c.panel(8, H - h - 4, W - 16, h);
    for (i, l) in lines.iter().enumerate() {
        c.text(19, H - h + 4 + i as i32 * 15, l, CREAM);
    }
}

fn mark(c: &mut Canvas, x: i32, y: i32) {
    c.rounded((x - 6) * RES, y * RES, 24, 26, 8, INK);
    c.rounded((x - 6) * RES + 2, y * RES + 2, 20, 22, 7, CREAM);
    c.text_flat(x, y + 2, "!", 0x7a2f3a);
}

/// The candle with what is left of it, and the pouch.
fn hud(c: &mut Canvas, visit: &Visit, pick: Option<usize>, th: &Things, t: i32) {
    let k = visit.lit.wax as f32 / WAX as f32;
    let (x, foot) = (28, 108);
    let h = (k * 62.0) as i32 + 6;
    c.rounded(6, 6, 46, 114, 9, INK);
    c.rounded(8, 8, 42, 110, 8, 0x2c2350);
    c.fine(x - 13, foot, 27, 4, 0xb9793f);
    c.fine(x - 9, foot + 4, 19, 2, 0x8a5830);
    c.fine(x - 8, foot - h, 17, h, 0xf4e2bc);
    c.fine(x - 8, foot - h, 4, h, 0xfff8e4);
    c.fine(x + 5, foot - h, 4, h, 0xd8bc90);
    c.fine(x - 8, foot - h, 17, 2, 0xffe9a0);
    c.fine(x, foot - h - 5, 2, 5, INK);
    let low = visit.lit.wax < WAX / 10;
    if !(low && t / 8 % 3 == 0) {
        if visit.shaded {
            flame(c, x, foot - h - 4, 8, t);
        } else {
            flame(c, x, foot - h - 4, if low { 12 } else { 19 }, t);
        }
    }

    // Marks a quarter apart, so it can be judged at a glance.
    for q in 1..4 {
        c.fine(10, foot - q * 62 / 4 - 6, 5, 1, 0x7a6f98);
    }
    let wide = 3 * 24 + 8;
    c.rounded((W - wide - 3) * RES, 6, wide * RES, 38, 9, INK);
    c.rounded((W - wide - 3) * RES + 2, 8, wide * RES - 4, 34, 8, 0x2c2350);
    for f in 0..3 {
        let x = W - wide + 1 + f as i32 * 24;
        if pick == Some(f) {
            c.rounded((x - 1) * RES, 12, 47, 26, 6, 0x6a4f9a);
        }
        c.blit_fx(&th.food[f], x, 6, false, 0x2c2350, if visit.lit.food[f] == 0 { 0.65 } else { 0.0 }, 12);
        c.text(x + 14, 8, &visit.lit.food[f].to_string(), if visit.lit.food[f] == 0 { 0x7a6f98 } else { CREAM });
    }
}

// ---------------------------------------------------------------------------- the meeting
/// The ground line that both of you stand on.
const FLOOR: i32 = 168;
const PANEL: i32 = 188;
/// The wood behind a meeting, for one glade.
fn scene(at: usize, th: &mut Things) -> Sprite {
    let m = ground(at);
    let rg = region(m.biome);
    let mut c = Canvas::new();
    let (hi, lo) = match m.biome {
        Biome::Night => (0x1a1640, 0x4a3f86),
        Biome::Marsh => (0x14243a, 0x356078),
        Biome::Fell => (0x1c2140, 0x5a6484),
        Biome::Orchard => (0x1d2344, 0x4d6a72),
        _ => (0x16203a, 0x356056),
    };
    for y in 0..PH {
        c.fine(0, y, PW, 1, mix(hi, lo, (y as f32 / 280.0).min(1.0)));
    }
    for i in 0..60 {
        let h = hash(i, at as i32 + 5);
        let (x, y) = ((h % PW as u32) as i32, (h / 700 % 150) as i32);
        c.fine(x, y, 1 + h.is_multiple_of(3) as i32, 1 + h.is_multiple_of(3) as i32, 0xc8c8e8);
    }

    // Trunks, paler the further away.
    for (n, w, col) in [(17, 9, mix(lo, hi, 0.25)), (11, 17, mix(lo, NIGHT, 0.45)), (6, 30, mix(lo, NIGHT, 0.72))] {
        for i in 0..n {
            let h = hash(i * 7 + w, at as i32 * 13 + 1);
            let x = i * PW / n + (h % (PW / n) as u32) as i32;
            let foot = 250 + w * 2;
            for y in 0..foot {
                let f = ((y - foot + 40).max(0)).pow(2) / 160;
                let s = ((y as f32 * 0.02 + h as f32).sin() * w as f32 * 0.18) as i32;
                c.fine(x + s - w / 2 - f / 2, y, w + f, 1, col);
            }
            for b in 0..3 {
                let y = 40 + b * 46 + (h >> 5 & 31) as i32;
                let d = if b % 2 == 0 { 1 } else { -1 };
                for q in 0..w * 3 {
                    c.fine(x + d * q, y - q / 2, 2, (w / 3 - q / 8).max(1), col);
                }
            }
        }
    }

    // Hanging leaves along the top.
    for i in 0..70 {
        let h = hash(i, 77 + at as i32);
        let x = i * 5 - 8;
        c.ellipse(x, (h % 12) as i32, 9 + (h % 5) as i32, 6 + (h >> 4 & 7) as i32, mix(rg.tall[0], NIGHT, 0.62), 1.0);
    }

    // The floor of the glade.
    for y in 0..PH - 268 {
        for x in 0..PW {
            let w = tiles::cloud(x, y * 3, 26 + at as i32 * 4);
            let g = if w < 0.42 {
                rg.grass[0]
            } else if w < 0.62 {
                rg.grass[1]
            } else {
                rg.grass[2]
            };
            c.dot(x, 268 + y, mix(g, NIGHT, 0.34 - (y as f32 / 300.0)));
        }
    }
    for i in 0..150 {
        let h = hash(i, 9 + at as i32);
        let (x, y) = ((h % PW as u32) as i32, 262 + (h >> 9) as i32 % 110);
        for b in -2i32..=2 {
            for q in 0..(7 - b.abs() * 2) {
                c.fine(x + b * 3 + b * q / 4, y - q, 2, 1, mix(rg.tuft[(q > 2) as usize], NIGHT, 0.42));
            }
        }
    }

    // Each glade has something of its own to stand beside.
    match at {
        1 => {
            for y in 0..26 {
                let w = (((1.0 - (y as f32 / 13.0 - 1.0).powi(2)).max(0.0)).sqrt() * 250.0) as i32;
                c.fine(330 - w, 274 + y, w * 2, 1, if (y + 3) % 9 == 0 { 0x7ab4cc } else { 0x3f7a9c });
            }
        }
        2 => {
            for x in [96, 190, 236] {
                let s = blow(&th.stone);
                c.blit(&s, x - 28, FLOOR - 76, false);
            }
        }
        3 => {
            let s = th.oak.clone();
            c.blit(&s, 116, FLOOR - 104, false);
        }
        5 => {
            c.ellipse(212, 36, 34, 34, 0xc8c8f0, 0.10);
            c.ellipse(212, 36, 17, 17, 0xf4f0d8, 1.0);
            c.ellipse(207, 32, 4, 4, 0xdcd4c0, 1.0);
            c.ellipse(218, 41, 3, 3, 0xdcd4c0, 1.0);
        }
        _ => {}
    }
    Sprite { w: PW, h: PH, px: c.px }
}

/// Twice the size, keeping the corners round.
pub(super) fn blow(sprite: &Sprite) -> Sprite {
    let at = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= sprite.w || y >= sprite.h {
            0
        } else {
            sprite.px[(y * sprite.w + x) as usize]
        }
    };
    let mut o = Sprite {
        w: sprite.w * 2,
        h: sprite.h * 2,
        px: vec![0; (sprite.w * sprite.h * 4) as usize],
    };
    for y in 0..sprite.h {
        for x in 0..sprite.w {
            let (p, a, b, l, d) = (at(x, y), at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1));
            let q = if a != d && l != b {
                [
                    if l == a { l } else { p },
                    if a == b { b } else { p },
                    if l == d { l } else { p },
                    if d == b { b } else { p },
                ]
            } else {
                [p; 4]
            };
            for (i, c) in q.into_iter().enumerate() {
                o.px[((y * 2 + i as i32 / 2) * o.w + x * 2 + i as i32 % 2) as usize] = c;
            }
        }
    }
    o
}

const SIZE: i32 = 84;

fn draw_meeting(c: &mut Canvas, visit: &Visit, meeting: &Meeting, hero: &[[Sprite; 3]; 3], th: &mut Things, t: i32) {
    let at = visit.lit.at;
    if th.scene.as_ref().is_none_or(|s| s.0 != at) {
        th.scene = Some((at, scene(at, th)));
    }
    if th.hero.is_empty() {
        th.hero = hero[2].iter().map(blow).collect();
    }
    if let Some((_, s)) = &th.scene {
        c.px.copy_from_slice(&s.px);
    }
    let (me, it, mood) = (meeting.me as i32, meeting.it as i32, meeting.mood(visit.shaded));
    light_pool(c, me, visit.shaded, t);
    if meeting.sparks >= meeting.shy().need && meeting.done.is_none() {
        clover(c, it, meeting.gap() <= REACH);
    }

    draw_food(c, meeting, th);
    let top = draw_shy(c, visit, meeting, t);
    if meeting.done != Some(End::Bolted) && !matches!(mood, Mood::Heed | Mood::Fond) {
        sparks(c, meeting, top, t);
    }

    draw_you(c, visit, meeting, th, t);
    hud(c, visit, Some(meeting.pick), th, t);
    c.text_center(150, 8, meeting.kin.name(), CREAM);
    draw_advice(c, visit, meeting);
}

/// Warm inside the circle of light, night outside it. The circle on the ground is exactly as wide as the rules say.
fn light_pool(c: &mut Canvas, me: i32, shaded: bool, t: i32) {
    let r = if shaded { 20.0 } else { POOL };
    let fl = (t as f32 * 0.11).sin() * 1.5;
    let (cx, cy) = (me * RES, FLOOR * RES);
    let (rr, tall) = (r * RES as f32, if shaded { 40.0 } else { 236.0 });
    for y in 0..PANEL * RES {
        let up = if y < cy {
            (cy - y) as f32 / (tall + fl)
        } else {
            (y - cy) as f32 / (rr * 0.24)
        };
        let row = &mut c.px[(y * PW) as usize..((y + 1) * PW) as usize];
        let half = if up < 1.0 { (rr * (1.0 - up * up).sqrt()) as i32 } else { -1 };
        for (x, p) in row.iter_mut().enumerate() {
            let d = (x as i32 - cx).abs();
            let (w, k) = if d < half {
                let near = d * 100 / half.max(1);
                (GLOW, 62 - near as u32 * 34 / 100)
            } else if !shaded && d < half + 26 && half >= 0 {
                (NIGHT, 44)
            } else {
                (NIGHT, 104)
            };
            *p = 0xff000000 | lerp(*p & 0xffffff, w, k);
        }
    }
    let ring = |c: &mut Canvas, r: f32, col: Rgb, k: u32, dash: bool| {
        for i in 0..720 {
            if dash && i / 6 % 2 == 0 {
                continue;
            }
            let a = i as f32 * std::f32::consts::PI / 360.0;
            let (x, y) = (cx + (a.cos() * r * RES as f32) as i32, cy + (a.sin() * r * RES as f32 * 0.24) as i32);
            for q in 0..2 {
                c.blend_dot(x, y + q, col, k);
            }
        }
    };
    if shaded {
        ring(c, POOL, GLOW, 90, true);
    } else {
        ring(c, POOL, 0xfff0b0, 210, false);
    }
}

/// Close enough to touch: a ring of clover round the kin, once it knows you.
fn clover(c: &mut Canvas, it: i32, near: bool) {
    for i in 0..26 {
        let a = i as f32 * std::f32::consts::TAU / 26.0;
        let (x, y) = (it as f32 + a.cos() * REACH, FLOOR as f32 + a.sin() * REACH * 0.24);
        let (x, y) = ((x * 2.0) as i32, (y * 2.0) as i32);
        c.fine(x - 2, y - 1, 5, 3, if near { 0xffe08a } else { 0x8fd0a0 });
        c.fine(x - 1, y - 2, 3, 5, if near { 0xffe08a } else { 0x8fd0a0 });
    }
}

/// What it likes grows where it lives.
fn draw_food(c: &mut Canvas, meeting: &Meeting, th: &Things) {
    let fav = meeting.shy().food;
    let plant = blow(&th.bush[fav][1]);
    c.blit_fx(&plant, 276, FLOOR - 42, false, NIGHT, 0.30, 48);
    if let Some(q) = &meeting.morsel {
        let x = q.x as i32;
        c.ellipse(x, FLOOR + 5, 8, 2, INK, 0.3);
        if !(meeting.mind == Mind::Eat && meeting.left < meeting.span / 3) {
            c.blit(&th.food[q.kind], x - 6, FLOOR - 6, false);
        }
        if q.refused {
            c.text_center(x, FLOOR - 18, "...", DIM);
        }
    }
}

/// The kin. It is painted over the dark, so that its mood can always be read. Returns where its head is.
fn draw_shy(c: &mut Canvas, visit: &Visit, meeting: &Meeting, t: i32) -> i32 {
    let (it, mood) = (meeting.it as i32, meeting.mood(visit.shaded));
    let (fx, bob) = match mood {
        Mood::Afraid => ((t / 2 % 2) * 2 - 1, 0),
        Mood::Busy => (0, (t / 14 % 2) * 2 * (t / 60 % 3 != 0) as i32),
        Mood::Eating => (0, t / 8 % 2 * 2),
        Mood::Coming => (0, t / 7 % 2 * 2),
        Mood::Fond => (0, ((t as f32 * 0.16).sin().abs() * 6.0) as i32),
        _ => (0, 0),
    };
    let away = matches!(mood, Mood::Busy | Mood::Heed);
    let gone = if meeting.done == Some(End::Bolted) {
        visit.veil.map_or(0, |q| (q.0 + 70).max(0)) * 4
    } else {
        0
    };
    let inside = !visit.shaded && meeting.gap() < POOL;
    let x = it - SIZE / 2 + gone;
    c.ellipse(it + gone, FLOOR + 5, 26, 5, INK, 0.4);
    c.org = (fx * 2, 0);
    let s = posed(meeting.kin.kind as usize, mood, SIZE, meeting.kin.gild);
    c.blit_fx(
        &s,
        x,
        FLOOR + 6 - SIZE + 4 - bob - if gone > 0 { gone / 6 % 9 } else { 0 },
        !away && gone == 0,
        NIGHT,
        if inside || mood == Mood::Fond {
            0.0
        } else if visit.shaded {
            0.26
        } else {
            0.12
        },
        SIZE,
    );
    c.org = (0, 0);
    let top = (FLOOR + 10 - SIZE + crown(&s)).max(46);
    moods(c, mood, it, top, t);
    top
}

/// The sign over its head that says how it feels.
fn moods(c: &mut Canvas, mood: Mood, it: i32, top: i32, t: i32) {
    match mood {
        Mood::Heed => {
            mark(c, it + 22, top - 14 - (t / 5) % 2);
        }
        Mood::Look => {
            for i in 0..3 {
                c.fine((it - 40 - i * 5) * RES, (top + 24) * RES + i * 6 - 6, 6, 2, 0xfff0b0);
            }
        }
        Mood::Dazzled => {
            for i in 0..3 {
                let (x, y) = (it - 38, top + 16 + i * 9);
                for q in 0..8 {
                    c.fine(x * RES + q, y * RES + (q - 4) * (i - 1) / 2, 2, 3, 0xffe07a);
                }
            }
        }
        Mood::Afraid => {
            for i in 0..3 {
                let y = (t / 2 + i * 9) % 22;
                let x = it - 26 + i * 25;
                c.fine(x * RES, (top + y) * RES, 3, 6, 0x9fe0ff);
                c.fine(x * RES - 1, (top + y) * RES + 3, 5, 4, 0x9fe0ff);
            }
        }
        Mood::Fond => {
            for i in 0..4 {
                let q = (t + i * 16) % 64;
                heart(c, it - 28 + i * 18 + ((q as f32 * 0.2).sin() * 3.0) as i32, top + 10 - q / 2);
            }
        }
        Mood::Coming | Mood::Eating => {
            if t / 20 % 2 == 0 {
                heart(c, it - 24, top + 2);
            }
        }
        Mood::Busy => {
            if t / 14 % 4 == 0 {
                for i in 0..3 {
                    c.fine((it + 34 + i * 4) * RES, (FLOOR - 4 - i * 3) * RES, 3, 3, 0xd8c890);
                }
            }
        }
    }
}

/// How well it knows your light.
fn sparks(c: &mut Canvas, meeting: &Meeting, top: i32, t: i32) {
    let it = meeting.it as i32;
    let n = meeting.shy().need;
    for i in 0..n {
        let (x, y) = (it * RES - (n - 1) * 13 + i * 26, (top - 7) * RES);
        let lit = i < meeting.sparks;
        if lit && i == meeting.sparks - 1 && meeting.glint < 40 {
            c.ellipse(
                x / RES,
                y / RES - 3,
                5 + meeting.glint / 5,
                5 + meeting.glint / 5,
                GLOW,
                0.4 * (1.0 - meeting.glint as f32 / 40.0),
            );
        }
        for (g, col) in [(1, INK), (0, if lit { 0xb9793f } else { 0x5a5080 })] {
            c.fine(x - 5 - g, y - g, 11 + 2 * g, 5 + 2 * g, col);
        }
        if lit {
            flame(c, x, y - 1, 15, t + i * 7);
        } else {
            c.fine(x, y - 5, 2, 5, 0x5a5080);
        }
    }
}

/// You, with one candle.
fn draw_you(c: &mut Canvas, visit: &Visit, meeting: &Meeting, th: &Things, t: i32) {
    let me = meeting.me as i32;
    let hand = me + 13;
    let step = if meeting.moving > 0 { 1 + (meeting.moving / 11 % 2) as usize } else { 0 };
    c.ellipse(me, FLOOR + 5, 13, 3, INK, 0.4);
    c.blit_fx(&th.hero[step], me - 24, FLOOR - 40, false, NIGHT, if visit.shaded { 0.30 } else { 0.0 }, 48);
    let (gx, gy) = (hand * RES, (FLOOR - 15) * RES - (step > 0) as i32 * 2);
    c.fine(gx - 5, gy - 1, 11, 17, INK);
    c.fine(gx - 4, gy, 9, 15, 0xfff0d0);
    c.fine(gx + 2, gy, 3, 15, 0xd8bc90);
    if visit.shaded {
        c.ellipse(hand, gy / RES - 5, 9, 9, 0xff8a3c, 0.22);
        flame(c, gx, gy - 1, 11, t);
        c.rounded(gx + 3, gy - 19, 12, 23, 5, INK);
        c.rounded(gx + 4, gy - 18, 10, 21, 5, 0xf0a070);
    } else {
        c.ellipse(hand, gy / RES - 6, 13, 13, 0xffe9a0, 0.22);
        flame(c, gx, gy - 1, 23, t);
    }
}

/// The panel below: what to do, or how it ended.
fn draw_advice(c: &mut Canvas, visit: &Visit, meeting: &Meeting) {
    c.panel(2, PANEL, W - 4, H - PANEL - 1);
    if meeting.done == Some(End::Bolted) {
        c.text(14, PANEL + 8, &format!("{} bolts!", meeting.kin.name()), CREAM);
        c.text(14, PANEL + 22, meeting.blame().why(), AMBER);
    } else if meeting.done == Some(End::Won) {
        c.text(14, PANEL + 8, "It leans into the light, and it isn't afraid of it at all.", AMBER);
    } else {
        if visit.teach {
            let h = meeting.hint(visit.shaded);
            c.text(14, PANEL + 7, h.0, CREAM);
            c.text(14, PANEL + 20, h.1, AMBER);
        } else {
            for (i, l) in wrap(meeting.shy().note, 288).iter().take(2).enumerate() {
                c.text(14, PANEL + 7 + i as i32 * 13, l, CREAM);
            }
        }
        c.text(14, PANEL + 35, &legend(visit, meeting), DIM);
    }
}

fn legend(visit: &Visit, meeting: &Meeting) -> String {
    format!(
        "A: {}   B: {}   Up/Down: pouch",
        if visit.shaded { "uncover" } else { "shade" },
        if visit.lit.food[meeting.pick] > 0 {
            ["leave berries", "leave nuts", "leave caps"][meeting.pick]
        } else {
            "none left"
        }
    )
}

fn heart(c: &mut Canvas, x: i32, y: i32) {
    for (r, row) in ["0110110", "1111111", "1111111", "0111110", "0011100", "0001000"].iter().enumerate() {
        for (q, b) in row.bytes().enumerate() {
            if b == b'1' {
                c.fine(x * RES + q as i32 * 2 - 7, y * RES + r as i32 * 2, 2, 2, 0xff9ab0);
            }
        }
    }
}

// ---------------------------------------------------------------------------- the other screens
fn choices(c: &mut Canvas, cur: usize, meeting: bool) {
    c.fade(INK, 0.35);
    c.panel(84, 78, 152, 78);
    c.text_center(160, 87, if meeting { "Shhh." } else { "Leave Candlewood?" }, DIM);
    for (i, s) in ["Keep going", if meeting { "Leave it in peace" } else { "Blow out the candle" }].iter().enumerate() {
        let y = 108 + i as i32 * 21;
        if i == cur {
            c.select(91, y - 4, 138, 18);
        }
        c.text_center(160, y, s, if i == cur { AMBER } else { CREAM });
    }
}

fn draw_friend(c: &mut Canvas, visit: &Visit, who: usize, first: bool, t: i32) {
    let k = visit.kin(who);
    c.fade(NIGHT, 0.55);
    for r in (0..4).rev() {
        c.ellipse(160, 88, 40 + r * 16, 34 + r * 13, GLOW, 0.09);
    }
    let bob = ((t as f32 * 0.1).sin().abs() * 5.0) as i32;
    c.ellipse(160, 134, 34, 6, INK, 0.4);
    c.blit(&posed(k.kind as usize, Mood::Fond, 96, k.gild), 112, 40 - bob, false);
    for i in 0..5 {
        let q = (t + i * 23) % 90;
        heart(c, 104 + i * 28 + ((q as f32 * 0.12).sin() * 4.0) as i32, 118 - q);
    }
    c.panel(20, 150, 280, 80);
    c.text_center(160, 160, &format!("{} is coming with you!", k.name()), AMBER);
    c.text_center(
        160,
        176,
        &format!("Lv {}   {}", k.level, if first { "New in the keeper's book" } else { "An old friend of the book" }),
        CREAM,
    );
    c.text_center(
        160,
        192,
        if visit.full {
            "Your team is full. It will be at the lodge."
        } else {
            "It will be by the stove with the others."
        },
        CREAM,
    );
    c.text_center(160, 212, "A: on you go", DIM);
}

fn draw_book(c: &mut Canvas, b: &Ledger, wood: &Wood, th: &Things) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 6, "The Keeper's Book", AMBER);
    c.text_right(308, 6, &format!("{} of {}", wood.won.count_ones(), SHY.len()), CREAM);
    let up = wood.tonight();
    for (i, s) in SHY.iter().enumerate() {
        let (x, y) = (8 + (i as i32 % 4) * 77, 22 + (i as i32 / 4) * 50);
        c.panel(x, y, 73, 47);
        if i == b.cur {
            c.select(x + 4, y + 4, 65, 39);
        }
        let (met, won) = (wood.met >> i & 1 == 1, wood.won >> i & 1 == 1);
        c.blit_fx(
            &kin::art::sprite(s.kind, 38),
            x + 17,
            y + 4,
            false,
            if met { 0x2c2350 } else { 0x171030 },
            if won {
                0.0
            } else if met {
                0.55
            } else {
                1.0
            },
            38,
        );
        if won {
            heart(c, x + 63, y + 7);
        }
        if up.contains(&(i / 2)) {
            flame(c, (x + 10) * RES, (y + 38) * RES, 13, 7);
            c.fine((x + 10) * RES - 3, (y + 38) * RES, 7, 8, 0xfff0d0);
        }
    }
    c.panel(8, 174, 304, 50);
    let s = &SHY[b.cur];
    let (met, fed) = (wood.met >> b.cur & 1 == 1, (wood.fed | wood.won) >> b.cur & 1 == 1);
    c.text(18, 181, if met { SPECIES[s.kind].name } else { "Not met yet" }, AMBER);
    c.text_right(302, 181, GLADES[b.cur / 2], DIM);
    c.text(18, 194, if met { s.note } else { "Somebody lives here. Go and see." }, CREAM);
    if fed {
        c.blit(&th.food[s.food], 18, 206, false);
        c.text(33, 208, &format!("Likes {}", FOODS[s.food].to_lowercase()), CREAM);
    } else {
        c.text(18, 208, if met { "Nobody knows what it likes." } else { "" }, DIM);
    }
    c.text(12, 227, "Candles mark who is awake now.   B: close", DIM);
}

pub fn draw(c: &mut Canvas, i: &Inside, wood: &Wood, hero: &[[Sprite; 3]; 3], t: u64) {
    let t = t as i32;
    THINGS.with(|th| {
        let mut th = th.borrow_mut();
        let th = th.get_or_insert_with(Things::new);
        let v = match i {
            Inside::Book(b) => return draw_book(c, b, wood, th),
            Inside::Walk(v) => v,
        };
        match &v.stage {
            Stage::Walk => draw_glade(c, v, hero, th, t),
            Stage::Meet(m) => {
                warm(m.kin.kind as usize, SIZE, m.kin.gild);
                draw_meeting(c, v, m, hero, th, t);
            }
            Stage::Friend(who, first) => {
                draw_glade(c, v, hero, th, t);
                draw_friend(c, v, *who, *first, t);
            }
        }
        if let Some(cur) = v.pause {
            choices(c, cur, matches!(v.stage, Stage::Meet(_)));
        }
        if let Some((q, _)) = v.veil {
            if q > 0 {
                c.fade(NIGHT, 1.0 - (q - 12).abs() as f32 / 12.0);
            }
        }
    });
}
