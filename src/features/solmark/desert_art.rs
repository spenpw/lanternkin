//! What stands about in the great desert: awnings, posts, boats with no water under them, the caravan, and a railway station
//! that is waiting for its railway. What is under the sand is in `evernoon_art.rs`.
use super::{art::all, hours::bud_here};
use crate::engine::gfx::*;
use crate::flags::desert::*;
use crate::game::{Figure, Game};
use crate::world::maps::*;
use crate::world::tiles::{hash, T};

const WOOD: Rgb = 0x9a6a48;
const DARK_WOOD: Rgb = 0x6d4633;
const PALE_WOOD: Rgb = 0xd0a070;
pub(super) const BRASS: Rgb = 0xd0a048;
const CANVAS: Rgb = 0xf6ecd4;
const BLUE: Rgb = 0x3f7ab0;
const RED: Rgb = 0xd0583f;
const PAPER: Rgb = 0xf4ecd8;
const SAND: Rgb = 0xe4ac7c;
const STONE: Rgb = 0xd8a878;
/// Lamplight has hardly any blue in it: the night has plenty.
pub(super) const WARM: Rgb = 0xffa830;

/// The island in Nooning's pool, where the light hangs.
pub(super) const ISLAND: (i32, i32) = (26, 24);
/// The lower left tile of the roof that sticks out of the river bed. It is five tiles wide, with a door in the middle.
const ROOF: (i32, i32) = (29, 20);
/// The left tile of the tunnel's mouth at the Red Stairs.
const TUNNEL: (i32, i32) = (51, 6);

pub(super) fn landmarks(g: &Game, figures: &mut Vec<Figure>) {
    match g.map {
        NOONING => {
            let lit = g.flags[WELL_LIT];
            figures.push(Figure::own(ISLAND.0, ISLAND.1, move |g, t| town_light(&mut g.canvas, lit, t)));
        }
        RIVERBED => figures.push(Figure::own(ROOF.0, ROOF.1, |g, t| buried_roof(&mut g.canvas, t))),
        REDSTAIRS => figures.push(Figure::own(TUNNEL.0, TUNNEL.1, |g, _| tunnel(&mut g.canvas))),
        _ => {}
    }
}

/// The town's light, the lamps along the road, the caravan's fire, and flowers that shine.
pub(super) fn lights(g: &Game, c: &mut Canvas, t: i32) {
    let dark = g.shade().is_some();
    let breath = ((t as f32 * 0.05).sin() * 2.0) as i32;
    let mut glow = |(x, y): (i32, i32), up: i32, reach: i32, colour: Rgb, strength: f32| {
        c.glow(x * T + 8, y * T - up, reach + breath, colour, strength);
    };
    if g.map == NOONING && g.flags[WELL_LIT] {
        glow(ISLAND, 26, if dark { 150 } else { 60 }, WARM, 0.9);
    }
    if !dark {
        return;
    }
    if g.map == SANDS && g.flags[SANDS_LIT] {
        all(g, 'l').into_iter().for_each(|spot| glow(spot, 14, 58, WARM, 1.0));
    }
    let camp = |mark: char| all(g, mark).into_iter().filter(|(x, y)| g.here(g.map, *x, *y).is_some());
    camp('!').for_each(|spot| glow(spot, -4, 60, WARM, 0.9));
    if bud_here(g.map).is_some_and(|bud| !g.cleared[bud]) && !g.sun_up() {
        all(g, 'b').into_iter().for_each(|spot| glow(spot, 4, 30, 0xb0d8ff, 0.8));
    }
}

// ---------------------------------------------------------------- hot stone, ice, shade and flowers

/// Black stone. While the sun is on it the cracks glow, and at night it's only stone.
pub(super) fn griddle(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    let luck = hash(tx, ty) as i32 & 0xffff;
    let hot = g.sun_up();
    c.fine(0, 0, 32, 32, 0x4a3a44);
    c.fine(0, 0, 32, 1, 0x6a5560);
    for (x, y, wide, tall) in [(1, 2, 14, 12), (17, 1, 13, 14), (2, 16, 13, 14), (17, 17, 14, 13)] {
        let shade = [0x54434c, 0x5c4a52, 0x4f3e48][(luck / (x + y)) as usize % 3];
        c.rounded(x, y, wide, tall, 3, shade);
        c.fine(x + 2, y, wide - 4, 1, 0x7a6470);
    }
    if !hot {
        return;
    }
    // It comes and goes slowly, and not everywhere at once.
    let ember = 0.55 + 0.3 * ((t as f32 * 0.03) + luck as f32).sin();
    let glow = mix(0x5a3038, 0xff7a3a, ember);
    c.fine(15, 1, 2, 30, glow);
    c.fine(1, 14, 30, 2, glow);
    if luck % 3 == 0 {
        // Air shaking over it.
        let up = (t / 3 + luck).rem_euclid(26);
        for i in 0..7 {
            c.fine(8 + i * 2, 24 - up + ((i + t / 6) % 2), 2, 1, 0xffd0a0);
        }
    }
}

