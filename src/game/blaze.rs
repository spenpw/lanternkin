//! A kin blazes up into its next form.

use crate::engine::gfx::{CREAM, DIM, W};
use crate::game::Game;
use crate::kin;

impl Game {
    pub(super) fn draw_evolve(&mut self, i: usize, t: i32, to: u16, stone: bool) {
        let Some(k) = self.party.get(i) else { return };
        let (sp, name, gild) = (k.sp, k.name(), k.gild);
        self.cv.clear(0x1f1a3a);
        let pulse = (t as f32 * 0.12).sin();
        for r in (0..5).rev() {
            self.cv.ellipse(
                160,
                104,
                30 + r * 22 + (pulse * 6.0) as i32,
                30 + r * 18 + (pulse * 6.0) as i32,
                0xffc14d,
                0.10,
            );
        }
        let show = if t < 150 && t > 60 && (t / (14 - t / 14).max(2)) % 2 == 0 { to } else { sp };
        let white = if t < 150 {
            (t as f32 / 60.0).min(1.0)
        } else {
            1.0 - ((t - 150) as f32 / 30.0).min(1.0)
        };
        self.cv.blit_fx(&kin::art::finish(show as usize, 112, gild), 104, 48, false, 0xfff6d8, white, 112);
        self.cv.panel(0, 186, W, 54);
        let s = if t < 150 { format!("{name} is blazing up!") } else { self.toast.1.clone() };
        self.cv.text_center(160, 200, &s, CREAM);
        if t < 150 && !stone {
            self.cv.text_center(160, 218, "B: not yet", DIM);
        }
    }
}
