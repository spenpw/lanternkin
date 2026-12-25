//! The end of the first story.

use crate::data::look;
use crate::engine::gfx::{mix, Canvas, INK, PH, PW};
use crate::game::fights::DAWN;
use crate::game::Game;
use crate::kin;

/// Frames.
pub(super) const LENGTH: i32 = 1900;

const WORDS: [&str; 15] = [
    "The Hush lifted from Tarnholm.",
    "",
    "Lamps were lit in every window,",
    "and nobody asked who would tend",
    "the Tallow Light.",
    "",
    "There was already someone up there.",
    "",
    "",
    "LANTERNKIN",
    "",
    "Thank you for playing.",
    "",
    "The island is yours to wander.",
    "There are still kin to befriend.",
];

impl Game {
    pub(super) fn draw_ending(&mut self, t: i32) {
        draw_dawn(&mut self.canvas, (t as f32 / 560.0).min(1.0), t);
        // A hill, and those who stand on it: the stag, the player and their lead kin.
        let c = &mut self.canvas;
        c.ellipse(150, 246, 192, 36, 0x35704e, 1.0);
        c.ellipse(150, 247, 190, 34, 0x4f9460, 1.0);
        c.ellipse(216, 216, 9, 2, INK, 0.3);
        c.blit(&kin::art::sprite(DAWN as usize, 24), 204, 194, true);
        let hero = self.person(look::HERO);
        let c = &mut self.canvas;
        c.ellipse(157, 216, 6, 2, INK, 0.3);
        c.blit(&self.people[hero].1[0][0], 145, 193, false);
        if let Some(lead) = self.party.first() {
            c.ellipse(132, 217, 8, 2, INK, 0.3);
            c.blit(&kin::art::sprite(lead.kind as usize, 24), 120, 196, false);
        }
        for (i, line) in WORDS.iter().enumerate() {
            let y = 250 - t / 5 + i as i32 * 17;
            if (-10..158).contains(&y) {
                c.text_flat(160, y, line, 0x3a2450);
            }
        }
    }
}

/// The sun comes up out of the sea. `day` goes from 0 to 1.
fn draw_dawn(c: &mut Canvas, day: f32, t: i32) {
    for y in 0..PH {
        let down = (y / 8 * 8) as f32 / 340.0;
        c.fine(0, y, PW, 1, mix(mix(0x1a1440, 0x7fc4ea, day), mix(0x5a3a78, 0xffe0a0, day), down.min(1.0)));
    }
    let sun = 190 - (day * 80.0) as i32;
    for r in [60, 44, 30] {
        c.ellipse(160, sun, r, r, 0xfff0b0, 0.25);
    }
    c.ellipse(160, sun, 22, 22, 0xfff8d8, 1.0);
    for y in 340..PH {
        let depth = (y - 340) as f32 / 140.0;
        c.fine(0, y, PW, 1, mix(mix(0x3a6aa5, 0x7ac0e4, day), mix(0x244578, 0x4a98cc, day), depth));
        if (y - 340) % 9 == 3 {
            for i in 0..12 {
                let w = 8 + (depth * 22.0) as i32;
                c.fine((i * 71 + y * 13 + t / 3) % (PW + 40) - 40, y, w, 2, mix(0xfff0c0, 0x7ac0e4, 0.35));
            }
        }
    }
}