/// Ice over cut steps, once the sun is off them. By day there's nothing on them to draw but a little damp.
pub(super) fn frost(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    if g.sun_up() {
        if hash(tx, ty).is_multiple_of(3) {
            c.ellipse(8, 9, 4, 2, 0x8a5048, 0.4);
        }
        return;
    }
    for step in 0..4 {
        let y = step * 8;
        c.fine(0, y, 32, 5, 0xc4e0f4);
        c.fine(0, y, 32, 1, 0xffffff);
        c.fine(0, y + 5, 32, 3, 0x86a8d0);
        let tooth = (hash(tx * 4 + step, ty) % 26) as i32;
        c.fine(tooth, y + 5, 3, 5, 0xe8f6ff);
        c.fine((tooth + 13) % 28, y + 5, 2, 4, 0xe8f6ff);
    }
    let glint = (t / 9 + hash(tx, ty) as i32 % 40).rem_euclid(40);
    if glint < 4 {
        let (x, y) = (6 + (hash(ty, tx) % 20) as i32, 9);
        c.fine(x - glint, y, glint * 2 + 1, 1, 0xffffff);
        c.fine(x, y - glint, 1, glint * 2 + 1, 0xffffff);
    }
}

/// A striped cloth on four poles, with a mat and a jug under it.
pub(super) fn awning(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 13, 17, 5, INK, 0.3);
    c.rounded(-12, 16, 56, 13, 3, INK);
    c.rounded(-10, 18, 52, 9, 2, 0x5f8fb0);
    for x in (-6..40).step_by(8) {
        c.fine(x, 18, 3, 9, PAPER);
    }
    c.rounded(27, 5, 12, 16, 4, INK);
    c.rounded(29, 7, 8, 12, 3, 0xc8684a);
    for x in [-14, 41] {
        c.fine(x, -26, 5, 54, INK);
        c.fine(x + 1, -25, 3, 52, WOOD);
    }
    for stripe in 0..8 {
        let x = -20 + stripe * 9;
        let cloth = if stripe % 2 == 0 { RED } else { CANVAS };
        c.fine(x - 1, -39, 11, 26, INK);
        c.fine(x, -37, 9, 18, cloth);
        c.fine(x, -37, 9, 3, mix(cloth, 0xffffff, 0.35));
        c.rounded(x, -23, 9, 9, 4, ramp(cloth, 1));
    }
    c.fine(-21, -39, 74, 2, INK);
}

/// Shut tight by day, and open and shining at night.
pub(super) fn night_bud(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.3);
    for (x, y, wide) in [(-2, 18, 16), (18, 18, 16), (8, 21, 16)] {
        c.rounded(x - 2, y - 2, wide + 4, 11, 5, INK);
        c.rounded(x, y, wide, 7, 3, 0x6a9a70);
    }
    // The label on its stick.
    c.fine(33, 2, 3, 26, INK);
    c.rounded(27, -6, 15, 11, 2, INK);
    c.fine(29, -4, 11, 7, PAPER);
    if g.sun_up() {
        c.rounded(4, -12, 24, 34, 11, INK);
        c.rounded(6, -10, 20, 30, 9, 0x6aa078);
        c.rounded(9, -8, 6, 24, 3, 0x9ac890);
        c.rounded(13, -16, 6, 9, 3, 0x9a80d0);
        return;
    }
    let sway = ((t as f32 * 0.04).sin() * 1.4).round() as i32;
    for (x, y, wide, tall) in [(-8, -8, 20, 22), (20, -8, 20, 22), (-1, -18, 16, 24), (17, -18, 16, 24)] {
        c.rounded(x + sway - 2, y - 2, wide + 4, tall + 4, 9, INK);
        c.rounded(x + sway, y, wide, tall, 8, 0xb8c8f8);
        c.rounded(x + sway + 3, y + 2, wide - 8, 6, 3, 0xe8f0ff);
    }
    c.rounded(3 + sway, 2, 26, 17, 8, INK);
    c.rounded(5 + sway, 4, 22, 13, 6, 0x8f9ae0);
    let bud = bud_here(g.map);
    if bud.is_some_and(|bud| !g.cleared[bud]) {
        c.rounded(10 + sway, 1, 12, 10, 5, 0xfff4c8);
        c.rounded(13 + sway, 3, 6, 6, 3, 0xffffff);
    }
}

