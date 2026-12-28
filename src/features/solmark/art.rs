//! What Solmark's cold coast and the ship that goes there look like: lamp posts without lamps, ice, and a lighthouse that
//! has become a cupboard.
use super::*;
use crate::engine::gfx::*;
use crate::features::quay::art::{beam_over, canvas, lighthouse, ship, Lamp, Tower, LAMP};
use crate::flags::solmark::{AT_SEA, BILL, COAST_LIT};
use crate::game::Figure;
use crate::world::tiles::{hash, P, T};

const WOOD: Rgb = 0x9a6a48;
const DARK_WOOD: Rgb = 0x6d4633;
const PALE_WOOD: Rgb = 0xd0a070;
const BRASS: Rgb = 0xc89a48;
const STONE: Rgb = 0x9aa0b4;
const FROST: Rgb = 0xe8f4fc;

/// The tile of the lighthouse door in Dimhaven, and where the ship lies there, by the middle of her keel.
const TALL_CUPBOARD: (i32, i32) = (5, 8);
const BERTH: (i32, i32) = (22, 37);

pub(super) fn all(g: &Game, mark: char) -> Vec<(i32, i32)> {
    let m = g.this_map();
    (0..m.h())
        .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
        .filter(|&(x, y)| m.raw(x, y) == mark)
        .collect()
}

