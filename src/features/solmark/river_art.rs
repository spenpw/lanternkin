//! What stands about in Solmark's river country: a town seen from the bank, sluice wheels, lock gates, a grey barge, and
//! the jungle that got out.
use super::raft::Mooring;
use crate::engine::gfx::*;
use crate::flags::river::RIVER_LIT;
use crate::game::{Figure, Game};
use crate::world::maps::*;
use crate::world::tiles::{hash, P, T};

const WOOD: Rgb = 0x9a6a48;
const DARK_WOOD: Rgb = 0x6d4633;
const PALE_WOOD: Rgb = 0xd0a070;
const BRASS: Rgb = 0xc89a48;
const STONE: Rgb = 0x9aa0b4;
/// Lamplight has hardly any blue in it: the night has plenty.
const WARM: Rgb = 0xffa830;

/// The town's hull at each landing: its map, and the tile at its lower left. It is six tiles long.
const HULLS: [(usize, i32, i32); 3] = [(SEDGEWAYS, 29, 27), (SEDGEWAYS, 32, 15), (WATERSTAIR, 13, 32)];
/// The Good Evening, by the tile that its gangway stands on.
const BARGE: (i32, i32) = (33, 22);
/// The town's mast, over the deck in Little Raftering.
const MAST: (i32, i32) = (17, 11);

fn hull(g: &Game) -> Option<(i32, i32)> {
    let (map, x, y) = HULLS[Mooring::now(&g.flags) as usize];
    (map == g.map).then_some((x, y))
}

pub(super) fn landmarks(g: &Game, figures: &mut Vec<Figure>) {
    let lit = g.flags[RIVER_LIT];
    if let Some((x, y)) = hull(g) {
        figures.push(Figure::own(x, y, move |g, t| town_from_the_bank(&mut g.canvas, lit, t)));
    }
    if g.map == WATERSTAIR {
        figures.push(Figure::own(BARGE.0, BARGE.1 - 1, |g, t| barge(&mut g.canvas, t)));
    }
}

/// Bright once the daylight goes, and the River Light always.
pub(super) fn lights(g: &Game, c: &mut Canvas, t: i32) {
    let breath = ((t as f32 * 0.05).sin() * 2.0) as i32;
    let (dark, lit) = (g.shade().is_some(), g.flags[RIVER_LIT]);
    if g.map == RAFTERING && lit {
        c.glow(MAST.0 * T + 8, MAST.1 * T - 42, if dark { 120 } else { 60 } + breath, WARM, 0.9);
    }
    if g.map == SLUICES && !lit {
        if let Some((x, y)) = g.this_map().find('!') {
            c.glow(x * T + 8, y * T - 2, 30 + breath, 0xffe08a, 0.5);
        }
    }
    let Some((x, y)) = hull(g).filter(|_| dark) else { return };
    let at = |fine: i32| x * T + fine / RES;
    for window in [27, 79, 159] {
        c.glow(at(window), y * T - 8, 26 + breath, WARM, 0.9);
    }
    if lit {
        c.glow(at(MASTHEAD), y * T - 58, 100 + breath, WARM, 0.9);
    }
}

// ---------------------------------------------------------------- the town

/// How far along the hull its mast stands. It keeps clear of the fourth tile, where a gangway may be.
const MASTHEAD: i32 = 45;
/// The pole at the far end, for the washing.
const POLE: i32 = 190;

