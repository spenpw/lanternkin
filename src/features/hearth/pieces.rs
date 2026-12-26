//! Everything that can stand in the player's cottage: what it is, where it comes from and what it looks like.
use crate::engine::gfx::*;
use crate::game::Game;
use crate::world::maps::{F_BEACON, F_END};

pub(super) enum From {
    /// The carpenter makes it, for this many coins.
    Shop(i32),
    /// There is one of it, for whoever has done this.
    Won(fn(&Game) -> bool),
}

use From::*;

pub(super) struct Piece {
    pub name: &'static str,
    pub about: &'static str,
    pub from: From,
    /// Lies on the floor, so people walk over it and other things stand on it.
    pub flat: bool,
    /// The canvas starts at its tile, which is 16 across. Also given: the time in frames.
    pub draw: fn(&Game, &mut Canvas, i32),
}

const fn made(name: &'static str, price: i32, about: &'static str, draw: fn(&Game, &mut Canvas, i32)) -> Piece {
    Piece { name, about, from: Shop(price), flat: false, draw }
}

const fn rug(name: &'static str, about: &'static str, draw: fn(&Game, &mut Canvas, i32)) -> Piece {
    Piece { name, about, from: Shop(60), flat: true, draw }
}

const fn won(
    name: &'static str,
    about: &'static str,
    by: fn(&Game) -> bool,
    draw: fn(&Game, &mut Canvas, i32),
) -> Piece {
    Piece { name, about, from: Won(by), flat: false, draw }
}

pub(super) const N: usize = 23;
pub(super) const RUG: usize = 0;
pub(super) const TABLE: usize = 2;
pub(super) const STOOL: usize = 3;
pub(super) const CLOCK: usize = 8;

const WOOD: Rgb = 0xa8703f;
const DARK_WOOD: Rgb = 0x7a4a34;