/// A date palm, out of the same box as those on the shore.
pub(super) fn date_palm(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    const PALM: usize = 3;
    c.ellipse(8, 14, 12, 4, INK, 0.3);
    c.blit(&g.props.tree[PALM], -12, -30, false);
}

// ---------------------------------------------------------------- the road

/// By the road: a brass post with a number, in front of the top of an old lamp post that the sand has nearly covered. Later
/// the lamp stands at its full height again, and the brass has gone.
pub(super) fn way_post(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    if g.flags[SANDS_LIT] {
        c.ellipse(8, 14, 9, 3, INK, 0.35);
        c.rounded(4, 18, 24, 11, 5, INK);
        c.rounded(6, 20, 20, 7, 4, SAND);
        c.fine(13, -34, 7, 58, INK);
        c.fine(15, -34, 3, 56, 0x8a7a9a);
        let flicker = i32::from(t / 14 % 5 == 0);
        lamp_head(c, (16, -44), Some(flicker));
        return;
    }
    // The old one, up to its neck.
    c.ellipse(5, 12, 11, 4, INK, 0.25);
    lamp_head(c, (4, 8), None);
    c.rounded(-9, 17, 27, 11, 5, 0xc88c64);
    c.rounded(-7, 17, 23, 8, 4, SAND);
    // And the brass one.
    c.fine(20, -12, 10, 41, INK);
    c.fine(22, -10, 6, 37, BRASS);
    c.fine(22, -10, 2, 37, mix(BRASS, 0xffffff, 0.5));
    c.rounded(18, -20, 14, 12, 5, INK);
    c.rounded(20, -18, 10, 8, 4, BRASS);
    c.fine(22, 2, 6, 7, PAPER);
    c.fine(24, 3, 1, 5, INK);
}

/// A lantern's head with its roof, dark or lit. Given: its middle.
fn lamp_head(c: &mut Canvas, (x, y): (i32, i32), lit: Option<i32>) {
    c.rounded(x - 10, y - 8, 20, 21, 4, INK);
    c.rounded(x - 8, y - 6, 16, 17, 3, if lit.is_some() { 0xffd86a } else { 0x6a6a8a });
    if let Some(flicker) = lit {
        c.rounded(x - 4, y - 4 + flicker, 8, 13 - flicker, 4, 0xfffbe0);
    }
    c.fine(x - 13, y - 11, 26, 5, INK);
    c.fine(x - 9, y - 15, 18, 5, INK);
    c.fine(x - 11, y - 10, 22, 2, 0x8a7a9a);
    c.fine(x - 7, y - 14, 14, 3, 0x8a7a9a);
    c.fine(x - 2, y - 19, 4, 5, INK);
}

// ---------------------------------------------------------------- the caravan