pub(super) fn landmarks(g: &Game, figures: &mut Vec<Figure>) {
    match g.map {
        DIMHAVEN => {
            let tower = if g.flags[COAST_LIT] {
                Tower { bands: 0x4a5a8c, wall: 0xdcdce4, lamp: Lamp::Lit }
            } else {
                Tower { bands: 0x7a7484, wall: 0xb4b6c2, lamp: Lamp::Gone }
            };
            figures
                .push(Figure::own(TALL_CUPBOARD.0, TALL_CUPBOARD.1, move |g, t| lighthouse(&mut g.canvas, &tower, t)));
            figures.push(Figure::own(BERTH.0, BERTH.1, |g, t| ship(&mut g.canvas, true, t)));
        }
        CANDLE => {
            let sailing = g.flags[AT_SEA];
            for (x, y) in all(g, 'M') {
                figures.push(Figure::own(x, y, move |g, t| rigging(&mut g.canvas, sailing, t)));
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- the ship

/// The hull round the deck, and at sea the water rushing by.
pub(super) fn deck(g: &Game, c: &mut Canvas, t: i32) {
    if g.map != CANDLE {
        return;
    }
    let deck = |x: i32, y: i32| g.this_map().raw(x, y) != '~' && !matches!(g.this_map().raw(x, y), '1' | '2');
    let (wide, high) = (g.this_map().w(), g.this_map().h());
    if g.flags[AT_SEA] {
        wake(g, c, (wide, high), t);
    }
    for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))).filter(|&(x, y)| deck(x, y)) {
        let (px, py) = (x * P, y * P);
        let gangway = matches!(g.this_map().raw(x, y - 1), '1' | '2') && g.tile(g.map, x, y - 1) != '~';
        if !deck(x, y - 1) && !gangway {
            c.fine(px, py - 9, P, 11, INK);
            c.fine(px, py - 7, P, 7, WOOD);
            c.fine(px, py - 7, P, 2, PALE_WOOD);
        }
        if !deck(x, y + 1) {
            // Her side, down to the water, with a teal stripe and round windows.
            c.fine(px, py + P - 5, P, 40, INK);
            c.fine(px, py + P - 5, P, 3, PALE_WOOD);
            c.fine(px, py + P, P, 32, WOOD);
            c.fine(px, py + P + 8, P, 6, 0x3f8f98);
            c.fine(px, py + P + 20, P, 1, DARK_WOOD);
            c.fine(px, py + P + 27, P, 5, DARK_WOOD);
            if x % 3 == 0 {
                c.rounded(px + 10, py + P + 14, 12, 12, 5, INK);
                c.rounded(px + 12, py + P + 16, 8, 8, 4, 0xffd888);
            }
        }
        for (side, at) in [(-1, px - 7), (1, px + P - 1)] {
            if !deck(x + side, y) {
                c.fine(at, py - if deck(x, y - 1) { 0 } else { 9 }, 8, P + if deck(x, y - 1) { 0 } else { 9 }, INK);
                c.fine(at + 2, py, 4, P, WOOD);
                c.fine(at + 2, py, 1, P, PALE_WOOD);
            }
        }
    }
}

/// Long streaks of foam that slide past, so that she seems to move.
fn wake(g: &Game, c: &mut Canvas, (wide, high): (i32, i32), t: i32) {
    for i in 0..46 {
        let luck = hash(i, 91) as i32 & 0xffff;
        let long = 10 + luck % 26;
        let x = wide * P - (t * 2 + luck * 7) % (wide * P + 60);
        let y = (luck / 3) % (high * P);
        let dry = |x: i32| g.this_map().raw(x.div_euclid(P), y / P) != '~';
        if dry(x) || dry(x + long) {
            continue;
        }
        c.fine(x, y, long, 2, 0xbfe0f0);
        c.fine(x + 5, y + 3, long / 2, 1, 0x8ab8d8);
    }
}

/// The yards over the deck, high enough to walk under. The canvas starts at the mast's tile.
fn rigging(c: &mut Canvas, sailing: bool, t: i32) {
    let middle = P / 2;
    c.fine(middle - 6, -170, 13, 190, INK);
    c.fine(middle - 4, -168, 9, 186, WOOD);
    c.fine(middle - 4, -168, 3, 186, PALE_WOOD);
    for hoop in 0..5 {
        c.fine(middle - 5, -20 - hoop * 34, 11, 3, DARK_WOOD);
    }
    for (up, wide) in [(158, 52), (112, 68)] {
        if sailing {
            canvas(c, (middle + 1, -up), wide, 38, t);
            continue;
        }
        c.fine(middle - wide, -up - 2, wide * 2, 6, INK);
        c.fine(middle - wide + 1, -up - 1, wide * 2 - 2, 4, 0x7a5038);
        for lump in 0..wide / 6 {
            c.rounded(middle - wide + 2 + lump * 12, -up + 3, 12, 11, 4, INK);
            c.rounded(middle - wide + 3 + lump * 12, -up + 3, 10, 9, 4, 0xf0e8d8);
        }
    }
    let wave = t / 10 % 3;
    c.fine(middle + 4, -170 + wave, 22, 9, 0xe0604a);
    c.fine(middle + 20, -168 + wave, 6, 5, 0xffd36b);
}

/// Bright once the daylight goes: the bow lantern, the lamps on the masts, and the lit portholes.
pub(super) fn lights(g: &Game, c: &mut Canvas, t: i32) {
    let breath = ((t as f32 * 0.05).sin() * 2.0) as i32;
    match g.map {
        LAMPWALK => {
            for (x, y) in all(g, '!') {
                c.glow(x * T + 8, y * T - 2, 60 + breath, 0xffd080, 0.6);
            }
        }
        CUPBOARD if g.flags[COAST_LIT] => {
            for (x, y) in all(g, 'Q') {
                c.glow(x * T + 8, y * T - 6, 110 + breath, 0xffe8a0, 0.6);
            }
        }
        DIMHAVEN if g.flags[COAST_LIT] => beam_over(c, TALL_CUPBOARD, t),
        _ => {}
    }
    if g.shade().is_none() {
        return;
    }
    match g.map {
        CANDLE => {
            for (x, y) in all(g, 'l') {
                c.glow(x * T + 8, y * T - 8, 52 + breath, 0xffe08a, 0.55);
            }
            for (x, y) in all(g, 'M') {
                c.glow(x * T + 8, y * T - 6, 34 + breath, 0xffd080, 0.35);
            }
        }
        DIMHAVEN => {
            // For eleven years, the only lights on the coast were the ones that came by ship.
            c.glow(BERTH.0 * T + 8, BERTH.1 * T - 10, 60 + breath, 0xffe08a, 0.3);
            if !g.flags[COAST_LIT] {
                return;
            }
            c.glow(TALL_CUPBOARD.0 * T + 8, (TALL_CUPBOARD.1 + 1) * T - LAMP, 90 + breath, 0xffa830, 0.9);
            for (x, y) in all(g, 'L') {
                c.glow(x * T + 8, y * T - 4, 52 + breath, 0xffa830, 1.0);
            }
        }
        _ => {}
    }
}

/// Laid from the pier to the ship, with a rope on either side. Two tiles of it lie one behind the other.
pub(super) fn plank(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.fine(3, 0, 26, P, INK);
    c.fine(5, 0, 22, P, 0xb88858);
    for slat in 0..4 {
        c.fine(5, slat * 8, 22, 2, DARK_WOOD);
        c.fine(5, slat * 8 + 2, 22, 1, PALE_WOOD);
    }
    for x in [2, 28] {
        c.fine(x, 0, 2, P, 0xe8dcc0);
    }
}

pub(super) fn mast(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 13, 9, 4, INK, 0.35);
    c.rounded(4, 14, 25, 15, 6, INK);
    c.rounded(6, 16, 21, 11, 5, DARK_WOOD);
    c.fine(8, 18, 17, 2, 0xe8dcc0);
    c.fine(8, 22, 17, 2, 0xe8dcc0);
}

