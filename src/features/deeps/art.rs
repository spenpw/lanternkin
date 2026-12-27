//! What the bottom of the sea looks like: blue water over everything, bubbles, light from above, and the diving bell.
use super::*;
use crate::engine::gfx::*;
use crate::world::tiles::{hash, T};

const WATER: Rgb = 0x1f6fa8;
const BUBBLE: Rgb = 0xc8f0ff;

/// Dark patches on the water above, and the light that falls through them down here.
pub(super) fn floor(g: &Game, c: &mut Canvas, t: i32) {
    if g.map == SOUND {
        for (x, y) in "OU".chars().filter_map(|mark| g.this_map().find(mark)) {
            let swell = t / 40 % 2;
            let (x, y) = (x * T + 8, y * T + 8);
            c.ellipse(x, y, 17 + swell, 11, 0x1c3f78, 0.45);
            c.ellipse(x, y, 13, 8 + swell, 0x142c5c, 0.6);
            c.ellipse(x, y, 7, 4, 0x0e1f48, 0.7);
            if t / 24 % 3 == 0 {
                c.ellipse(x + 2, y + 1, 2, 1, 0xffe08a, 0.5);
            }
        }
    }
}

/// Over everyone, once they are drawn.
pub(super) fn water(g: &Game, c: &mut Canvas, t: i32) {
    if !under(g.map) {
        return;
    }
    let (left, top) = (-c.org.0 / RES, -c.org.1 / RES);
    c.fade(WATER, 0.27);
    // Ways up: the rope, and the daylight round it.
    for (x, y) in ['1', '2'].iter().filter_map(|mark| g.this_map().find(*mark)).filter(|_| g.map == LAMPROAD) {
        let (x, y) = (x * T + 8, y * T + 10);
        for (wide, strength) in [(15, 0.16), (10, 0.18), (5, 0.2)] {
            c.ellipse(x, y, wide, wide / 2, 0xe8fbff, strength);
            for up in 0..14 {
                c.ellipse(x, y - 6 - up * 8, wide - up / 3, 6, 0xe8fbff, strength * 0.35);
            }
        }
        for up in 0..60 {
            let sway = ((up * 2 + t / 3) as f32 * 0.06).sin() * 2.0;
            c.fine(x * RES + sway as i32, (y - up * 2) * RES, 2, 4, if up % 3 == 0 { 0x8a6a40 } else { 0xd0a868 });
        }
    }
    // Loose bubbles on their way up, wherever the player looks.
    for i in 0..14 {
        let luck = hash(i, 77) as i32 & 0xffff;
        let rise = (t * (1 + luck % 2) / 2 + luck) % (H + 20);
        let sway = ((t + luck) as f32 * 0.05).sin() * 3.0;
        bubble(c, left + luck % W + sway as i32, top + H + 8 - rise, 1 + luck / 7 % 2);
    }
    // The bell over the player's head, and what they breathe out.
    let (x, y) = g.lantern_at();
    let y = y - 5;
    c.ellipse(x, y, 11, 11, 0xd8f6ff, 0.22);
    ring(c, x * RES, y * RES, 22);
    c.fine(x * RES - 13, y * RES - 13, 4, 6, 0xffffff);
    c.fine(x * RES - 9, y * RES - 17, 4, 4, 0xffffff);
    for (i, w) in [(0, 20), (1, 16)] {
        c.fine(x * RES - w / 2, (y + 10) * RES + i * 3, w, 3, [0xd8a050, 0x9a6a38][i as usize]);
    }
    for i in 0..3 {
        let up = (t + i * 23) % 69;
        bubble(c, x + 6 + (up / 9 + i) % 3, y - 8 - up / 2, 1 + (i + 1) % 2);
    }
}