/// Saves know them by their place here, so new ones go at the end.
pub(super) static PIECES: [Piece; N] = [
    rug("Red rug", "One square of it. Lay several side by side for a big one.", |_, c, _| {
        draw_rug(c, 0xb0485a)
    }),
    rug("Blue rug", "One square of it, the colour of the evening.", |_, c, _| draw_rug(c, 0x4a68a8)),
    made("Table", 150, "Seats four, or one with a lot of tea.", |_, c, _| {
        shadow(c, 8);
        for x in [2, 12] {
            c.rect(x, 8, 2, 7, mix(DARK_WOOD, INK, 0.3));
        }
        slab(c, 0, 1, 16, 9, WOOD);
        c.ellipse(8, 5, 3, 2, 0xf4f0e8, 1.0);
        c.ellipse(8, 5, 2, 1, 0x9a5a38, 1.0);
    }),
    made("Stool", 80, "Three legs, so it never wobbles.", |_, c, _| {
        shadow(c, 6);
        for x in [4, 7, 10] {
            c.rect(x, 9, 2, 5, mix(DARK_WOOD, INK, 0.3));
        }
        disc(c, 8, 8, 5, 3, WOOD);
    }),
    made("Armchair", 300, "You sit down for a minute, and it's evening.", |_, c, _| {
        shadow(c, 8);
        slab(c, 1, -4, 14, 14, 0x5f8a6a);
        slab(c, 3, 5, 10, 7, 0x7aa884);
        slab(c, 0, 2, 4, 11, 0x5f8a6a);
        slab(c, 12, 2, 4, 11, 0x5f8a6a);
        c.rect(2, 13, 2, 2, DARK_WOOD);
        c.rect(12, 13, 2, 2, DARK_WOOD);
    }),
    made("Bookcase", 350, "Comes with books. Most of them are about moths.", |_, c, _| {
        shadow(c, 8);
        slab(c, 0, -12, 16, 26, DARK_WOOD);
        for shelf in 0..3 {
            let y = -10 + shelf * 8;
            c.rect(2, y, 12, 6, mix(DARK_WOOD, INK, 0.6));
            for book in 0..6 {
                let tint = [0xc8584f, 0x4f8a9a, 0xd8a848, 0x6a8a4f, 0x8a6ab0][((book * 3 + shelf * 2) % 5) as usize];
                let tall = 4 + (book + shelf) % 3;
                c.rect(2 + book * 2, y + 6 - tall.min(6), 2, tall.min(6), tint);
                c.rect(3 + book * 2, y + 6 - tall.min(6), 1, tall.min(6), mix(tint, INK, 0.25));
            }
        }
    }),
    made("Tall fern", 120, "It only wants to be talked to on Tuesdays.", |_, c, t| {
        shadow(c, 6);
        for (i, (dx, dy)) in [(-7, -5), (-4, -11), (0, -13), (4, -11), (7, -5)].into_iter().enumerate() {
            let sway = ((t as f32 * 0.03 + i as f32).sin() * 0.8) as i32;
            for k in 0..=6 {
                let (x, y) = (8 + (dx + sway) * k / 6, 6 + dy * k / 6 + k * k / 12);
                c.ellipse(x, y, 2, 1, if i % 2 == 0 { 0x3f8a50 } else { 0x5fa860 }, 1.0);
            }
        }
        pot(c, 0xb8683f);
    }),
    made("Flower vase", 90, "Fresh every morning. The kin see to that.", |_, c, _| {
        shadow(c, 5);
        for (x, y, tint) in [(4, -2, 0xf090a8), (8, -5, 0xffd060), (12, -2, 0xa890e8)] {
            for k in 0..6 {
                c.rect(x + (8 - x) * k / 6, y + k * 7 / 6, 1, 2, 0x4f9a58);
            }
            c.ellipse(x, y, 3, 3, INK, 1.0);
            c.ellipse(x, y, 2, 2, tint, 1.0);
            c.rect(x, y, 1, 1, 0xfff6cc);
        }
        disc(c, 8, 9, 4, 5, 0x6f9fc8);
        c.rect(6, 4, 5, 2, 0x9fc4e0);
    }),
    made("Tall clock", 600, "It knows how long it is until the lamps are lit. Ask it.", |g, c, t| {
        shadow(c, 6);
        slab(c, 3, -16, 11, 30, DARK_WOOD);
        c.ellipse(8, -10, 4, 4, INK, 1.0);
        c.ellipse(8, -10, 3, 3, 0xfff2d0, 1.0);
        // One turn of the hand is one whole day.
        let angle = g.sun() * std::f32::consts::TAU;
        for k in 0..3 {
            c.rect(8 + (angle.sin() * k as f32) as i32, -10 - (angle.cos() * k as f32) as i32, 1, 1, INK);
        }
        c.rect(6, -4, 5, 14, mix(DARK_WOOD, INK, 0.6));
        let swing = ((t as f32 * 0.07).sin() * 1.6).round() as i32;
        c.rect(8 + swing / 2, -4, 1, 8, 0xc89a40);
        c.ellipse(8 + swing, 5, 1, 1, 0xffd060, 1.0);
    }),
    made("Kin basket", 200, "Round, soft and never empty for long.", |_, c, _| {
        shadow(c, 8);
        disc(c, 8, 9, 8, 5, 0xc89a5c);
        disc(c, 8, 7, 6, 3, 0xd8707a);
        for x in 0..5 {
            c.rect(2 + x * 3, 11, 1, 2, 0x8a6038);
        }
    }),
    made("Fish bowl", 450, "Nobody caught this one. It asked to come.", |_, c, t| {
        shadow(c, 7);
        slab(c, 2, 9, 12, 5, WOOD);
        c.ellipse(8, 2, 8, 7, INK, 1.0);
        c.ellipse(8, 2, 7, 6, 0x9fd4ec, 1.0);
        c.ellipse(8, 4, 6, 4, 0x5fa8d8, 1.0);
        c.ellipse(8, 7, 4, 1, 0xe8d8a0, 1.0);
        let at = 8 + ((t as f32 * 0.03).sin() * 3.5) as i32;
        let tail = if (t as f32 * 0.03).cos() > 0.0 { -3 } else { 3 };
        c.ellipse(at + tail, 3, 1, 1, 0xe87838, 1.0);
        c.ellipse(at, 3, 2, 1, 0xff9848, 1.0);
        c.rect(5, -2, 2, 1, 0xffffff);
    }),
    made("Floor lamp", 250, "A paper lantern that has settled down.", |_, c, t| {
        shadow(c, 5);
        c.rect(7, -4, 2, 17, DARK_WOOD);
        c.rect(4, 13, 8, 2, DARK_WOOD);
        lantern(c, 0xffc860, t);
    }),
    made("Drawers", 280, "The bottom one sticks. They always do.", |_, c, _| {
        shadow(c, 8);
        slab(c, 0, -2, 16, 16, WOOD);
        for y in [1, 5, 9] {
            c.rect(2, y, 12, 3, mix(WOOD, INK, 0.35));
            c.rect(2, y, 12, 2, mix(WOOD, 0xffe0b0, 0.2));
            c.rect(7, y + 1, 2, 1, 0xffd060);
        }
    }),
    made("Globe", 700, "All of Tarnholm, and a great deal of sea.", |_, c, t| {
        shadow(c, 6);
        c.rect(7, 7, 2, 6, DARK_WOOD);
        c.rect(4, 13, 8, 2, DARK_WOOD);
        c.ellipse(8, 0, 8, 8, 0xc89a40, 1.0);
        c.ellipse(8, 0, 7, 7, INK, 1.0);
        c.ellipse(8, 0, 6, 6, 0x4f90c8, 1.0);
        let turn = t / 12 % 24 - 12;
        for (dx, dy, r) in [(0, -2, 3), (4, 2, 2), (-14, 1, 3)] {
            let x = turn + dx;
            if x.abs() < 5 {
                c.ellipse(8 + x, dy, r.min(6 - x.abs()), r - 1, 0x6fae60, 1.0);
            }
        }
        c.ellipse(5, -3, 1, 1, 0xffffff, 0.8);
    }),
    won(
        "Sea-glass lantern",
        "Blown by you. The first good one.",
        |g| g.village.glass >= 120,
        |_, c, t| glass(c, 0x70d0d8, t),
    ),
    won(
        "Rose-glass lantern",
        "Blown by you, on a very good day.",
        |g| g.village.glass >= 200,
        |_, c, t| glass(c, 0xf08aa8, t),
    ),
    won(
        "Prism lantern",
        "Blown by you. The glazier still talks about it.",
        |g| g.village.glass >= 270,
        |_, c, t| glass(c, [0xf08aa8, 0xffd070, 0x90e090, 0x80b8ff, 0xc090f0][(t / 50 % 5) as usize], t),
    ),
    won(
        "Golden fish",
        "For measuring every fish there is.",
        |g| g.village.caught() == 15,
        |_, c, _| {
            plinth(c);
            c.ellipse(8, 0, 7, 4, INK, 1.0);
            c.ellipse(8, 0, 6, 3, 0xffc840, 1.0);
            for k in 0..4 {
                c.rect(-k / 2, -k, 2, k * 2 + 1, 0xe0a030);
            }
            c.ellipse(9, -1, 3, 1, 0xfff0a0, 1.0);
            c.rect(11, -1, 1, 1, INK);
            c.rect(7, 4, 2, 4, 0xc08a30);
        },
    ),
    won(
        "Lily cup",
        "All three Lily Dash cups, melted into one.",
        |g| g.village.wins.iter().all(|w| *w > 0),
        |_, c, _| {
            plinth(c);
            c.ellipse(8, -3, 8, 3, INK, 1.0);
            c.ellipse(8, -3, 7, 2, 0xc8d4e0, 1.0);
            c.ellipse(8, 0, 6, 5, INK, 1.0);
            c.ellipse(8, 0, 5, 4, 0xe4ecf4, 1.0);
            c.rect(3, -4, 11, 2, 0xf8fcff);
            c.ellipse(9, 1, 2, 3, 0xb0bccc, 1.0);
            c.rect(7, 4, 2, 4, 0xb0bccc);
        },
    ),
    won(
        "Little Moss Light",
        "The beacon of Mossmere, small enough to dust.",
        |g| g.flags[F_BEACON],
        |_, c, t| beacon(c, 0x70b860, t),
    ),
    won(
        "Little Kiln Light",
        "The beacon of Kilnrow. It's a bit warm.",
        |g| g.flags[F_BEACON + 1],
        |_, c, t| beacon(c, 0xe07840, t),
    ),
    won(
        "Little Salt Light",
        "The beacon of Saltspire. Smells of the sea.",
        |g| g.flags[F_BEACON + 2],
        |_, c, t| beacon(c, 0x60a8e0, t),
    ),
    won(
        "Little lighthouse",
        "The Tallow Light, as you left it: shining.",
        |g| g.flags[F_END],
        |_, c, t| {
            plinth(c);
            for k in 0..18 {
                let half = 3 + k / 6;
                c.rect(8 - half - 1, -10 + k, half * 2 + 2, 1, INK);
                c.rect(8 - half, -10 + k, half * 2, 1, if k / 4 % 2 == 0 { 0xf4f0e8 } else { 0xc8584f });
            }
            let pulse = 0.2 + 0.1 * (t as f32 * 0.05).sin();
            c.ellipse(8, -13, 12, 10, 0xffe090, pulse);
            c.rect(4, -16, 8, 6, INK);
            c.rect(5, -15, 6, 4, 0xfff0a0);
            c.rect(3, -18, 10, 2, 0xc8584f);
        },
    ),
];