pub(super) fn bow_lamp(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 6, 2, INK, 0.35);
    c.fine(13, -8, 6, 36, INK);
    c.fine(15, -8, 2, 35, DARK_WOOD);
    c.rounded(6, -36, 20, 28, 6, INK);
    c.fine(9, -31, 14, 19, 0xffd36b);
    c.ellipse(8, -10, 2, 3 + t / 9 % 2, 0xffffff, 1.0);
    c.fine(6, -12, 20, 4, BRASS);
    c.fine(6, -36, 20, 4, BRASS);
    c.fine(14, -41, 4, 5, INK);
}

fn crate_at(c: &mut Canvas, x: i32, y: i32, size: i32) {
    c.fine(x, y, size, size, INK);
    c.fine(x + 2, y + 2, size - 4, size - 4, 0xa87850);
    c.fine(x + 2, y + 2, size - 4, 2, PALE_WOOD);
    c.fine(x + 2, y + size / 2 - 1, size - 4, 2, DARK_WOOD);
    c.fine(x + 4, y + 2, 2, size - 4, DARK_WOOD);
    c.fine(x + size - 6, y + 2, 2, size - 4, DARK_WOOD);
}

pub(super) fn crates(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.3);
    crate_at(c, 2, 4, 26);
    crate_at(c, 6, -14, 19);
}

pub(super) fn wheel(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 7, 3, INK, 0.3);
    c.fine(12, 6, 9, 24, INK);
    c.fine(14, 8, 5, 20, DARK_WOOD);
    let turn = if g.flags[AT_SEA] { (t as f32 * 0.02).sin() * 0.6 } else { 0.0 };
    for spoke in 0..8 {
        let angle = turn + spoke as f32 * std::f32::consts::TAU / 8.0;
        for far in 0..17 {
            let at = (16.0 + angle.cos() * far as f32, angle.sin() * far as f32);
            c.fine(at.0 as i32 - 1, at.1 as i32 - 1, 3, 3, if far > 13 { INK } else { WOOD });
        }
    }
    for step in 0..60 {
        let angle = step as f32 * std::f32::consts::TAU / 60.0;
        for (far, colour) in [(13.0, INK), (11.0, PALE_WOOD), (9.0, INK)] {
            c.fine((16.0 + angle.cos() * far) as i32, (angle.sin() * far) as i32, 2, 2, colour);
        }
    }
    c.rounded(13, -3, 7, 7, 3, INK);
    c.rounded(14, -2, 5, 5, 2, BRASS);
}

