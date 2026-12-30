//! What stands about indoors in the desert: the city under the Dry Reach, the Well House, and the yards of the Halfway House.
use super::{
    art::all,
    desert_art::{BRASS, WARM},
    halfway::{yard_of, RAKED_SAND},
    hours::lies_here,
    wellhouse::{bucket_here, landing_at},
};
use crate::engine::gfx::*;
use crate::flags::desert::*;
use crate::game::Game;
use crate::world::maps::*;
use crate::world::tiles::{hash, T};

const STONE: Rgb = 0xe0b078;
const SHADE: Rgb = 0xa8704c;
const WOOD: Rgb = 0x9a6a48;
const PALE_WOOD: Rgb = 0xd0a070;
const SAND: Rgb = 0xf0d4a4;
const NIGHT: Rgb = 0x3f4a8a;
/// The ropes of the Well House, in the order of `wellhouse::COLOURS`.
const ROPES: [Rgb; 4] = [0xe0523f, 0x4a8ad8, 0x4fa860, 0xf0c040];

/// The late lamp, and daylight on the sills of the sun doors.
pub(super) fn lights(g: &Game, c: &mut Canvas, t: i32) {
    if g.map != EVERNOON {
        return;
    }
    let breath = ((t as f32 * 0.05).sin() * 2.0) as i32;
    for (x, y) in all(g, 'Z') {
        c.glow(x * T + 8, y * T, 52 + breath, WARM, 0.8);
    }
    if g.sun_up() {
        for (x, y) in all(g, 'A') {
            c.glow(x * T + 8, y * T + 8, 26, 0xfff0b0, 0.6);
        }
    }
}

// ---------------------------------------------------------------- Evernoon

pub(super) fn sun_door(g: &Game, c: &mut Canvas, spot: (i32, i32), _: i32) {
    stone_door(c, g.sun_door_open(spot), 0xf0b030, |c, x, y| {
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::TAU / 8.0;
            c.fine(x + (angle.cos() * 9.0) as i32 - 1, y + (angle.sin() * 9.0) as i32 - 1, 3, 3, 0xf0b030);
        }
        c.rounded(x - 6, y - 6, 12, 12, 6, 0xf0b030);
        c.rounded(x - 4, y - 4, 6, 6, 3, 0xffe890);
    });
}

pub(super) fn moon_door(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    stone_door(c, !g.sun_up(), NIGHT, |c, x, y| {
        c.rounded(x - 8, y - 8, 16, 16, 8, NIGHT);
        c.rounded(x - 2, y - 9, 12, 13, 6, STONE);
        c.fine(x - 6, y - 4, 2, 6, 0xb0b8f0);
    });
}

/// A slab with a sign on it, or, when it's open, only its sill with a stripe in the sign's colour.
fn stone_door(c: &mut Canvas, open: bool, own: Rgb, sign: impl Fn(&mut Canvas, i32, i32)) {
    if open {
        c.fine(0, 0, 32, 32, 0x6a4438);
        c.fine(3, 3, 26, 26, mix(STONE, own, 0.35));
        c.fine(3, 3, 26, 2, 0xfff0d0);
        c.fine(13, 13, 6, 6, own);
        return;
    }
    c.fine(0, -10, 32, 42, INK);
    c.fine(2, -8, 28, 38, STONE);
    c.fine(2, -8, 28, 3, 0xffe0b0);
    c.fine(26, -5, 4, 35, SHADE);
    c.fine(2, 26, 28, 4, SHADE);
    sign(c, 15, 9);
}

pub(super) fn pillar(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 11, 4, INK, 0.35);
    c.rounded(2, -38, 28, 64, 5, INK);
    c.fine(4, -36, 24, 60, STONE);
    c.fine(6, -36, 4, 60, 0xffe0b0);
    c.fine(22, -36, 6, 60, SHADE);
    for y in [-40, 18] {
        c.rounded(-1, y, 34, 11, 3, INK);
        c.rounded(1, y + 2, 30, 7, 2, STONE);
        c.fine(1, y + 2, 30, 2, 0xffe0b0);
    }
    for x in [-2, 28] {
        c.fine(x, -14, 7, 4, INK);
        c.fine(x + 1, -18, 4, 5, INK);
    }
}