/// Little Raftering as it looks from ashore: a raft with three crooked houses, washing, and a mast.
fn town_from_the_bank(c: &mut Canvas, lit: bool, t: i32) {
    let bob = ((t as f32 * 0.025).sin() * 1.4).round() as i32;
    let (long, deck) = (6 * P, -22 + bob);
    c.ellipse(48, 13, 52, 6, 0x24507f, 0.45);
    // The back edge of the raft, its planks, and the barrels that hold it up.
    c.rounded(-6, deck - 2, long + 12, 46, 6, INK);
    c.rounded(-4, deck, long + 8, 34, 5, PALE_WOOD);
    for plank in 1..5 {
        c.fine(-3, deck + plank * 7, long + 6, 1, WOOD);
    }
    for x in (6..long).step_by(28) {
        let luck = (hash(x, 5) % 5) as i32;
        c.fine(x + luck, deck + 1, 1, 32, WOOD);
    }
    c.fine(-4, deck + 32, long + 8, 5, DARK_WOOD);
    for x in (-2..long - 10).step_by(26) {
        c.rounded(x, deck + 33, 24, 13, 5, INK);
        c.rounded(x + 2, deck + 35, 20, 9, 4, WOOD);
        c.fine(x + 6, deck + 35, 2, 9, 0x5a6078);
        c.fine(x + 16, deck + 35, 2, 9, 0x5a6078);
    }
    mast_and_washing(c, deck, lit, t);
    for (x, wide, tall, roof, wall) in
        [(0, 38, 26, 0xb8604a, 0xe8d8b8), (52, 38, 32, 0x4a7a88, 0xd8c8a8), (130, 40, 28, 0xa87a3a, 0xe0d0b8)]
    {
        cabin(c, (x, deck + 18), (wide, tall), roof, wall);
    }
    smoke(c, 62, deck - 44, t);
}

/// One house on the raft. Given: its foot at the left, and how wide and tall its wall is.
fn cabin(c: &mut Canvas, (x, foot): (i32, i32), (wide, tall): (i32, i32), roof: Rgb, wall: Rgb) {
    c.fine(x, foot - tall, wide, tall + 2, INK);
    c.fine(x + 2, foot - tall, wide - 4, tall, wall);
    c.fine(x + 2, foot - 4, wide - 4, 4, ramp(wall, 1));
    c.rounded(x + 5, foot - 20, 11, 21, 5, INK);
    c.rounded(x + 7, foot - 18, 7, 18, 3, DARK_WOOD);
    c.rounded(x + wide - 17, foot - 20, 12, 12, 3, INK);
    c.rounded(x + wide - 15, foot - 18, 8, 8, 2, 0xffd888);
    c.fine(x + wide - 12, foot - 18, 1, 8, INK);
    let high = 18;
    for row in 0..high {
        let half = wide / 2 + 4 - (high - row) * 14 / high;
        let y = foot - tall - high + row + 2;
        c.fine(x + wide / 2 - half - 2, y, half * 2 + 4, 1, INK);
        c.fine(x + wide / 2 - half, y, half * 2, 1, if row % 5 == 4 { ramp(roof, 1) } else { roof });
    }
    c.fine(x + wide / 2 - wide / 2 + 9, foot - tall - high, wide - 18, 2, INK);
}

fn mast_and_washing(c: &mut Canvas, deck: i32, lit: bool, t: i32) {
    let x = MASTHEAD;
    c.fine(x - 3, deck - 76, 7, 92, INK);
    c.fine(x - 1, deck - 75, 3, 90, WOOD);
    // A short line from the last house, with some of the week's washing.
    c.fine(POLE - 2, deck - 24, 5, 40, INK);
    c.fine(POLE - 1, deck - 23, 3, 38, WOOD);
    c.fine(168, deck - 20, POLE - 168, 1, INK);
    for (i, colour) in [0xf4ecdc, 0xd86a5a].into_iter().enumerate() {
        let i = i as i32;
        let sway = (((t + i * 17) as f32 * 0.06).sin() * 1.3).round() as i32;
        c.fine(169 + i * 9 + sway, deck - 20, 9, 15 - i * 3, INK);
        c.fine(170 + i * 9 + sway, deck - 19, 7, 13 - i * 3, colour);
    }
    if lit {
        lantern(c, x, deck - 94);
    } else {
        c.fine(x - 7, deck - 78, 9, 3, INK);
        c.fine(x - 8, deck - 76, 3, 6, INK);
    }
}

/// The River Light in its cage. Given: the middle of its top.
fn lantern(c: &mut Canvas, x: i32, y: i32) {
    c.rounded(x - 12, y, 25, 30, 8, INK);
    c.rounded(x - 10, y + 4, 21, 22, 6, 0xffd36b);
    c.rounded(x - 5, y + 9, 11, 13, 5, 0xffffff);
    for bar in [-5, 5] {
        c.fine(x + bar, y + 3, 1, 24, 0x8a6a30);
    }
    c.fine(x - 11, y + 1, 23, 4, BRASS);
    c.fine(x - 11, y + 25, 23, 4, BRASS);
    c.rounded(x - 3, y - 6, 7, 8, 3, INK);
}