pub(super) fn bunk(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    let blanket = [0x5f7ab8, 0xb85a5a, 0x5a9a78][hash(tx, ty) as usize % 3];
    c.ellipse(8, 15, 11, 3, INK, 0.3);
    c.rounded(-2, -16, 36, 48, 5, INK);
    c.rounded(0, -14, 32, 44, 4, WOOD);
    c.rounded(3, -11, 26, 38, 4, 0xf0e8d8);
    c.rounded(6, -10, 20, 11, 4, 0xffffff);
    c.fine(3, 3, 26, 24, blanket);
    for (i, colour) in [0xf0d890, 0xe8e4f0, 0xf0d890, 0xe8e4f0].into_iter().enumerate() {
        let i = i as i32;
        c.fine(5 + i % 2 * 13, 6 + i / 2 * 11, 8, 7, colour);
    }
    c.fine(3, 3, 26, 2, 0xffffff);
    c.fine(0, 27, 32, 3, PALE_WOOD);
}

// ---------------------------------------------------------------- the coast

/// The post, the arm, and a brass plate. No lamp, until the coast has its light back.
pub(super) fn bare_post(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 5, 2, INK, 0.3);
    c.fine(13, -26, 6, 54, INK);
    c.fine(15, -25, 2, 52, 0x8a90a8);
    c.rounded(10, 22, 12, 8, 3, INK);
    c.fine(12, 24, 8, 4, 0x5a6078);
    c.fine(7, -28, 18, 4, INK);
    c.fine(8, -27, 16, 1, 0x8a90a8);
    // Two hooks that hold nothing.
    for x in [6, 24] {
        c.fine(x, -28, 2, 8, INK);
        c.fine(if x == 6 { x + 2 } else { x - 2 }, -22, 2, 2, INK);
    }
    c.fine(12, 2, 8, 6, INK);
    c.fine(13, 3, 6, 4, 0xe0b860);
    if g.flags[COAST_LIT] {
        for x in [6, 24] {
            hung_lantern(c, x + 1, -20);
        }
    }
}

/// A small street lantern on a hook. Given: the middle of its top.
pub(super) fn hung_lantern(c: &mut Canvas, x: i32, y: i32) {
    c.fine(x - 1, y - 3, 2, 4, INK);
    c.rounded(x - 7, y, 14, 18, 4, INK);
    c.fine(x - 5, y + 4, 10, 11, 0xffd36b);
    c.fine(x - 2, y + 6, 4, 8, 0xffffff);
    c.fine(x - 6, y + 1, 12, 3, BRASS);
    c.fine(x - 5, y + 15, 10, 2, BRASS);
}

/// The way down to the Lamplighters' Walk, once Tine has moved the rug.
pub(super) fn hatch(g: &Game, c: &mut Canvas, _: i32) {
    if g.map != DIMHOMES || !g.flags[BILL] {
        return;
    }
    for (x, y) in all(g, 'H') {
        let (x, y) = (x * P, y * P);
        c.fine(x - 1, y - 1, 34, 34, INK);
        c.fine(x + 1, y + 1, 30, 30, 0x1a1424);
        for step in 0..4 {
            c.fine(x + 3, y + 4 + step * 7, 26, 3, [0x3a2c38, 0x5a4240, 0x7a5a48, WOOD][step as usize]);
        }
        // The lid leans against the wall, with an iron ring.
        c.fine(x - 1, y - 27, 34, 27, INK);
        c.fine(x + 1, y - 25, 30, 23, WOOD);
        for plank in 1..4 {
            c.fine(x + 1 + plank * 8, y - 25, 1, 23, DARK_WOOD);
        }
        c.rounded(x + 11, y - 18, 10, 10, 5, INK);
        c.rounded(x + 13, y - 16, 6, 6, 3, WOOD);
    }
}

