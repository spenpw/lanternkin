//! The sights of Lanternquay: the lighthouse, the ship in the harbour, barges, stalls and bottled light.
use super::*;
use crate::engine::gfx::*;
use crate::game::Figure;
use crate::world::tiles::{hash, P, T};

/// The tile of the lighthouse door.
const DOOR: (i32, i32) = (47, 8);
/// How far above the bottom of that tile the lamp burns.
pub(in crate::features) const LAMP: i32 = 78;
/// The lantern stalls, by their letters on the map.
const STALLS: [char; 3] = ['m', 'y', 'i'];
/// Where the big ship lies, by the middle of her keel: on the slip, and then at the end of the pier with a plank out.
const SHIP: (i32, i32) = (44, 35);
const AT_THE_PIER: (i32, i32) = (43, 35);

pub(super) fn landmarks(g: &Game, figures: &mut Vec<Figure>) {
    if g.map == QUAY {
        figures.push(Figure::own(DOOR.0, DOOR.1, |g, t| {
            let lamp = if g.flags[QUAY_LIT] { Lamp::Lit } else { Lamp::Low };
            lighthouse(&mut g.canvas, &Tower { bands: 0x3f8f98, wall: 0xe8e4dc, lamp }, t);
        }));
        let sails = g.flags[QUAY_LIT] && g.flags[F_END];
        let at = if sails { AT_THE_PIER } else { SHIP };
        figures.push(Figure::own(at.0, at.1, move |g, t| ship(&mut g.canvas, sails, t)));
    }
    if g.map == PLAYHOUSE {
        figures.push(Figure::own(3, 0, |g, _| curtain(&mut g.canvas)));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::features) enum Lamp {
    Lit,
    Low,
    /// Nothing behind the glass at all.
    Gone,
}

pub(in crate::features) struct Tower {
    pub bands: Rgb,
    pub wall: Rgb,
    pub lamp: Lamp,
}

/// A tower of whitewashed stone with two painted bands. The canvas starts at the door's tile.
pub(in crate::features) fn lighthouse(c: &mut Canvas, tower: &Tower, t: i32) {
    let lit = tower.lamp == Lamp::Lit;
    let (middle, foot) = (P / 2, P);
    let shades = [(-10, 3), (-3, 2), (5, 1), (10, 0)];
    c.ellipse(8, 14, 44, 7, INK, 0.3);
    let tall = 132;
    for row in 0..tall {
        let y = foot - row;
        // It swells at the foot and narrows all the way up.
        let half = 44 - row * 17 / tall + (26 - row).max(0) * (26 - row).max(0) / 40;
        let band = (46..68).contains(&row) || (92..112).contains(&row);
        let base = if band { tower.bands } else { tower.wall };
        let seam = row % 10 == 0;
        c.fine(middle - half - 2, y, half * 2 + 4, 1, INK);
        c.fine(middle - half, y, half * 2, 1, ramp(base, if seam { 1 } else { 2 }));
        for (from, level) in shades {
            let x = middle + from * half / 10;
            let level = if seam { u8::max(level, 1) - 1 } else { level };
            c.fine(x, y, middle + half - x, 1, shade(base, level));
        }
        if !seam {
            let joint = (hash(row / 10, 3) % 24) as i32;
            for x in (middle - half + joint..middle + half).step_by(24) {
                c.fine(x, y, 1, 1, ramp(base, 1));
            }
        }
    }
    // Small windows that climb with the stairs.
    for (i, up) in [48, 82, 114].into_iter().enumerate() {
        let x = middle + [-14, 8, -8][i];
        c.rounded(x - 6, foot - up - 16, 14, 20, 6, INK);
        c.rounded(x - 4, foot - up - 14, 10, 16, 5, if lit { 0xffe08a } else { 0x3a4468 });
        c.fine(x, foot - up - 14, 2, 16, INK);
    }
    // The door, with a step.
    c.rounded(middle - 14, foot - 40, 28, 42, 13, INK);
    c.rounded(middle - 11, foot - 37, 22, 38, 11, 0x7a4a34);
    c.fine(middle - 1, foot - 36, 2, 36, 0x5a3428);
    c.fine(middle + 4, foot - 18, 3, 3, 0xffd36b);
    c.fine(middle - 18, foot - 2, 36, 4, 0xb8b0a8);
    // The gallery, its rail, the lamp room and the roof.
    let deck = foot - tall;
    c.fine(middle - 38, deck - 2, 76, 8, INK);
    c.fine(middle - 36, deck, 72, 4, 0x8a8494);
    for x in (-34..=34).step_by(8) {
        c.fine(middle + x, deck - 14, 2, 12, INK);
    }
    c.fine(middle - 36, deck - 15, 74, 3, INK);
    c.fine(middle - 20, deck - 46, 40, 44, INK);
    let glass = if lit { 0xfff0b0 } else { 0x4a5a80 };
    c.fine(middle - 18, deck - 44, 36, 42, glass);
    if tower.lamp != Lamp::Gone {
        let flame = if lit { 14 } else { 4 };
        c.ellipse(middle / RES, (deck - 24) / RES, flame / 2 + (t / 9 % 2), flame / 2 + 1, 0xffc14d, 1.0);
        c.ellipse(middle / RES, (deck - 24) / RES, flame / 4 + 1, flame / 4 + 1, 0xffffff, 1.0);
    }
    for x in [-18, -6, 6, 17] {
        c.fine(middle + x, deck - 44, 2, 42, INK);
    }
    for row in 0..24 {
        let half = 26 - row * row / 24;
        c.fine(middle - half - 2, deck - 46 - row, half * 2 + 4, 1, INK);
        c.fine(middle - half, deck - 46 - row, half * 2, 1, ramp(tower.bands, 1));
        c.fine(middle - half, deck - 46 - row, half, 1, ramp(tower.bands, if row % 6 == 0 { 3 } else { 2 }));
    }
    c.fine(middle - 2, deck - 80, 4, 12, INK);
    c.ellipse(middle / RES, (deck - 82) / RES, 2, 2, 0xffd36b, 1.0);
}

/// Hung along the back of the stage and gathered at both sides. The canvas starts at its left end.
fn curtain(c: &mut Canvas) {
    let wide = 14 * P;
    c.fine(-8, 4, wide + 16, 6, INK);
    c.fine(-7, 5, wide + 14, 3, 0xd8a848);
    for x in (0..wide).step_by(2) {
        let side = x.min(wide - x);
        let long = if side < 34 { 58 } else { 24 + (x / 2 % 28 - 14).abs() / 2 };
        let fold = [0xb8344a, 0xa02a44, 0x7f2038, 0x9a2840][(x / 4 % 4) as usize];
        c.fine(x, 10, 2, long, fold);
        c.fine(x, 8 + long, 2, 3, 0xe8b850);
        c.fine(x, 11 + long, 2, 1, INK);
    }
}

fn shade(base: Rgb, level: u8) -> Rgb {
    if level == 2 {
        base
    } else {
        ramp(base, level)
    }
}

/// The light over the city, going round.
pub(super) fn beam(g: &Game, c: &mut Canvas, t: i32) {
    if g.map == QUAY && g.flags[QUAY_LIT] {
        beam_over(c, DOOR, t);
    }
}

/// Goes round from the top of the lighthouse with this doorstep.
pub(in crate::features) fn beam_over(c: &mut Canvas, door: (i32, i32), t: i32) {
    let (x, y) = (door.0 * T + 8, (door.1 + 1) * T - LAMP);
    let turn = t as f32 * 0.012;
    for side in [0.0, std::f32::consts::PI] {
        let (dx, dy) = ((turn + side).cos(), (turn + side).sin() * 0.45);
        for far in 1..26 {
            let reach = far as f32 * 12.0;
            let wide = 3 + far * 2 / 3;
            let at = (x + (dx * reach) as i32, y + (dy * reach) as i32);
            c.ellipse(at.0, at.1, wide + 5, wide, 0xfff0b8, 0.13 * (1.0 - far as f32 / 27.0));
        }
    }
}

pub(super) fn glow(g: &Game, c: &mut Canvas, t: i32) {
    let breath = ((t as f32 * 0.05).sin() * 2.0) as i32;
    match g.map {
        QUAY => {
            let lit = g.flags[QUAY_LIT];
            let (reach, strength) = if lit { (70, 0.6) } else { (18, 0.35) };
            c.glow(DOOR.0 * T + 8, (DOOR.1 + 1) * T - LAMP, reach + breath, 0xffe08a, strength);
            for (x, y) in STALLS.iter().filter_map(|mark| g.this_map().find(*mark)) {
                c.glow(x * T + 14, y * T, if lit { 40 } else { 18 } + breath, 0xffb070, 0.35);
            }
        }
        QUAYLIGHT => {
            if let Some((x, y)) = g.this_map().find('O') {
                let reach = if g.flags[QUAY_LIT] { 90 } else { 22 };
                c.glow(x * T + 8, y * T, reach + breath, 0xffe8a0, 0.6);
            }
        }
        _ => {}
    }
}

/// The Second Candle, with her sails still tied up or ready to go. The canvas starts at the tile under the middle of her keel.
pub(in crate::features) fn ship(c: &mut Canvas, sails: bool, t: i32) {
    let bob = ((t as f32 * 0.03).sin() * 1.6).round() as i32;
    c.ellipse(8, 16, 58, 9, 0x24507f, 0.55);
    let deck = -14 + bob;
    // Masts first, then the hull in front of them.
    for (x, tall) in [(-52, 120), (14, 150), (74, 104)] {
        c.fine(x - 3, deck - tall, 8, tall + 8, INK);
        c.fine(x - 1, deck - tall + 2, 4, tall + 6, 0x9a6a48);
        for (up, wide) in [(tall * 3 / 4, 24), (tall * 2 / 5, 34)] {
            if sails {
                // The plank comes aboard beside the last mast, so its sails are kept narrow.
                let wide = if x > 50 { 20 } else { wide };
                canvas(c, (x + 1, deck - up), wide, tall / 3 - 6, t);
                continue;
            }
            c.fine(x - wide, deck - up - 2, wide * 2, 5, INK);
            c.fine(x - wide + 1, deck - up - 1, wide * 2 - 2, 3, 0x7a5038);
            // A furled sail, tied up under the yard.
            for lump in 0..wide / 6 {
                c.rounded(x - wide + 4 + lump * 12, deck - up + 3, 11, 9, 4, 0xb8ac98);
                c.rounded(x - wide + 5 + lump * 12, deck - up + 3, 9, 7, 3, 0xf0e8d8);
            }
        }
        for rung in 0..tall / 10 {
            c.fine(x + 4 + rung * 2, deck - tall + rung * 10, 1, 10, 0x4a3a40);
            c.fine(x - 3 - rung * 2, deck - tall + rung * 10, 1, 10, 0x4a3a40);
        }
        let wave = (t / 10 + x) % 3;
        c.fine(x + 1, deck - tall - 6 + wave, 16, 7, 0xe0604a);
        c.fine(x + 12, deck - tall - 5 + wave, 5, 5, 0xffd36b);
    }
    for row in 0..44 {
        // Raised at both ends, and round below.
        let y = deck + row;
        let round = (row - 14).max(0);
        let (left, right) = (-104 + row / 2 + round * round / 26, 126 - row - round * round / 22);
        c.fine(left - 2, y, right - left + 4, 1, INK);
        let plank = match row {
            0..=3 => 0xc89468,
            14..=19 => 0x3f8f98,
            _ if row % 6 == 0 => 0x5f3c2c,
            _ if row > 32 => 0x6d4633,
            _ => 0x8a5a40,
        };
        c.fine(left, y, right - left, 1, plank);
    }
    for (x, y, w, h) in [(-104, deck - 16, 44, 18), (92, deck - 10, 32, 12)] {
        c.fine(x - 2, y - 2, w + 4, h + 4, INK);
        c.fine(x, y, w, h, 0x9a6a48);
        c.fine(x, y, w, 3, 0xd0a070);
    }
    for i in 0..3 {
        c.fine(-96 + i * 13, deck - 10, 8, 7, INK);
        c.fine(-95 + i * 13, deck - 9, 6, 5, 0xffd888);
    }
    for i in 0..6 {
        c.rounded(-66 + i * 26, deck + 22, 9, 9, 4, INK);
        c.rounded(-64 + i * 26, deck + 24, 5, 5, 2, 0xffd888);
    }
    for (x, y) in [(-108, -26), (124, -18)] {
        c.rounded(x, deck + y, 9, 12, 3, INK);
        c.fine(x + 2, deck + y + 2, 5, 8, 0xffc14d);
    }
}

/// One sail under its yard, full of wind, with a small candle on it if there's room.
pub(in crate::features) fn canvas(c: &mut Canvas, (x, y): (i32, i32), wide: i32, long: i32, t: i32) {
    for row in 0..long {
        // It bellies out in the middle and is cut in a curve along its foot.
        let belly = (row * (long - row) * 5) / (long * long / 4).max(1);
        let half = wide - 3 + belly + ((t / 16 + row / 9) % 2);
        c.fine(x - half - 1, y + row, half * 2 + 2, 1, INK);
        c.fine(x - half, y + row, half * 2, 1, if row % 12 == 11 { 0xd8ccb8 } else { 0xf4ecdc });
        c.fine(x + half - half / 3, y + row, half / 3, 1, 0xd8ccb8);
    }
    c.fine(x - wide, y + long, wide * 2, 2, INK);
    c.fine(x - wide - 3, y - 3, wide * 2 + 6, 5, INK);
    c.fine(x - wide - 2, y - 2, wide * 2 + 4, 3, 0x7a5038);
    if wide > 30 {
        let y = y + long / 2;
        c.fine(x - 4, y - 2, 8, 14, 0x3f8f98);
        c.ellipse(x / RES, (y - 7) / RES, 3, 4, 0xe89a3a, 1.0);
        c.ellipse(x / RES, (y - 6) / RES, 1, 2, 0xfff0a0, 1.0);
    }
}

/// A barge on the canal with a lantern at each end.
pub(super) fn barge(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    let bob = (((t + tx * 31 + ty * 17) as f32 * 0.04).sin() * 1.5).round() as i32;
    c.ellipse(8, 11, 15, 4, 0x24507f, 0.5);
    c.rounded(-14, 9 + bob, 60, 15, 7, INK);
    c.rounded(-12, 11 + bob, 56, 11, 5, 0x9a5a48);
    c.fine(-6, 11 + bob, 44, 2, 0xd09070);
    let crop = [0xe07050, 0x7ab060, 0xe8c060][hash(tx, ty) as usize % 3];
    for i in 0..4 {
        c.rounded(i * 8, 4 + bob, 9, 9, 4, INK);
        c.rounded(i * 8 + 1, 5 + bob, 7, 7, 3, crop);
    }
    for x in [-10, 36] {
        c.fine(x + 2, -6 + bob, 2, 16, INK);
        c.rounded(x - 1, -10 + bob, 8, 10, 3, INK);
        c.fine(x + 1, -8 + bob, 4, 6, 0xffc14d);
    }
}

/// A stall hung all over with paper lanterns.
pub(super) fn stall(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 15, 15, 4, INK, 0.25);
    for x in [-10, 38] {
        c.fine(x, -26, 5, 58, INK);
        c.fine(x + 1, -25, 3, 56, 0x9a6a48);
    }
    c.fine(-12, 10, 58, 20, INK);
    c.fine(-10, 12, 54, 16, 0xa87048);
    c.fine(-10, 12, 54, 3, 0xe0b080);
    for i in 0..7 {
        let colour = if i % 2 == 0 { 0x3f8f98 } else { 0xf4ecd8 };
        c.fine(-14 + i * 9, -34, 9, 12, colour);
        c.rounded(-14 + i * 9, -26, 9, 8, 4, colour);
    }
    c.fine(-15, -36, 65, 2, INK);
    let lit = g.flags[QUAY_LIT];
    for (i, colour) in [0xe8604a, 0xffc14d, 0x7ab0e0, 0xe890b8].into_iter().enumerate() {
        let i = i as i32;
        let sway = (((t + i * 20) as f32 * 0.05).sin() * 1.4).round() as i32;
        let colour = if lit { colour } else { lerp(colour, 0x3a3a5c, 110) };
        c.fine(-2 + i * 11, -18, 1, 6, INK);
        c.rounded(-7 + i * 11 + sway, -13, 11, 13, 5, INK);
        c.rounded(-6 + i * 11 + sway, -12, 9, 11, 4, colour);
        c.fine(-3 + i * 11 + sway, -10, 2, 6, 0xfff6d0);
    }
}