// ---------------------------------------------------------------------------- what they are drawn with
fn shadow(c: &mut Canvas, half: i32) {
    c.ellipse(8, 14, half, 2, INK, 0.3);
}

/// A box with a light upper edge and a dark lower one.
fn slab(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, tint: Rgb) {
    c.rect(x, y, w, h, mix(tint, INK, 0.7));
    c.fine(x * 2 + 1, y * 2 + 1, w * 2 - 2, h * 2 - 2, ramp(tint, 1));
    c.fine(x * 2 + 1, y * 2 + 1, w * 2 - 3, h * 2 - 4, tint);
    c.fine(x * 2 + 1, y * 2 + 1, w * 2 - 3, 2, ramp(tint, 3));
}

fn disc(c: &mut Canvas, x: i32, y: i32, rx: i32, ry: i32, tint: Rgb) {
    c.ellipse(x, y, rx, ry, mix(tint, INK, 0.7), 1.0);
    c.ellipse(x, y, rx - 1, ry - 1, tint, 1.0);
    c.ellipse(x - rx / 4, y - ry / 3, rx / 2, (ry / 3).max(1), ramp(tint, 3), 0.8);
}

fn pot(c: &mut Canvas, tint: Rgb) {
    slab(c, 4, 6, 8, 8, tint);
    slab(c, 3, 5, 10, 3, tint);
}