/// The great invention of a city that had never needed one.
pub(super) fn stone_bed(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 15, 15, 4, INK, 0.35);
    c.rounded(-8, -20, 48, 50, 5, INK);
    c.rounded(-6, -18, 44, 46, 4, STONE);
    c.fine(-6, -18, 44, 4, 0xffe0b0);
    c.rounded(-2, -13, 36, 14, 6, 0xf6f0e4);
    c.rounded(2, -11, 28, 5, 2, 0xffffff);
    c.rounded(-4, 0, 40, 21, 4, INK);
    c.rounded(-3, 1, 38, 19, 3, 0x4f8fa0);
    for x in (0..34).step_by(9) {
        c.fine(x, 1, 3, 19, 0xf0c860);
    }
    c.fine(-3, 1, 38, 4, 0xf6f0e4);
    c.fine(4, 23, 24, 1, SHADE);
}

/// One of the three pictures. The people in them are six pixels high.
pub(super) fn picture(_: &Game, c: &mut Canvas, which: i32, t: i32) {
    c.rounded(-18, -36, 68, 60, 4, INK);
    c.rounded(-16, -34, 64, 56, 3, BRASS);
    let sky = [0xffd870, 0xffb850, 0x5a5a98][which as usize];
    c.fine(-12, -30, 56, 48, sky);
    let person = |c: &mut Canvas, x: i32, y: i32, coat: Rgb| {
        c.fine(x, y, 4, 6, coat);
        c.fine(x, y - 4, 4, 4, 0x8a5a40);
    };
    let coats = [RED, 0x3f7ab0, 0x5f9a68, 0xb070a0];
    if which < 2 {
        for i in 0..10 {
            let (x, y) = (-9 + i % 5 * 11, -27 + i / 5 * 9);
            c.rounded(x, y, 7, 7, 3, 0xff8a3a);
            c.fine(x + 2, y + 2, 1, 1, INK);
            c.fine(x + 4, y + 2, 1, 1, INK);
        }
        for i in 0..5 {
            let x = -10 + i * 11;
            c.fine(x, -4, 9, 12, STONE);
            c.fine(x + 3, -7, 3, 3, 0xfff8d0);
        }
        c.fine(-12, 8, 56, 10, SHADE);
        for i in 0..4 {
            let hop = if which == 0 { i % 2 * 3 } else { 0 };
            person(c, -6 + i * 13, 9 - hop, coats[i as usize]);
            if which == 1 {
                c.fine(-6 + i * 13, 6, 4, 2, 0xe0402f);
            }
        }
        if which == 1 {
            c.fine(19, 1, 6, 7, 0x7a8a98);
        }
        return;
    }
    // Hills, people with pillows, and a black sky that isn't finished.
    c.fine(-12, -30, 40, 13, 0x05030c);
    c.fine(28, -24, 3, 9, PALE_WOOD);
    for x in 0..56 {
        let hill = 6 + ((x as f32 * 0.12).sin() * 4.0) as i32;
        c.fine(x - 12, hill, 1, 18 - hill, SHADE);
    }
    for i in 0..4 {
        person(c, 2 + i * 10, 5 - i, coats[i as usize]);
        c.fine(6 + i * 10, 5 - i, 4, 3, 0xffffff);
    }
    c.fine(-10, 8, 8, 5, STONE);
    c.fine(-7, 4, 3, 4, if t / 30 % 4 == 0 { 0xfff8d0 } else { 0xffd36b });
}

const RED: Rgb = 0xd0583f;

/// A small lamp on a stone step. In all of Evernoon it is the only thing that isn't dusty.
pub(super) fn late_lamp(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 15, 14, 4, INK, 0.35);
    c.rounded(-6, 12, 44, 17, 3, INK);
    c.rounded(-4, 14, 40, 13, 2, STONE);
    c.fine(-4, 14, 40, 3, 0xffe0b0);
    c.rounded(8, 5, 16, 9, 3, INK);
    c.rounded(10, 7, 12, 6, 2, BRASS);
    c.rounded(6, -12, 20, 20, 8, INK);
    c.rounded(8, -10, 16, 16, 7, 0xffd86a);
    let tall = 9 + (t / 12) % 3 / 2;
    c.rounded(13, 4 - tall, 6, tall, 3, 0xfffbe0);
    c.fine(12, -16, 8, 5, INK);
    c.rounded(10, -22, 12, 9, 5, INK);
    c.rounded(12, -20, 8, 5, 3, 0x3a3444);
}