/// A blue wagon with a canvas top, three tiles wide and drawn from the left one.
pub(super) fn wagon(g: &Game, c: &mut Canvas, (tx, _): (i32, i32), _: i32) {
    let own = [RED, 0xe0a83f, 0x5f9a68][(tx / 4 % 3) as usize];
    c.ellipse(24, 14, 25, 4, INK, 0.35);
    // The hoops, and the canvas over them.
    c.rounded(1, -52, 94, 58, 20, INK);
    c.rounded(3, -50, 90, 54, 18, CANVAS);
    for hoop in 0..4 {
        c.fine(16 + hoop * 20, -49, 2, 50, 0xd8c8a4);
        c.fine(19 + hoop * 20, -47, 5, 46, 0xfffaf0);
    }
    c.fine(3, -20, 90, 6, own);
    c.fine(3, -14, 90, 2, mix(own, INK, 0.4));
    // The box.
    c.fine(-1, -2, 98, 20, INK);
    c.fine(1, 0, 94, 16, BLUE);
    c.fine(1, 0, 94, 3, mix(BLUE, 0xffffff, 0.35));
    c.fine(1, 13, 94, 3, ramp(BLUE, 1));
    c.rounded(38, 1, 20, 13, 5, INK);
    c.rounded(40, 3, 16, 9, 4, BRASS);
    for x in [16, 80] {
        c.rounded(x - 14, 1, 28, 28, 14, INK);
        c.rounded(x - 11, 4, 22, 22, 11, PALE_WOOD);
        c.rounded(x - 8, 7, 16, 16, 8, INK);
        c.fine(x - 9, 14, 18, 2, PALE_WOOD);
        c.fine(x - 1, 6, 2, 18, PALE_WOOD);
        c.rounded(x - 3, 12, 6, 6, 3, BRASS);
    }
    if g.shade().is_some() {
        // A small lamp by the driver's seat.
        c.rounded(90, -22, 10, 13, 3, INK);
        c.rounded(92, -20, 6, 9, 2, 0xffd86a);
    }
}

pub(super) fn campfire(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 13, 12, 5, INK, 0.35);
    for (x, y) in [(-4, 20), (6, 24), (18, 24), (28, 20), (26, 13), (-2, 13)] {
        c.rounded(x - 1, y - 1, 9, 8, 3, INK);
        c.rounded(x, y, 7, 6, 3, 0xb08070);
    }
    for (i, colour) in [0xe0502a, 0xff9a3a, 0xffe08a].into_iter().enumerate() {
        let i = i as i32;
        let tall = 24 - i * 7 + (t / 7 + i * 3) % 4;
        c.rounded(8 + i * 2, 22 - tall, 16 - i * 4, tall, 6 - i, colour);
    }
    // The kettle, on a stick.
    c.fine(-6, -20, 3, 46, DARK_WOOD);
    c.fine(35, -20, 3, 46, DARK_WOOD);
    c.fine(-6, -20, 44, 3, DARK_WOOD);
    c.fine(15, -17, 2, 7, INK);
    c.rounded(6, -11, 20, 14, 6, INK);
    c.rounded(8, -9, 16, 10, 5, 0x6a7a8a);
    c.fine(24, -8, 6, 3, INK);
}

/// A board on two legs, with a clock at the top of it.
pub(super) fn timetable(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 12, 4, INK, 0.35);
    for x in [-2, 28] {
        c.fine(x, -4, 6, 33, INK);
        c.fine(x + 2, -4, 2, 31, WOOD);
    }
    c.rounded(-8, -30, 48, 38, 4, INK);
    c.rounded(-6, -28, 44, 34, 3, BLUE);
    c.fine(-2, -14, 36, 17, PAPER);
    for line in 0..4 {
        c.fine(1, -11 + line * 4, 10, 2, RED);
        c.fine(14, -11 + line * 4, 17 - line % 2 * 4, 2, 0x5a5468);
    }
    c.rounded(8, -44, 18, 18, 9, INK);
    c.rounded(10, -42, 14, 14, 7, PAPER);
    c.fine(16, -40, 2, 6, INK);
    let minute = t as f32 * 0.01;
    for far in 0..6 {
        c.dot(
            (17 + (minute.cos() * far as f32) as i32) / RES,
            (-35 + (minute.sin() * far as f32) as i32) / RES,
            INK,
        );
    }
}

// ---------------------------------------------------------------- the Dry Reach

/// The ferry, on props, with a sail that somebody has mended lately.
pub(super) fn ferry(g: &Game, c: &mut Canvas, spot: (i32, i32), t: i32) {
    boat_hull(c, 0x4a8a90);
    c.fine(44, -74, 6, 72, INK);
    c.fine(46, -73, 2, 70, WOOD);
    let breeze = ((t as f32 * 0.03 + spot.0 as f32).sin() * 2.0).round() as i32;
    for row in 0..42 {
        c.fine(50, -68 + row, 4 + row * 3 / 4 + breeze + 2, 1, INK);
        c.fine(50, -68 + row, 4 + row * 3 / 4 + breeze, 1, if row % 14 < 7 { CANVAS } else { 0xe8b0a0 });
    }
    if g.flags[SANDS_LIT] {
        lamp_head(c, (2, -22), Some(0));
    }
}