/// The small flame that every lamp on the coast was lit from, in its cracked glass, on a stone.
pub(super) fn pilot(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 10, 3, INK, 0.35);
    c.rounded(-2, 10, 36, 20, 4, INK);
    c.rounded(0, 12, 32, 16, 3, STONE);
    c.fine(2, 12, 28, 2, 0xc8ccdc);
    c.fine(9, 19, 14, 6, INK);
    c.fine(10, 20, 12, 4, BRASS);
    c.rounded(5, -20, 22, 32, 8, INK);
    c.rounded(7, -18, 18, 28, 6, 0x4a5478);
    c.rounded(8, -10, 16, 18, 6, 0x8a6a58);
    let flicker = t / 8 % 3;
    c.rounded(12, -6 - flicker, 8, 14 + flicker, 4, 0xffb040);
    c.rounded(14, -1, 4, 8, 2, 0xffffff);
    c.fine(9, -15, 2, 14, 0xd8e4f8);
    for (i, x) in [21, 20, 22, 20].into_iter().enumerate() {
        c.fine(x, -14 + i as i32 * 3, 1, 3, 0xe8f0ff);
    }
    c.fine(3, 8, 26, 4, INK);
    c.fine(4, 9, 24, 2, BRASS);
    c.fine(8, -23, 16, 4, INK);
    c.fine(9, -22, 14, 2, BRASS);
}

/// What the great lantern of the town used to stand on, three tiles of steps and a flowerpot.
pub(super) fn plinth(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 15, 4, INK, 0.3);
    for (inset, y, tall) in [(-12, 18, 12), (-6, 8, 12), (2, -16, 26)] {
        c.rounded(inset, y, P - inset * 2, tall, 3, INK);
        c.rounded(inset + 2, y + 2, P - inset * 2 - 4, tall - 4, 2, STONE);
        c.fine(inset + 3, y + 2, P - inset * 2 - 6, 2, 0xc8ccdc);
    }
    c.fine(8, -8, 16, 10, INK);
    c.fine(9, -7, 14, 8, BRASS);
    for line in 0..3 {
        c.fine(11, -5 + line * 2, 10, 1, 0x7a5a28);
    }
    if g.flags[BILL] {
        for (x, y) in [(-6, 11), (0, 13), (26, 11), (32, 13)] {
            c.fine(x, y, 5, 1, 0xffffff);
        }
    }
    c.rounded(9, -27, 14, 13, 3, INK);
    c.rounded(11, -25, 10, 9, 2, 0xb8644a);
    c.fine(9, -28, 14, 4, INK);
    c.fine(10, -27, 12, 2, 0xd88a68);
    c.fine(15, -36, 2, 9, 0x4a7a58);
    c.rounded(12, -41, 8, 7, 3, INK);
    c.rounded(13, -40, 6, 5, 2, 0xe8e0f0);
}

/// Fish on a line between two poles.
pub(super) fn rack(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    c.ellipse(8, 14, 9, 2, INK, 0.25);
    for x in [0, 28] {
        c.fine(x, -16, 5, 46, INK);
        c.fine(x + 1, -15, 3, 44, WOOD);
    }
    c.fine(-3, -14, 38, 5, INK);
    c.fine(-2, -13, 36, 2, PALE_WOOD);
    for i in 0..3 {
        let sway = (((t + i * 23 + tx * 9 + ty) as f32 * 0.04).sin() * 1.2).round() as i32;
        let (x, colour) = (6 + i * 8 + sway, [0xb8c4d4, 0xd0b8a8, 0xa8b8c8][i as usize]);
        c.fine(x + 1, -10, 2, 4, INK);
        c.rounded(x - 2, -7, 8, 19, 4, INK);
        c.rounded(x - 1, -6, 6, 16, 3, colour);
        c.fine(x, -5, 2, 13, 0xf0f4fa);
        c.fine(x - 2, 11, 3, 5, INK);
        c.fine(x + 3, 11, 3, 5, INK);
    }
}

