//! What the Warming House looks like from the inside: guests by the fire, eggs, and the moment one opens.
use super::{egg, SEATS};
use crate::data::{Ty, SPECIES};
use crate::engine::gfx::*;
use crate::game::Game;
use crate::kin;
use crate::menus::{blank, icon, window};
use crate::story::Show;

/// Rows of the list that fit on the screen.
const ROWS: usize = 6;

pub(super) fn draw_guest(c: &mut Canvas, kind: usize, gild: bool, turned: bool, t: i32) {
    let breath = (t / 40 + turned as i32) % 2;
    c.ellipse(8, 13, 8, 3, INK, 0.28);
    c.blit(&kin::art::finish(kind, 28, gild), -6, -12 - breath, turned);
}

/// An egg on a cushion between the two of them.
pub(super) fn draw_basket(c: &mut Canvas, t: i32) {
    c.ellipse(16, 13, 11, 4, INK, 1.0);
    c.ellipse(16, 13, 10, 3, 0x6f8fd0, 1.0);
    c.ellipse(16, 12, 7, 2, 0x9fb8e8, 1.0);
    draw_egg(c, (16, 5), 5, AMBER, 0.0, t);
}

/// An egg this wide, with spots of a colour. The more it has grown, the more it shines.
fn draw_egg(c: &mut Canvas, (x, y): (i32, i32), r: i32, spots: Rgb, grown: f32, t: i32) {
    let tall = r * 5 / 4;
    let pulse = (t as f32 * 0.06).sin() * 0.5 + 0.5;
    for ring in 1..=3 {
        c.ellipse(x, y, r + ring * r / 3, tall + ring * r / 3, 0xffd070, 0.08 + 0.08 * grown + 0.05 * pulse);
    }
    c.ellipse(x, y, r + 1, tall + 1, INK, 1.0);
    c.ellipse(x, y, r, tall, 0xf0cf98, 1.0);
    c.ellipse(x - r / 8, y - r / 8, r * 7 / 8, tall * 7 / 8, 0xfff0c8, 1.0);
    for (dx, dy, size) in [(-4, -3, 3), (4, -6, 2), (3, 3, 3), (-3, 6, 2), (6, 0, 1)] {
        c.ellipse(x + dx * r / 9, y + dy * r / 9, size * r / 12, size * r / 12, spots, 0.75);
    }
    c.ellipse(x, y + r / 5, r * 3 / 5, tall * 3 / 5, 0xffa030, 0.12 + 0.3 * grown * pulse);
    c.ellipse(x - r / 3, y - tall / 2, r / 6, r / 5, 0xffffff, 0.8);
}

fn colour(ty: Ty) -> Rgb {
    mix(ty.color(), 0xc07850, 0.2)
}

pub(super) fn draw_page(g: &Game, c: &mut Canvas, t: i32) {
    let Some(egg) = &g.nursery.egg else { return };
    let grown = egg.grown();
    let rock = if grown > 0.85 { ((t as f32 * 0.4).sin() * 3.0) as i32 } else { 0 };
    c.ellipse(160, 164, 46, 7, INK, 0.3);
    draw_egg(c, (160 + rock, 112), 38, colour(SPECIES[egg.kind as usize].ty), grown, t);
    c.text_center(160, 184, egg.feels(), CREAM);
    c.text_center(160, 200, "It grows as you walk, and in battles too.", DIM);
}