fn smoke(c: &mut Canvas, x: i32, y: i32, t: i32) {
    c.fine(x - 4, y - 4, 9, 16, INK);
    c.fine(x - 2, y - 2, 5, 13, 0x8a5a48);
    for puff in 0..3 {
        let up = (t / 3 + puff * 14) % 42;
        let size = 2 + up / 14;
        c.ellipse((x + up / 6) / RES, (y - 6 - up) / RES, size, size, 0xd8dce8, 0.5 - up as f32 / 100.0);
    }
}

/// The same mast, from the deck, taller than any house.
pub(super) fn town_mast(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 13, 9, 4, INK, 0.35);
    c.fine(12, -104, 9, 122, INK);
    c.fine(14, -103, 5, 120, WOOD);
    c.fine(14, -103, 2, 120, PALE_WOOD);
    c.rounded(3, 13, 26, 15, 6, INK);
    c.rounded(5, 15, 22, 11, 5, DARK_WOOD);
    for y in [17, 21] {
        c.fine(7, y, 18, 2, 0xe8dcc0);
    }
    if !g.flags[RIVER_LIT] {
        c.fine(4, -106, 14, 4, INK);
        c.fine(3, -104, 4, 9, INK);
        c.fine(6, -97, 4, 3, INK);
        return;
    }
    let sway = ((t as f32 * 0.03).sin() * 2.0).round() as i32;
    c.fine(-4, -106, 22, 4, INK);
    c.fine(-4 + sway / 2, -104, 2, 8, INK);
    lantern(c, -3 + sway, -94);
}

/// A wheel on an iron post beside a painted board. The board shows how deep the water is here.
pub(super) fn sluice_wheel(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    let here = Mooring::now(&g.flags) as usize == landing(g, (tx, ty));
    c.ellipse(8, 14, 9, 3, INK, 0.35);
    // The board, with a blue mark up to the water.
    c.fine(20, -18, 12, 47, INK);
    c.fine(22, -16, 8, 43, 0xf4ecd8);
    let deep = if here { 34 } else { 9 };
    c.fine(22, 27 - deep, 8, deep, 0x4a90b8);
    for mark in 0..5 {
        c.fine(22, -12 + mark * 8, if mark % 2 == 0 { 5 } else { 3 }, 1, INK);
    }
    // The post and the wheel.
    c.fine(4, 4, 9, 25, INK);
    c.fine(6, 5, 5, 22, 0x5a6078);
    let turn = if here { 0.4 } else { 0.0 };
    for spoke in 0..6 {
        let angle = turn + spoke as f32 * std::f32::consts::TAU / 6.0;
        for far in 0..12 {
            c.fine(8 + (angle.cos() * far as f32) as i32, -3 + (angle.sin() * far as f32) as i32, 2, 2, INK);
        }
    }
    for step in 0..56 {
        let angle = step as f32 * std::f32::consts::TAU / 56.0;
        for (far, colour) in [(13.5, INK), (11.5, 0xd86a4a), (9.5, INK)] {
            c.fine((8.0 + angle.cos() * far) as i32, (-3.0 + angle.sin() * far) as i32, 2, 2, colour);
        }
    }
    c.rounded(5, -6, 8, 8, 3, INK);
    c.rounded(7, -4, 4, 4, 2, BRASS);
}

/// Which landing this wheel stands at.
fn landing(g: &Game, (x, y): (i32, i32)) -> usize {
    match (g.map, g.this_map().raw(x, y)) {
        (WATERSTAIR, _) => 2,
        (_, 'y') => 1,
        _ => 0,
    }
}

// ---------------------------------------------------------------- the Water Stair