/// The ribs of a wreck, standing out of the shingle on both sides of the keel. The tile is the middle of it.
pub(super) fn ribs(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 12, 34, 5, 0x5a5464, 0.4);
    for i in -3..=3i32 {
        let (x, tall) = (16 + i * 17, 46 - i * i * 3);
        for up in 0..tall {
            let bend = up * up / (tall * 2);
            let lean = if i < 0 { -bend } else { bend } / 2;
            c.fine(x + lean - 1, 18 - up, 8, 1, INK);
            c.fine(x + lean + 1, 18 - up, 4, 1, if up % 9 == 0 { DARK_WOOD } else { 0x8a7468 });
        }
    }
    c.rounded(-42, 14, 116, 11, 4, INK);
    c.rounded(-40, 16, 112, 7, 3, 0x7a6660);
    c.fine(-38, 16, 108, 2, 0xa8948a);
    // The last plank, with her name on it.
    c.fine(24, 2, 36, 11, INK);
    c.fine(26, 4, 32, 7, 0x8a7468);
    for x in [29, 34, 37, 43, 47, 52] {
        c.fine(x, 6, 3, 3, 0xe8dcc0);
    }
}

pub(super) fn ice(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    let bob = (((t + tx * 31 + ty * 17) as f32 * 0.03).sin() * 1.5).round() as i32;
    let tilt = hash(tx, ty) as i32 % 5;
    c.ellipse(8, 10, 14, 5, 0x24507f, 0.45);
    c.rounded(-9, 4 + bob, 50, 18, 8, 0x4a78a8);
    c.rounded(-9, bob, 50, 17, 8, 0x9cc4e0);
    c.rounded(-7, bob, 46, 12, 6, FROST);
    c.rounded(2 + tilt, -10 + bob, 20, 17, 6, 0x9cc4e0);
    c.rounded(4 + tilt, -10 + bob, 14, 13, 5, 0xffffff);
    c.fine(22, 4 + bob, 12, 1, 0x9cc4e0);
}

/// Two leaves of a tall gate, one to a tile, with the wheel that works it between them.
pub(super) fn towpath_gate(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    let left = g.this_map().raw(tx - 1, ty) != 'G';
    gate_leaf(c, -28);
    let post = if left { -4 } else { 28 };
    c.fine(post, -36, 8, 66, INK);
    c.fine(post + 2, -34, 4, 62, STONE);
    if left {
        c.rounded(24, -14, 16, 16, 7, INK);
        c.rounded(26, -12, 12, 12, 5, 0x8a5048);
        c.rounded(29, -9, 6, 6, 2, INK);
    }
}

fn gate_leaf(c: &mut Canvas, top: i32) {
    let tall = 26 - top;
    c.fine(0, top, P, tall, INK);
    c.fine(1, top + 2, P - 2, tall - 4, 0x6a5a50);
    for x in (1..P - 2).step_by(8) {
        c.fine(x, top + 2, 6, tall - 4, 0x8a7460);
        c.fine(x, top + 2, 1, tall - 4, 0xb09a80);
    }
    for y in [top + 8, top + tall - 12] {
        c.fine(0, y, P, 5, INK);
        c.fine(0, y + 1, P, 3, 0x4a5068);
    }
}

/// One of the five pieces of the lock's gates. The river stands higher behind them, and a little comes through.
pub(super) fn lock_gate(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    gate_leaf(c, -8);
    c.fine(0, -12, P, 6, INK);
    c.fine(0, -11, P, 4, PALE_WOOD);
    for i in 0..3 {
        let x = (hash(tx + i, ty) % 26) as i32;
        c.fine(x, 4 + (t / 3 + i * 9) % 18, 2, 7, 0xd8ecf8);
    }
    c.fine(0, 25, P, 5, 0xbfe0f0);
    c.fine((t / 6 + tx * 7) % 24, 28, 8, 3, 0xffffff);
    // The long beam that pushes them, over the middle.
    if g.this_map().raw(tx - 1, ty) != 'H' || g.this_map().raw(tx + 1, ty) != 'H' {
        c.fine(12, -20, 8, 12, INK);
        c.fine(14, -18, 4, 10, STONE);
    }
}

