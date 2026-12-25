//! The end of the first story.

use crate::data::look;
use crate::engine::gfx::{mix, INK, PH, PW};
use crate::game::Game;
use crate::kin;

/// Frames.
pub(super) const LENGTH: i32 = 1900;

impl Game {
    pub(super) fn draw_ending(&mut self, t: i32) {
        let c = &mut self.canvas;
        let d = (t as f32 / 560.0).min(1.0);
        for y in 0..PH {
            let k = (y / 8 * 8) as f32 / 340.0;
            c.fine(0, y, PW, 1, mix(mix(0x1a1440, 0x7fc4ea, d), mix(0x5a3a78, 0xffe0a0, d), k.min(1.0)));
        }
        let sy = 190 - (d * 80.0) as i32;
        for r in [60, 44, 30] {
            c.ellipse(160, sy, r, r, 0xfff0b0, 0.25);
        }
        c.ellipse(160, sy, 22, 22, 0xfff8d8, 1.0);
        for y in 340..PH {
            let depth = (y - 340) as f32 / 140.0;
            c.fine(0, y, PW, 1, mix(mix(0x3a6aa5, 0x7ac0e4, d), mix(0x244578, 0x4a98cc, d), depth));
            if (y - 340) % 9 == 3 {
                for i in 0..12 {
                    let w = 8 + (depth * 22.0) as i32;
                    c.fine((i * 71 + y * 13 + t / 3) % (PW + 40) - 40, y, w, 2, mix(0xfff0c0, 0x7ac0e4, 0.35));
                }
            }
        }
        c.ellipse(150, 246, 192, 36, 0x35704e, 1.0);
        c.ellipse(150, 247, 190, 34, 0x4f9460, 1.0);
        c.ellipse(216, 216, 9, 2, INK, 0.3);
        c.blit(&kin::art::sprite(25, 24), 204, 194, true);
        let i = self.person(look::HERO);
        let h = self.people[i].1[0][0].clone();
        self.canvas.ellipse(157, 216, 6, 2, INK, 0.3);
        self.canvas.blit(&h, 145, 193, false);
        if let Some(l) = self.party.first() {
            self.canvas.ellipse(132, 217, 8, 2, INK, 0.3);
            self.canvas.blit(&kin::art::sprite(l.kind as usize, 24), 120, 196, false);
        }
        let lines = [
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
        for (i, l) in lines.iter().enumerate() {
            let y = 250 - t / 5 + i as i32 * 17;
            if (-10..158).contains(&y) {
                self.canvas.text_flat(160, y, l, 0x3a2450);
            }
        }
    }
}