/// Everybody, with those by the fire marked. The kin are told apart by their place: the party first, then the lodge.
pub(crate) fn draw_list(g: &Game, c: &mut Canvas, cursor: usize) {
    blank(c, "Who sits by the fire?");
    let all: Vec<_> = g.everyone().collect();
    let first = window(cursor, all.len(), ROWS);
    c.panel(8, 24, 304, 166);
    for (row, (place, kin)) in all.iter().enumerate().skip(first).take(ROWS).enumerate() {
        let y = 28 + row as i32 * 26;
        if place == cursor {
            c.select(12, y, 296, 26);
        }
        c.blit(&icon(kin), 18, y, false);
        c.text(50, y + 7, kin.name(), CREAM);
        c.text(136, y + 7, &format!("Lv{}", kin.level), DIM);
        c.text(172, y + 7, kin.species().ty.name(), kin.species().ty.color());
        let (about, shade) = match (kin.by_fire, place < g.party.len()) {
            (true, _) => ("By the fire", AMBER),
            (_, true) => ("Travelling", DIM),
            _ => ("Resting", DIM),
        };
        c.text(232, y + 7, about, shade);
    }
    let words = match g.couple() {
        Some((a, b)) if egg::get_on(a, b) => "These two get on beautifully.".into(),
        Some(_) => "These two have no type in common. No egg will come of it.".into(),
        None => format!("Seats taken: {} of {SEATS}", g.fireside().count()),
    };
    c.text_center(160, 200, &words, CREAM);
    c.text(12, 222, "A: sit down or get up   B: done", DIM);
}

/// The frame on which the egg opens.
const OPENS: i32 = 130;

pub(crate) static HATCHING: Show = Show { draw: draw_hatching, len: 230, tune: None };

fn draw_hatching(g: &mut Game, frame: i32) {
    let Some(kin) = g.hatchling() else { return };
    let (kind, gild, spots) = (kin.kind as usize, kin.gild, colour(kin.species().ty));
    let c = &mut g.canvas;
    c.clear(0x1f1a3a);
    for ring in (0..5).rev() {
        c.ellipse(
            160,
            110,
            30 + ring * 22,
            30 + ring * 18,
            0xffc14d,
            0.04 + 0.08 * (frame.min(OPENS) as f32 / OPENS as f32),
        );
    }
    c.ellipse(160, 172, 46, 7, INK, 0.4);
    if frame < OPENS {
        // It rocks in three bursts, each harder than the last.
        let burst = frame / 40 + 1;
        let rock = if frame % 40 > 18 {
            ((frame as f32 * 0.9).sin() * burst as f32 * 1.5) as i32
        } else {
            0
        };
        draw_egg(c, (160 + rock, 120), 38, spots, frame as f32 / OPENS as f32, frame);
        draw_cracks(c, 160 + rock, 104, burst - 1);
    } else {
        let since = frame - OPENS;
        let hop = (8 - (since - 40).abs()).max(0);
        c.blit(&kin::art::finish(kind, 96, gild), 112, 74 - hop, false);
        for i in 0..12 {
            let angle = i as f32 * 0.52;
            let (x, y) =
                (angle.cos() * since as f32 * 2.4, angle.sin() * since as f32 * 1.6 + (since * since) as f32 / 60.0);
            c.ellipse(160 + x as i32, 118 + y as i32, 4, 3, INK, 1.0);
            c.ellipse(160 + x as i32, 118 + y as i32, 3, 2, 0xfff0c8, 1.0);
        }
        c.fade(0xfff6d8, 1.0 - since as f32 / 30.0);
    }
}

fn draw_cracks(c: &mut Canvas, x: i32, y: i32, cracks: i32) {
    for (i, points) in [
        [(-2, -14), (4, -6), (-3, 0), (3, 8)],
        [(3, 8), (12, 4), (16, 12), (24, 8)],
        [(-3, 0), (-12, 5), (-16, -1), (-25, 4)],
    ]
    .iter()
    .enumerate()
    .take(cracks as usize)
    {
        for pair in points.windows(2) {
            let ((ax, ay), (bx, by)): ((i32, i32), (i32, i32)) = (pair[0], pair[1]);
            let steps = (bx - ax).abs().max((by - ay).abs());
            for s in 0..=steps {
                let (px, py) = (x + ax + (bx - ax) * s / steps, y + ay + (by - ay) * s / steps);
                c.rect(px, py, 2, 2, if i % 2 == 0 { 0x7a4a30 } else { 0x8a5a38 });
            }
        }
    }
}