/// Nooning's bucket over the dark water, coming out of a hole in the roof.
pub(super) fn bucket(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    let sway = ((t as f32 * 0.025).sin() * 2.0).round() as i32;
    c.ellipse(8 + sway / 2, 12, 8, 2, INK, 0.4);
    c.rounded(-4, -40, 40, 14, 6, INK);
    c.rounded(0, -37, 32, 9, 4, 0x8ab8c8);
    c.fine(24, -39, 9, 6, STONE);
    c.fine(15, -30, 3, 24, INK);
    c.fine(16, -30, 1, 24, 0xe0c080);
    pail(c, 16 + sway, -8, None);
}

/// A bucket, from its handle down. On some there's a band, in the rope's colour or white.
fn pail(c: &mut Canvas, x: i32, y: i32, band: Option<Rgb>) {
    c.fine(x - 9, y, 2, 9, INK);
    c.fine(x + 8, y, 2, 9, INK);
    c.fine(x - 8, y - 1, 17, 2, INK);
    for row in 0..18 {
        let half = 11 - row / 5;
        c.fine(x - half - 1, y + 7 + row, half * 2 + 3, 1, INK);
    }
    for row in 0..14 {
        let half = 10 - row / 5;
        let colour = match (row, band) {
            (5..=8, Some(band)) => band,
            (0..=1, _) => 0xf0cfa4,
            _ => PALE_WOOD,
        };
        c.fine(x - half, y + 9 + row, half * 2 + 1, 1, colour);
        c.fine(x + half - 3, y + 9 + row, 3, 1, ramp(colour, 1));
    }
}

// ---------------------------------------------------------------- the Well House

/// Where a bucket stops: a rope down the wall, and the bucket, if it's here.
pub(super) fn landing(g: &Game, c: &mut Canvas, spot: (i32, i32), t: i32) {
    let Some(landing) = landing_at(spot) else { return };
    let rope = ROPES[landing.rope];
    c.rounded(-1, -30, 34, 58, 8, INK);
    c.rounded(1, -28, 30, 54, 7, 0x2a1c2c);
    c.fine(14, -28, 4, 34, INK);
    c.fine(15, -28, 2, 34, rope);
    c.rounded(8, -34, 16, 11, 5, INK);
    c.rounded(10, -32, 12, 7, 3, rope);
    if landing.partner {
        c.fine(10, -30, 12, 3, 0xffffff);
    }
    if bucket_here(g, landing) {
        let sway = ((t as f32 * 0.03 + spot.0 as f32).sin() * 1.3).round() as i32;
        pail(c, 16 + sway, 0, Some(if landing.partner { 0xffffff } else { rope }));
        c.fine(6 + sway, 10, 21, 2, rope);
    } else {
        // Only the hook, and the dark.
        c.fine(12, 6, 8, 3, INK);
        c.fine(13, 6, 6, 2, mix(rope, INK, 0.4));
        c.fine(3, 22, 26, 4, 0x120a14);
    }
    c.fine(-1, 26, 34, 4, SHADE);
}

pub(super) fn well_head(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 18, 5, INK, 0.35);
    c.rounded(-14, -6, 60, 36, 14, INK);
    c.rounded(-12, -4, 56, 32, 12, STONE);
    for i in 0..5 {
        c.fine(-9 + i * 11, 10 + i % 2 * 8, 9, 2, SHADE);
    }
    c.rounded(-7, -2, 46, 12, 6, 0x1f1626);
    for x in [-14, 40] {
        c.fine(x, -44, 6, 52, INK);
        c.fine(x + 2, -42, 2, 48, WOOD);
    }
    c.fine(-14, -46, 60, 9, INK);
    c.fine(-12, -44, 56, 5, PALE_WOOD);
    c.rounded(8, -48, 16, 13, 4, INK);
    c.rounded(10, -46, 12, 9, 3, 0xe0c080);
    c.fine(15, -36, 2, 36, 0xe0c080);
    if g.flags[WELL_LIT] {
        c.ellipse(8, 1, 9, 2, WARM, 0.35);
    }
}

// ---------------------------------------------------------------- the Halfway House