/// One tile of a lock gate. Once the river has its light back, somebody works the gates, and less water leaks through.
pub(super) fn stair_gate(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    c.fine(0, -12, P, 40, INK);
    c.fine(1, -10, P - 2, 36, 0x4a5a50);
    for x in (1..P - 2).step_by(8) {
        c.fine(x, -10, 6, 36, 0x6a7a68);
        c.fine(x, -10, 1, 36, 0x8a9a84);
    }
    for y in [-2, 16] {
        c.fine(0, y, P, 5, INK);
        c.fine(0, y + 1, P, 3, 0x3a4a58);
    }
    c.fine(0, -16, P, 6, INK);
    c.fine(0, -15, P, 4, PALE_WOOD);
    for i in 0..if g.flags[RIVER_LIT] { 1 } else { 3 } {
        let x = (hash(tx + i, ty) % 26) as i32;
        c.fine(x, 2 + (t / 3 + i * 9) % 20, 2, 7, 0xd8ecf8);
    }
    c.fine(0, 26, P, 4, 0xbfe0f0);
    c.fine((t / 6 + tx * 7) % 24, 29, 8, 2, 0xffffff);
    // A white-ended beam at either bank.
    let (left, right) = (g.this_map().raw(tx - 1, ty) != 'G', g.this_map().raw(tx + 1, ty) != 'G');
    if left || right {
        let x = if left { -26 } else { 8 };
        c.fine(x, -26, 50, 10, INK);
        c.fine(x + 2, -24, 46, 6, WOOD);
        c.fine(if left { x + 2 } else { x + 38 }, -24, 10, 6, 0xf4ecd8);
    }
}

/// One tile of the jungle that got out: roots over the road and its banks, with leaves far too large.
pub(super) fn roots(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    c.ellipse(8, 14, 15, 5, INK, 0.35);
    let along = (1..4).take_while(|back| "Jj".contains(g.this_map().raw(tx - back, ty))).count();
    for (from, up, low) in [
        [(-10, 34, 0), (2, 20, 5)],
        [(-6, 46, 0), (-2, 28, 6)],
        [(-12, 40, 0), (6, 24, 5)],
        [(-8, 30, 0), (0, 18, 6)],
    ][along]
    {
        root(c, from, 20 + low, up);
    }
    let sway = (((t + tx * 20) as f32 * 0.03).sin() * 1.5).round() as i32;
    match along {
        0 => leaf(c, (6 + sway, -20), 46, 0x3f8a4a),
        1 => leaf(c, (8 + sway, 2), 30, 0x55a050),
        2 => {
            leaf(c, (16 + sway, -34), 54, 0x55a050);
            bloom(c, 28, 2);
        }
        _ => leaf(c, (22 + sway, -12), 44, 0x3f8a4a),
    }
}

/// Goes over like the handle of a basket. Given: where it starts, its foot, and how high it goes.
pub(super) fn root(c: &mut Canvas, from: i32, foot: i32, up: i32) {
    let arch = |step: i32| {
        let along = step as f32 / 60.0;
        (from + (along * 34.0) as i32, foot - ((along * std::f32::consts::PI).sin() * up as f32) as i32)
    };
    for (x, y) in (0..=60).map(arch) {
        c.rounded(x, y, 13, 13, 6, INK);
    }
    for (x, y) in (0..=60).map(arch) {
        c.rounded(x + 2, y + 2, 9, 9, 4, 0x6a5038);
        c.fine(x + 4, y + 2, 4, 2, 0x94744c);
    }
}

/// A great pointed leaf, leaning over. Given: its middle, and how long it is.
pub(super) fn leaf(c: &mut Canvas, (x, y): (i32, i32), long: i32, colour: Rgb) {
    let half = |row: i32, grow: i32| {
        let along = row as f32 / long as f32;
        ((along * std::f32::consts::PI).sin() * long as f32 * 0.48) as i32 + grow
    };
    for row in 0..=long {
        let (lean, wide) = (row / 3, half(row, 2));
        c.fine(x - wide + lean - long / 6, y - long / 2 + row, wide * 2, 1, INK);
    }
    for row in 2..long - 1 {
        let (lean, wide) = (row / 3, half(row, 0));
        let at = x + lean - long / 6;
        c.fine(at - wide, y - long / 2 + row, wide * 2, 1, colour);
        c.fine(at - wide, y - long / 2 + row, wide, 1, ramp(colour, if row % 6 == 0 { 2 } else { 3 }));
        c.fine(at, y - long / 2 + row, 1, 1, 0xd8f0a0);
    }
}