/// The lock-keeper's long, thin house, with a geranium on the roof.
pub(super) fn narrowboat(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    let bob = ((t as f32 * 0.03).sin() * 1.2).round() as i32;
    c.ellipse(8, 13, 33, 5, 0x24507f, 0.5);
    c.rounded(-50, 8 + bob, 132, 20, 8, INK);
    c.rounded(-48, 10 + bob, 128, 16, 6, 0x2f5a4c);
    c.fine(-44, 12 + bob, 120, 3, 0xe0b860);
    c.fine(-34, -16 + bob, 92, 28, INK);
    c.fine(-32, -14 + bob, 88, 24, 0xa8483f);
    c.fine(-36, -20 + bob, 96, 7, INK);
    c.fine(-34, -18 + bob, 92, 3, 0xd8c8a8);
    for x in [-24, -4, 16] {
        c.rounded(x, -9 + bob, 13, 13, 6, INK);
        c.rounded(x + 2, -7 + bob, 9, 9, 4, 0xffd888);
    }
    c.fine(38, -10 + bob, 13, 20, INK);
    c.fine(40, -8 + bob, 9, 18, 0x3f7a68);
    c.fine(46, bob, 2, 2, 0xffd36b);
    // The geranium, and smoke from the stove.
    c.fine(8, -28 + bob, 11, 9, INK);
    c.fine(10, -26 + bob, 7, 6, 0xb8644a);
    c.rounded(5, -38 + bob, 17, 12, 5, INK);
    c.rounded(7, -36 + bob, 13, 8, 4, 0x4a8a58);
    for (x, y) in [(8, -37), (14, -39), (17, -34)] {
        c.rounded(x, y + bob, 5, 5, 2, 0xf0604a);
    }
    c.fine(-26, -34 + bob, 8, 16, INK);
    c.fine(-24, -32 + bob, 4, 13, 0x5a6078);
    for puff in 0..3 {
        let up = (t / 3 + puff * 14) % 42;
        c.ellipse(-11 + up / 12, -18 - up / 2, 2 + up / 14, 2 + up / 16, 0xd8dce8, 0.5 - up as f32 / 100.0);
    }
}

// ---------------------------------------------------------------- the Tall Cupboard and the Cold Larder

/// A shelf of jars.
pub(super) fn jars(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.3);
    c.fine(-1, -22, 34, 52, INK);
    c.fine(1, -20, 30, 48, DARK_WOOD);
    for shelf in 0..2 {
        let y = -18 + shelf * 24;
        for i in 0..3 {
            let colour = [0x9ab860, 0xd88a50, 0xe8d8a0, 0xa86088][hash(tx * 3 + i, ty * 2 + shelf) as usize % 4];
            let x = 2 + i * 10;
            c.rounded(x, y + 2, 9, 16, 3, INK);
            c.rounded(x + 1, y + 5, 7, 12, 2, colour);
            c.fine(x + 2, y + 6, 1, 8, 0xffffff);
            c.fine(x + 1, y + 1, 7, 3, 0xe8dcc0);
        }
        c.fine(0, y + 18, 32, 4, INK);
        c.fine(1, y + 19, 30, 2, PALE_WOOD);
    }
}

/// Street lanterns that have gone cold, in straw.
pub(super) fn lamp_crates(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    c.ellipse(8, 14, 10, 3, INK, 0.35);
    let left = if g.flags[COAST_LIT] { 0 } else { 2 };
    for i in 0..left {
        let x = 3 + i * 14 + (hash(tx, ty + i) % 3) as i32;
        c.rounded(x, -14, 12, 20, 4, INK);
        c.fine(x + 2, -10, 8, 13, 0x5a6884);
        c.fine(x + 3, -9, 2, 9, 0x9aa8c4);
        c.fine(x + 1, -14, 10, 3, 0x8a7a50);
    }
    for i in 0..9 {
        c.fine(1 + i * 3, 1 + i % 3, 5, 2, 0xd8bc70);
    }
    c.fine(-1, 4, 34, 26, INK);
    c.fine(1, 6, 30, 22, 0xa87850);
    c.fine(1, 6, 30, 2, PALE_WOOD);
    c.fine(1, 16, 30, 2, DARK_WOOD);
    c.fine(9, 11, 15, 11, INK);
    c.fine(10, 12, 13, 9, 0xf0e8d8);
    for line in 0..3 {
        c.fine(12, 14 + line * 2, 9, 1, 0x3a3448);
    }
}