/// Raked sand, with a footprint where somebody has been.
pub(super) fn raked_sand(g: &Game, c: &mut Canvas, (x, y): (i32, i32), _: i32) {
    let trodden = g.flags[RAKED + yard_of(y)] || g.desert.tracks.contains(&(x, y));
    let sand = if trodden { mix(SAND, 0xc88860, 0.35) } else { SAND };
    c.fine(0, 0, 32, 32, sand);
    for line in 0..4 {
        let row = 3 + line * 8;
        c.fine(0, row, 32, 2, mix(sand, SHADE, if trodden { 0.12 } else { 0.4 }));
        c.fine(0, row + 2, 32, 1, mix(sand, 0xffffff, 0.5));
    }
    if trodden {
        for (dx, dy) in [(8, 5), (18, 16)] {
            c.rounded(dx, dy, 7, 10, 3, mix(sand, SHADE, 0.75));
            c.rounded(dx + 1, dy + 8, 5, 4, 2, mix(sand, SHADE, 0.75));
        }
    }
    // Wooden edging where the yard stops.
    let sand_at =
        |dx: i32, dy: i32| lies_here(g, x + dx, y + dy, &RAKED_SAND) || g.this_map().raw(x + dx, y + dy) == '@';
    let edges = [(-1, 0, 0, 0, 3, 32), (1, 0, 29, 0, 3, 32), (0, -1, 0, 0, 32, 3), (0, 1, 0, 29, 32, 3)];
    for (dx, dy, left, top, wide, tall) in edges {
        if !sand_at(dx, dy) {
            c.fine(left, top, wide, tall, WOOD);
        }
    }
}

pub(super) fn yard_stone(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    c.fine(0, 0, 32, 32, SAND);
    for ring in [16, 12] {
        c.rounded(16 - ring, 18 - ring * 3 / 4, ring * 2, ring * 3 / 2, ring * 3 / 4, mix(SAND, SHADE, 0.4));
        c.rounded(18 - ring, 20 - ring * 3 / 4, ring * 2 - 4, ring * 3 / 2 - 4, ring * 3 / 4 - 2, SAND);
    }
    let tall = 20 + (hash(tx, ty) % 8) as i32;
    c.rounded(4, 26 - tall, 25, tall, 10, INK);
    c.rounded(6, 28 - tall, 21, tall - 4, 8, 0x9a8a94);
    c.rounded(8, 29 - tall, 11, 6, 3, 0xc4b4bc);
    c.rounded(16, 20, 10, 5, 2, 0x7a6a78);
}

pub(super) fn yard_gate(g: &Game, c: &mut Canvas, (_, y): (i32, i32), _: i32) {
    c.fine(-4, -20, 7, 48, INK);
    c.fine(29, -20, 7, 48, INK);
    c.fine(-2, -18, 3, 44, PALE_WOOD);
    c.fine(31, -18, 3, 44, PALE_WOOD);
    if g.flags[RAKED + yard_of(y)] {
        return;
    }
    for (row, tall) in [(-8, 7), (12, 7)] {
        c.fine(2, row, 28, tall, INK);
        c.fine(2, row + 2, 28, tall - 4, PALE_WOOD);
    }
    for x in [5, 13, 21] {
        c.fine(x, -14, 6, 40, INK);
        c.fine(x + 2, -12, 2, 36, WOOD);
    }
    c.rounded(10, -6, 13, 10, 3, INK);
    c.rounded(12, -4, 9, 6, 2, BRASS);
}

pub(super) fn one_chair(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.35);
    let chair = |c: &mut Canvas, x: i32| {
        c.fine(x + 4, -16, 24, 44, INK);
        c.fine(x + 6, -14, 20, 24, 0x4a7ab0);
        c.fine(x + 9, -11, 14, 16, 0x6a9ad0);
        c.rounded(x + 2, 7, 28, 11, 3, INK);
        c.rounded(x + 4, 9, 24, 7, 2, 0x6a9ad0);
        c.fine(x + 9, 18, 14, 10, 0x2a2438);
    };
    if g.flags[SANDS_LIT] {
        chair(c, -26);
        chair(c, 0);
        c.rounded(5, 3, 22, 8, 4, INK);
        c.rounded(7, 4, 18, 6, 3, 0xe0584a);
        return;
    }
    chair(c, 0);
    if !g.flags[ASKED] {
        c.fine(9, -3, 14, 10, INK);
        c.fine(10, -2, 12, 8, 0xf4ecd8);
    }
}