fn bloom(c: &mut Canvas, x: i32, y: i32) {
    for (dx, dy) in [(-7, 0), (7, 0), (0, -7), (0, 7)] {
        c.rounded(x + dx - 6, y + dy - 6, 13, 13, 6, INK);
    }
    for (dx, dy) in [(-7, 0), (7, 0), (0, -7), (0, 7)] {
        c.rounded(x + dx - 4, y + dy - 4, 9, 9, 4, 0xf07a6a);
    }
    c.rounded(x - 4, y - 4, 9, 9, 4, 0xffd36b);
}

/// The Good Evening: long, grey, shut, and very clean. The canvas starts at the tile above her gangway.
fn barge(c: &mut Canvas, t: i32) {
    let bob = ((t as f32 * 0.03).sin() * 1.2).round() as i32;
    c.ellipse(10, 11, 58, 5, 0x24507f, 0.5);
    c.rounded(-92, bob, 224, 26, 9, INK);
    c.rounded(-90, 2 + bob, 220, 21, 8, 0x4a4a5a);
    c.fine(-84, 5 + bob, 208, 2, BRASS);
    c.fine(-84, 17 + bob, 208, 4, 0x3a3a48);
    // The awning, in stripes that are both grey.
    c.fine(-72, -30 + bob, 150, 34, INK);
    for stripe in 0..15 {
        let colour = if stripe % 2 == 0 { 0x7a7a8a } else { 0x62626f };
        c.fine(-70 + stripe * 10, -28 + bob, if stripe == 14 { 6 } else { 10 }, 24, colour);
        c.rounded(-70 + stripe * 10, -7 + bob, 9, 8, 4, colour);
    }
    c.fine(-72, -32 + bob, 150, 4, INK);
    // A wheelhouse with drawn curtains, and a polished bell that is never rung.
    c.fine(84, -36 + bob, 34, 38, INK);
    c.fine(86, -34 + bob, 30, 34, 0x5a5a6a);
    c.fine(80, -40 + bob, 42, 6, INK);
    c.fine(82, -39 + bob, 38, 3, 0x8a8a9a);
    c.rounded(91, -28 + bob, 20, 14, 3, INK);
    c.rounded(93, -26 + bob, 16, 10, 2, 0x2a2a38);
    c.fine(100, -26 + bob, 2, 10, 0x4a4a5a);
    c.rounded(-86, -10 + bob, 10, 11, 4, INK);
    c.rounded(-84, -8 + bob, 6, 7, 3, 0xe0b860);
}

// ---------------------------------------------------------------- the mill

/// The wheel on the side of the Drowned Mill, up to its middle in the river. It is two tiles wide, and the left one draws it.
pub(super) fn mill_wheel(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    if g.this_map().raw(tx - 1, ty) == 'Y' {
        return;
    }
    let (x, y, waterline) = (30, 0, 9);
    // Nothing is drawn below the water.
    let dot = |c: &mut Canvas, (px, py): (i32, i32), size: i32, colour: Rgb| {
        let top = py - size / 2;
        c.fine(px - size / 2, top, size, size.min(waterline - top).max(0), colour);
    };
    let around = |step: i32, of: i32, far: i32| {
        let angle = 0.13 + step as f32 * std::f32::consts::TAU / of as f32;
        (x + (angle.cos() * far as f32) as i32, y + (angle.sin() * far as f32) as i32)
    };
    for (edge, colour) in [(4, INK), (0, WOOD)] {
        for (paddle, far) in (0..12).flat_map(|paddle| (24..37).map(move |far| (paddle, far))) {
            dot(c, around(paddle, 12, far), 5 + edge, colour);
        }
    }
    for (edge, colour) in [(4, INK), (0, PALE_WOOD)] {
        for (spoke, far) in (0..6).flat_map(|spoke| (0..28).map(move |far| (spoke, far))) {
            dot(c, around(spoke, 6, far), 3 + edge / 2, colour);
        }
        for step in 0..160 {
            dot(c, around(step, 160, 28), 5 + edge, colour);
        }
    }
    c.rounded(x - 6, y - 6, 13, 13, 6, INK);
    c.rounded(x - 4, y - 4, 9, 9, 4, BRASS);
    let lap = (t / 12) % 4;
    c.fine(x - 28, waterline, 66, 2, 0xd8ecf8);
    c.fine(x - 20 + lap, waterline + 5, 22, 1, 0xbfe0f0);
    c.fine(x + 8 - lap, waterline + 9, 18, 1, 0xbfe0f0);
}