/// What the Douters have bought up the river: lanterns, night lights and paper lamps, all of them out, on a shelf.
pub(super) fn bought_lights(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.3);
    c.fine(-1, -22, 34, 52, INK);
    c.fine(1, -20, 30, 48, 0x4a4a5a);
    for shelf in 0..2 {
        let y = -18 + shelf * 24;
        for i in 0..3 {
            let (x, luck) = (2 + i * 10, hash(tx * 5 + i, ty * 3 + shelf));
            let colour = [0x5a6884, 0x7a6a78, 0x6a7a70, 0x84705a][luck as usize % 4];
            let tall = 10 + (luck / 7 % 3) as i32 * 3;
            c.rounded(x, y + 18 - tall, 9, tall, 3, INK);
            c.rounded(x + 1, y + 19 - tall, 7, tall - 2, 3, colour);
            c.fine(x + 2, y + 21 - tall, 1, tall - 6, 0xa8b4cc);
            // The price, on a string.
            c.fine(x + 4, y + 13, 5, 4, 0xf0e8d8);
        }
        c.fine(0, y + 18, 32, 4, INK);
        c.fine(1, y + 19, 30, 2, 0x8a8a9a);
    }
}

/// A paper in a black frame, on a stand of its own.
pub(super) fn bill_of_sale(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 8, 3, INK, 0.35);
    c.fine(6, 8, 4, 22, INK);
    c.fine(22, 8, 4, 22, INK);
    c.fine(-2, -26, 36, 40, INK);
    c.fine(0, -24, 32, 36, 0x4a4a5a);
    c.fine(3, -21, 26, 30, 0xf4ecd8);
    c.fine(8, -18, 16, 3, 0x3a3448);
    for line in 0..5 {
        c.fine(6, -12 + line * 3, 20 - line % 2 * 5, 1, 0x8a8090);
    }
    // Two signatures: one in ordinary ink, and one that is darker than it should be.
    c.fine(6, 4, 8, 2, 0x6a6480);
    c.fine(17, 2, 10, 5, 0x05030c);
    c.fine(2, 11, 28, 2, BRASS);
}

/// Where the great lamp stood: its iron ring, with nothing in it but a cobweb, or with the Coast Light.
pub(super) fn empty_bracket(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 13, 20, 6, INK, 0.3);
    c.fine(-12, 16, 56, 14, INK);
    c.fine(-10, 18, 52, 10, 0x5a5e74);
    c.fine(-10, 18, 52, 2, 0x8a90a8);
    for x in [-10, 36] {
        c.fine(x, -30, 7, 48, INK);
        c.fine(x + 2, -28, 3, 46, 0x7a8098);
    }
    for step in 0..70 {
        let angle = step as f32 * std::f32::consts::TAU / 70.0;
        let at = |far: (f32, f32)| ((16.0 + angle.cos() * far.0) as i32, (-14.0 + angle.sin() * far.1) as i32);
        for (far, colour) in [((25.0, 21.0), INK), ((23.0, 19.0), 0x8a90a8), ((21.0, 17.0), INK)] {
            let (x, y) = at(far);
            c.fine(x, y, 3, 3, colour);
        }
    }
    if g.flags[COAST_LIT] {
        c.ellipse(8, -6, 9 + t / 9 % 2, 9, 0xffc14d, 1.0);
        c.ellipse(8, -6, 6, 6, 0xffe8a0, 1.0);
        return c.ellipse(8, -6, 3, 3, 0xffffff, 1.0);
    }
    // A cobweb in it, with somebody at home.
    for i in 0..12 {
        c.fine(2 + i, -28 + i, 1, 1, 0xd8dce8);
        c.fine(8 + i / 2, -31 + i * 2 / 3, 1, 1, 0xd8dce8);
    }
    c.rounded(12, -20, 4, 4, 2, INK);
}