/// Left where it was when the water went: over on one side, and used by lizards.
pub(super) fn stranded_boat(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    boat_hull(c, [0xa86a58, 0x7a8a6a, 0x8a7a9a][hash(tx, ty) as usize % 3]);
    // A stump of a mast, and the hole that did for it.
    c.fine(40, -26, 7, 24, INK);
    c.fine(42, -24, 3, 22, WOOD);
    c.rounded(60, 4, 15, 11, 5, INK);
    c.rounded(62, 6, 11, 8, 4, 0x3a2a34);
}

/// Three tiles wide, drawn from the left one.
fn boat_hull(c: &mut Canvas, paint: Rgb) {
    c.ellipse(24, 14, 27, 4, INK, 0.35);
    for row in 0..28 {
        let cut = row * row / 34;
        c.fine(-7 + cut, -2 + row, 110 - cut * 2, 1, INK);
    }
    for row in 0..24 {
        let cut = row * row / 32;
        let shade = match row {
            0..=2 => mix(paint, 0xffffff, 0.4),
            10 | 18 => ramp(paint, 0),
            20.. => ramp(paint, 1),
            _ => paint,
        };
        c.fine(-4 + cut, row, 104 - cut * 2, 1, shade);
    }
    for x in [10, 84] {
        c.fine(x, 16, 7, 14, INK);
        c.fine(x + 2, 17, 3, 11, DARK_WOOD);
    }
}

/// The top of a tower with a round roof, up to its windows in clay, with a door where a window was.
fn buried_roof(c: &mut Canvas, t: i32) {
    let middle = 80;
    c.ellipse(40, 14, 44, 5, INK, 0.3);
    // The wall that shows.
    c.fine(middle - 74, -14, 148, 42, INK);
    c.fine(middle - 72, -12, 144, 38, STONE);
    c.fine(middle - 72, -12, 144, 4, mix(STONE, 0xffffff, 0.4));
    for i in 0..9 {
        let x = middle - 68 + i * 16;
        c.fine(x, 2 + i % 2 * 8, 12, 2, ramp(STONE, 1));
    }
    c.fine(middle + 48, -8, 24, 34, ramp(STONE, 1));
    // The dome.
    for row in 0..58 {
        let up = row as f32 / 58.0;
        let wide = (74.0 * (1.0 - up * up).sqrt()) as i32;
        c.fine(middle - wide - 2, -14 - row, wide * 2 + 4, 1, INK);
        c.fine(middle - wide, -13 - row, wide * 2, 1, 0x4fa09a);
        c.fine(middle - wide * 3 / 4, -13 - row, wide / 4, 1, 0x8ad0c0);
        c.fine(middle + wide / 2, -13 - row, wide / 2, 1, 0x3a7a80);
        if row % 12 == 0 {
            c.fine(middle - wide, -13 - row, wide * 2, 2, 0x2f6a74);
        }
    }
    // A weathercock: a sun with a face, turning.
    c.fine(middle - 2, -92, 4, 22, INK);
    let turn = ((t as f32 * 0.02).sin() * 14.0) as i32;
    c.rounded(middle - turn.abs() - 4, -108, turn.abs() * 2 + 8, 20, 6, INK);
    c.rounded(middle - turn.abs() - 2, -106, turn.abs() * 2 + 4, 16, 5, BRASS);
    // The door.
    c.rounded(middle - 18, -10, 36, 48, 14, INK);
    c.rounded(middle - 14, -6, 28, 44, 12, 0x2a1c2c);
    c.fine(middle - 14, 24, 28, 4, 0x5a3c3c);
}

// ---------------------------------------------------------------- Nooning

/// A post on the island in the pool. A bucket hangs from it, with a lamp in it: the one that came up out of the well.
fn town_light(c: &mut Canvas, lit: bool, t: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.3);
    c.fine(4, -56, 8, 84, INK);
    c.fine(6, -54, 4, 80, WOOD);
    c.fine(4, -56, 30, 7, INK);
    c.fine(6, -54, 26, 3, PALE_WOOD);
    if !lit {
        c.fine(27, -50, 3, 8, INK);
        return;
    }
    let sway = ((t as f32 * 0.03).sin() * 1.6).round() as i32;
    let x = 28 + sway;
    c.fine(27, -50, 2, 12, 0xe0c080);
    c.rounded(x - 13, -40, 27, 24, 6, INK);
    c.rounded(x - 11, -38, 23, 20, 5, PALE_WOOD);
    c.fine(x - 11, -32, 23, 3, BRASS);
    c.rounded(x - 9, -52, 19, 19, 8, INK);
    c.rounded(x - 7, -50, 15, 17, 7, 0xffd86a);
    c.rounded(x - 3, -47, 7, 12, 3, 0xfffbe0);
}