fn draw_rug(c: &mut Canvas, tint: Rgb) {
    c.rect(0, 0, 16, 16, tint);
    c.fine(2, 2, 28, 28, ramp(tint, 3));
    c.fine(4, 4, 24, 24, tint);
    for k in 0..5 {
        c.rect(8 - k / 2 - 1, 5 + k, k / 2 * 2 + 2, 1, 0xffd890);
        c.rect(8 - (4 - k) / 2 - 1, 7 + k, (4 - k) / 2 * 2 + 2, 1, 0xffd890);
    }
}

fn plinth(c: &mut Canvas) {
    shadow(c, 7);
    slab(c, 2, 8, 12, 6, 0x6a5a8a);
}

fn lantern(c: &mut Canvas, tint: Rgb, t: i32) {
    let pulse = 0.16 + 0.05 * (t as f32 * 0.05).sin();
    c.ellipse(8, -8, 14, 14, tint, pulse);
    c.ellipse(8, -8, 6, 7, INK, 1.0);
    c.ellipse(8, -8, 5, 6, tint, 1.0);
    c.ellipse(8, -7, 3, 4, 0xfff6d0, 0.7);
    c.rect(5, -15, 6, 2, DARK_WOOD);
    c.rect(5, -2, 6, 2, DARK_WOOD);
}

/// A glass lantern on a hook of its own.
fn glass(c: &mut Canvas, tint: Rgb, t: i32) {
    shadow(c, 6);
    c.rect(1, -16, 2, 30, DARK_WOOD);
    c.rect(0, 13, 9, 2, DARK_WOOD);
    c.rect(1, -17, 9, 2, DARK_WOOD);
    c.rect(9, -15, 1, 4, 0xc8c0d0);
    let pulse = 0.18 + 0.06 * (t as f32 * 0.04).sin();
    c.ellipse(9, -4, 14, 14, tint, pulse);
    c.ellipse(9, -4, 6, 7, mix(tint, INK, 0.65), 1.0);
    c.ellipse(9, -4, 5, 6, mix(tint, 0xffffff, 0.2), 1.0);
    c.ellipse(9, -2, 2, 3, 0xfff6d0, 0.9);
    c.ellipse(7, -7, 1, 2, 0xffffff, 0.9);
}

fn beacon(c: &mut Canvas, tint: Rgb, t: i32) {
    plinth(c);
    slab(c, 5, 1, 6, 7, 0x9a90a8);
    disc(c, 8, 0, 6, 3, 0x8a7a58);
    c.ellipse(8, -6, 11, 11, tint, 0.2);
    let lick = t / 9 % 3;
    for (x, tall) in [(6, 5), (8, 8), (10, 5)] {
        let tall = tall + (lick + x) % 3;
        c.ellipse(x, -tall / 2 - 1, 2, tall / 2, tint, 1.0);
        c.ellipse(x, -tall / 3 - 1, 1, tall / 3, 0xfff0a8, 1.0);
    }
}