/// A crate of bottles, each with something bright in it.
pub(super) fn bottles(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.3);
    let full = !g.flags[QUAY_LIT];
    for i in 0..3 {
        let x = 2 + i * 10;
        let blink = (t / 20 + i + tx * 3 + ty) % 5 != 0;
        c.rounded(x, -4, 9, 18, 3, INK);
        c.fine(x + 3, -10, 3, 7, INK);
        c.rounded(x + 1, -3, 7, 16, 2, if full && blink { 0xffe08a } else { 0x6a88a0 });
        if full && blink {
            c.fine(x + 3, 0, 3, 8, 0xffffff);
        }
        c.fine(x + 3, -11, 3, 3, 0xb07a4a);
    }
    c.fine(-1, 10, 34, 20, INK);
    c.fine(1, 12, 30, 16, 0xa07048);
    c.fine(1, 17, 30, 2, 0x6d4633);
    c.fine(1, 23, 30, 2, 0x6d4633);
    c.fine(1, 12, 30, 2, 0xd0a070);
}

/// The great lens in its brass frame.
pub(super) fn lens(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    let lit = g.flags[QUAY_LIT];
    c.ellipse(8, 14, 20, 5, INK, 0.35);
    c.fine(-14, 18, 60, 12, INK);
    c.fine(-12, 20, 56, 8, 0x8a6438);
    c.fine(-12, 20, 56, 2, 0xe0b060);
    c.ellipse(8, -6, 18, 20, INK, 1.0);
    c.ellipse(8, -6, 17, 19, 0xc89a48, 1.0);
    c.ellipse(8, -6, 15, 17, if lit { 0xffe8a0 } else { 0x5f86a8 }, 1.0);
    for ring in 0..4 {
        let bright = lit && (t / 8 + ring) % 4 == 0;
        let colour = match (lit, bright) {
            (true, true) => 0xffffff,
            (true, false) => 0xffd878,
            _ => 0x86b0cc,
        };
        c.ellipse(8, -6, 13 - ring * 3, 15 - ring * 4, INK, 0.25);
        c.ellipse(8, -6, 12 - ring * 3, 14 - ring * 4, colour, 0.55);
    }
    c.ellipse(8, -5, if lit { 5 } else { 2 }, if lit { 6 } else { 3 }, 0xfffbe0, 1.0);
}