// ---------------------------------------------------------------- indoors

pub(super) fn millstone(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 13, 4, INK, 0.35);
    c.rounded(-6, -2, 44, 30, 13, INK);
    c.rounded(-4, 6, 40, 20, 9, ramp(STONE, 1));
    c.rounded(-4, 0, 40, 20, 9, STONE);
    for i in 0..5 {
        c.fine(1 + i * 7, 4 + (i - 2).abs(), 2, 12 - (i - 2).abs() * 2, ramp(STONE, 1));
    }
    c.rounded(11, 5, 10, 9, 4, INK);
}

/// A sloping desk with an open book on it, in neat small writing.
pub(super) fn log_book(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 10, 3, INK, 0.35);
    c.fine(0, -2, 32, 31, INK);
    c.fine(2, 0, 28, 27, 0x4a4a5a);
    c.fine(2, 8, 28, 2, 0x3a3a48);
    c.rounded(-6, -20, 45, 22, 3, INK);
    c.fine(-4, -18, 20, 18, 0xf4ecd8);
    c.fine(17, -18, 20, 18, 0xf8f2e4);
    for line in 0..5 {
        c.fine(-1, -15 + line * 3, 14 - line % 2 * 3, 1, 0x7a7488);
        c.fine(20, -15 + line * 3, if line == 4 { 6 } else { 13 }, 1, 0x7a7488);
    }
    // One slip of paper, written in something darker.
    c.fine(27, -9, 12, 14, INK);
    c.fine(28, -8, 10, 12, 0xe8e0d0);
    for line in 0..3 {
        c.fine(30, -5 + line * 3, 6, 2, 0x05030c);
    }
}

/// The light that nobody came to fetch, shining out between the boards, and later only the crate.
pub(super) fn crated_light(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 12, 4, INK, 0.35);
    c.fine(-5, -40, 42, 69, INK);
    c.fine(-3, -38, 38, 65, 0xa87850);
    let inside = if g.flags[RIVER_LIT] {
        0x3a2838
    } else {
        [0xffd36b, 0xffe08a][(t / 14 % 2) as usize]
    };
    for gap in [6, 18, 29] {
        c.fine(gap - 3, -36, 2, 61, inside);
    }
    for y in [-38, -10, 22] {
        c.fine(-5, y, 42, 7, INK);
        c.fine(-3, y + 1, 38, 5, PALE_WOOD);
    }
    c.fine(14, -40, 2, 69, 0xe8dcc0);
    c.rounded(9, -46, 12, 8, 3, 0xe8dcc0);
    c.fine(4, -26, 22, 13, INK);
    c.fine(5, -25, 20, 11, 0xf4ecd8);
    for line in 0..3 {
        c.fine(8, -23 + line * 3, 13 - line * 2, 1, 0x05030c);
    }
}

/// Eleven bags on a low shelf.
pub(super) fn payments(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 10, 3, INK, 0.3);
    for (shelf, many) in [(0, 4), (1, 4), (2, 3)] {
        let y = -16 + shelf * 15;
        for i in 0..many {
            let x = -1 + i * 9 + if many == 3 { 4 } else { 0 };
            c.rounded(x, y, 8, 11, 4, INK);
            c.rounded(x + 1, y + 2, 6, 8, 3, 0xb89868);
            c.fine(x + 2, y + 1, 4, 2, 0xe0b860);
        }
        c.fine(-3, y + 11, 38, 4, INK);
        c.fine(-2, y + 12, 36, 2, PALE_WOOD);
    }
}