fn ring(c: &mut Canvas, x: i32, y: i32, reach: i32) {
    for turn in 0..140 {
        let angle = turn as f32 * std::f32::consts::TAU / 140.0;
        let at = (x + (angle.cos() * reach as f32) as i32, y + (angle.sin() * reach as f32) as i32);
        c.fine(at.0, at.1, 2, 2, if angle.sin() < 0.3 { 0xe8fbff } else { 0x8ac0d8 });
    }
}

fn bubble(c: &mut Canvas, x: i32, y: i32, size: i32) {
    let (x, y, wide) = (x * RES, y * RES, size * 2 + 2);
    c.fine(x + 1, y, wide - 2, wide, BUBBLE);
    c.fine(x, y + 1, wide, wide - 2, BUBBLE);
    c.fine(x + 1, y + 1, 1, 1, 0xffffff);
}

/// Bright even while the road is dark.
pub(super) fn lamps(g: &Game, c: &mut Canvas, t: i32) {
    if !under(g.map) {
        return;
    }
    for lamp in 0..N_LAMPS {
        let mark = (b'A' + lamp as u8) as char;
        if let Some((x, y)) = g.this_map().find(mark).filter(|_| g.flags[LAMP_LIT + lamp]) {
            let breath = 30 + ((t as f32 * 0.04 + lamp as f32).sin() * 2.0) as i32;
            c.glow(x * T + 8, y * T - 4, breath * 2, 0xffe08a, 0.5);
        }
    }
}

pub(super) fn lamp(g: &Game, c: &mut Canvas, at: (i32, i32), _: i32) {
    let on = lamp_at(g.map, at.0, at.1).is_some_and(|lamp| g.flags[LAMP_LIT + lamp]);
    c.blit(&g.props.lamp[on as usize], -6, -13, false);
    if !on {
        // Weed has grown up it.
        for (x, y, tall) in [(5, 12, 9), (9, 13, 6), (7, 2, 5)] {
            for i in 0..tall {
                c.rect(x + (i / 2 % 2), y - i, 2, 1, if i % 3 == 0 { 0x6aa868 } else { 0x3f7a58 });
            }
        }
    }
}

/// A crack in the sea floor with bubbles streaming out of it.
pub(super) fn spring(_: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    c.ellipse(8, 11, 7, 3, 0x1a2c48, 0.8);
    c.ellipse(8, 11, 4, 2, 0x9fe4ff, 0.7);
    for i in 0..7 {
        let up = (t + i * 11 + tx * 7 + ty * 3) % 66;
        bubble(c, 4 + (i * 5 + up / 8) % 9, 10 - up / 3, 1 + i % 3);
    }
}

pub(super) fn kettle(_: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 13, 7, 2, INK, 0.25);
    c.rounded(6, 9, 19, 17, 6, INK);
    c.rounded(8, 11, 15, 13, 5, 0xc87a40);
    c.fine(10, 13, 4, 6, 0xf0b070);
    c.fine(9, 21, 13, 2, 0x8f4f2c);
    c.fine(23, 13, 6, 3, INK);
    c.fine(23, 14, 5, 2, 0xc87a40);
    c.fine(12, 6, 7, 3, INK);
    c.fine(14, 4, 3, 3, 0x8f4f2c);
    if t / 20 % 5 == 0 {
        c.fine(12, 12, 2, 2, 0xffffff);
    }
}

/// How much air is left, in bubbles.
pub(super) fn air(g: &Game, c: &mut Canvas) {
    if !under(g.map) {
        return;
    }
    let full = (g.deeps.air + 4) / 5;
    c.panel(6, H - 24, 10 * 9 + 12, 18);
    for i in 0..BREATH / 5 {
        let (x, y) = ((13 + i * 9) * RES, (H - 18) * RES);
        let low = full <= 3 && (g.ticks / 12).is_multiple_of(2);
        let colour = if i >= full {
            0x3a3a5c
        } else if low {
            0xff9a7a
        } else {
            0x9fe4ff
        };
        c.rounded(x, y, 12, 12, 5, colour);
        if i < full {
            c.fine(x + 3, y + 3, 3, 3, 0xffffff);
        }
    }
}