/// The pool's edge seen through a hatch, with a rope going down it.
pub(super) fn trough(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 13, 4, INK, 0.35);
    c.rounded(-6, 2, 44, 26, 6, INK);
    c.rounded(-4, 4, 40, 22, 5, STONE);
    c.rounded(0, 7, 32, 10, 4, 0x2a7a88);
    c.fine(5, 9, 12, 2, 0xb0ecec);
}

// ---------------------------------------------------------------- the Red Stairs

/// Where the railway will come out. Two boards are nailed across it, and the stationmaster has painted them.
fn tunnel(c: &mut Canvas) {
    let middle = 32;
    c.rounded(middle - 44, -44, 88, 80, 40, INK);
    c.rounded(middle - 41, -41, 82, 78, 38, STONE);
    for i in 0..9 {
        let angle = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
        let (x, y) = (middle + (angle.cos() * 36.0) as i32, -4 + (angle.sin() * 36.0) as i32);
        c.fine(x - 1, y - 3, 2, 7, ramp(STONE, 0));
    }
    c.rounded(middle - 32, -32, 64, 70, 30, INK);
    c.rounded(middle - 30, -30, 60, 68, 28, 0x1f1626);
    c.fine(middle - 46, 32, 92, 7, SAND);
    for (y, lean) in [(-10, 5), (12, -4)] {
        for x in 0..78 {
            let dip = x * lean / 78;
            c.fine(middle - 39 + x, y + dip - 1, 1, 12, INK);
            c.fine(middle - 39 + x, y + dip + 1, 1, 8, if x % 13 == 0 { DARK_WOOD } else { PALE_WOOD });
        }
    }
}

/// The station's board, with room left in it for a number.
pub(super) fn station_board(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 14, 4, INK, 0.35);
    for x in [-8, 34] {
        c.fine(x, -34, 6, 63, INK);
        c.fine(x + 2, -33, 2, 60, WOOD);
    }
    c.rounded(-14, -40, 60, 34, 4, INK);
    c.rounded(-12, -38, 56, 30, 3, 0x3f7a5a);
    c.fine(-7, -33, 46, 3, PAPER);
    c.fine(-7, -26, 22, 2, 0xb8d8b8);
    c.fine(-7, -21, 28, 2, 0xb8d8b8);
    c.rounded(22, -27, 18, 13, 2, INK);
    c.fine(24, -25, 14, 9, PAPER);
}

/// A bench that nobody has ever caught a train from.
pub(super) fn bench(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 13, 4, INK, 0.35);
    for y in [-10, -1] {
        c.fine(-9, y - 1, 50, 8, INK);
        c.fine(-7, y + 1, 46, 4, PALE_WOOD);
    }
    c.rounded(-9, 9, 50, 9, 2, INK);
    c.fine(-7, 11, 46, 5, WOOD);
    for x in [-5, 33] {
        c.fine(x, 17, 5, 11, INK);
        c.fine(x + 1, 17, 3, 9, 0x5a5468);
    }
}

/// A shelf of things that people have left behind, before there was a train to leave them on.
pub(super) fn lost_property(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 13, 4, INK, 0.35);
    c.fine(-8, -24, 48, 53, INK);
    c.fine(-6, -22, 44, 49, DARK_WOOD);
    for y in [-6, 10] {
        c.fine(-6, y, 44, 3, PALE_WOOD);
    }
    for (x, y, wide, colour) in [
        (-3, -15, 11, RED),
        (11, -13, 9, BLUE),
        (24, -18, 10, 0xe0b050),
        (0, 1, 14, 0x5f9a68),
        (20, 3, 12, 0xb09ac0),
    ] {
        let tall = 9 - (x & 1);
        c.rounded(x - 1, y - 1, wide + 2, tall + 3, 3, INK);
        c.rounded(x, y, wide, tall, 2, colour);
    }
    c.fine(6, 15, 24, 10, PAPER);
    c.fine(9, 18, 18, 1, 0x7a7488);
    c.fine(9, 21, 13, 1, 0x7a7488);
}
