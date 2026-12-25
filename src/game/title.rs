//! The title screen.

use crate::engine::audio::Sfx;
use crate::engine::gfx::{mix, AMBER, CREAM, DIM, INK, PH, PW, RES};
use crate::engine::pad::Pad;
use crate::game::{Game, Go, Mode};
use crate::kin;

impl Game {
    pub(super) fn title(&mut self, p: &Pad) {
        if self.host.open {
            if p.hit(!0) {
                self.host.open = false;
                self.synth.sfx(Sfx::Ok);
            }
            return;
        }
        let Mode::Title(cur) = &mut self.mode else { return };
        let n = if self.saved.is_some() { 2 } else { 1 };
        if n == 2 && (p.hit(Pad::UP) || p.hit(Pad::DOWN)) {
            *cur = 1 - *cur;
            self.synth.sfx(Sfx::Blip);
        }
        if p.hit(Pad::A) || p.hit(Pad::START) {
            let cont = n == 2 && *cur == 0;
            self.synth.sfx(Sfx::Ok);
            self.host.notice.clear();
            if !cont {
                let (m, s, f) = (self.synth.music_vol, self.synth.sfx_vol, self.fast_text);
                let mut g = Game::new(self.rng.0 ^ self.ticks, None);
                (g.synth.music_vol, g.synth.sfx_vol, g.fast_text) = (m, s, f);
                g.difficulty = self.difficulty;
                g.wheels.always = self.wheels.always;
                g.drawing = self.drawing;
                g.pad = p.clone();
                g.host = std::mem::take(&mut self.host);
                *self = g;
                self.say(
                    "Long ago, the island of Tarnholm kept three beacons, and the kin of light came gladly to its \
                    shores.\n\
                    Then the Hush rolled in from the sea. One by one, the beacons went dark.\n\
                    This morning, Nana Tallow has asked for you.",
                );
            }
            let (m, x, y, d) = (self.map, self.x, self.y, self.dir);
            self.fade_to(Go::Warp(m, x, y, d));
        }
    }

    pub(super) fn draw_title(&mut self, cur: usize) {
        let t = self.ticks as f32;
        let c = &mut self.canvas;
        if self.host.open {
            return self.host.draw_controls(c);
        }
        for y in 0..PH {
            c.fine(0, y, PW, 1, mix(0x1a1440, 0xe07a5a, ((y / 8 * 8) as f32 / 400.0).powf(1.6).min(1.0)));
        }
        for i in 0..70i32 {
            let (x, y) = ((i * 147 + 23) % PW, (i * 83 + 11) % 230);
            if (self.ticks as i32 / 20 + i) % 9 == 0 {
                continue;
            }
            c.dot(x, y, 0xfff2d0);
            if i % 5 == 0 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.dot(x + dx, y + dy, 0xc9b0c8);
                }
            }
        }
        let hill = |x: i32, k: i32| {
            let f = x as f32 / RES as f32;
            RES as f32
                * if k == 0 {
                    168.0 + (f * 0.02).sin() * 12.0 + (f * 0.05).sin() * 5.0
                } else {
                    194.0 + (f * 0.016 + 2.0).sin() * 9.0
                }
        };
        for x in 0..PW {
            let h = hill(x, 0) as i32;
            c.fine(x, h, 1, PH, 0x4a3468);
            c.fine(x, h, 1, 3, 0x6a4a80);
        }
        // The beam: a soft wedge swinging around the lamp.
        let (lx, ly) = (524.0, 236.0);
        let lean = (t * 0.012).sin() * 0.24;
        for y in 40..PH {
            for x in 0..505 {
                let (dx, dy) = (lx - x as f32, y as f32 - ly);
                let off = (dy / dx - lean).abs();
                if off < 0.13 {
                    let k = (1.0 - off / 0.13).min(0.55) * (1.0 - dx / 560.0);
                    if k > 0.0 {
                        c.blend_dot(x, y, 0xffe9a0, (k * 250.0) as u32);
                    }
                }
            }
        }
        for x in 0..PW {
            let h = hill(x, 1) as i32;
            c.fine(x, h, 1, PH, 0x2a2048);
            c.fine(x, h, 1, 3, 0x43336a);
        }
        for y in 248..376 {
            let w = 14 + (y - 248) / 9;
            let red = ((y - 248) / 26) % 2 == 1;
            let (a, b, d) = if red {
                (0xb85a5a, 0x7f3f55, 0xd8807a)
            } else {
                (0xe8dcd0, 0xb0a0b0, 0xfff8ec)
            };
            c.fine(524 - w - 2, y, w * 2 + 4, 1, INK);
            c.fine(524 - w, y, w * 2, 1, a);
            c.fine(524 - w, y, w / 3, 1, d);
            c.fine(524 + w / 3, y, w * 2 / 3, 1, b);
        }
        c.rounded(515, 340, 18, 36, 8, INK);
        c.rounded(518, 344, 12, 32, 6, 0x5a3a48);
        c.fine(500, 246, 48, 6, INK);
        c.fine(502, 246, 44, 3, 0xd8807a);
        c.fine(506, 220, 36, 26, INK);
        c.fine(509, 223, 30, 22, 0xffe27a);
        c.fine(514, 226, 20, 16, 0xfffbe0);
        for x in [514, 524, 533] {
            c.fine(x, 221, 1, 25, 0x7a5a40);
        }
        for y in 0..14 {
            let w = 4 + y * 3 / 2;
            c.fine(524 - w - 1, 207 + y, w * 2 + 2, 1, INK);
            if y > 1 {
                c.fine(524 - w + 1, 207 + y, w * 2 - 2, 1, if y < 5 { 0xd8807a } else { 0xb85a5a });
            }
        }
        for r in [28, 19, 11] {
            c.ellipse(262, 117, r, r, 0xffe9a0, 0.15);
        }
        for (i, kind) in [0usize, 2, 4].iter().enumerate() {
            let hop = ((t * 0.05 + i as f32 * 2.1).sin().max(0.0) * 5.0) as i32;
            c.ellipse(46 + i as i32 * 32, 195 + (i as i32 % 2) * 4, 9, 2, INK, 0.35);
            c.blit(&kin::art::sprite(*kind, 24), 34 + i as i32 * 32, 172 + (i as i32 % 2) * 4 - hop, false);
        }
        c.text_big(160, 34, "Lanternkin", 4, AMBER);
        c.text_center(160, 82, "A small light goes a long way", CREAM);
        self.host.draw_notice(c);
        let opts: &[&str] = if self.saved.is_some() { &["Continue", "New game"] } else { &["Begin"] };
        for (i, s) in opts.iter().enumerate() {
            let y = 206 + i as i32 * 15;
            c.text_center(
                160,
                y,
                &if i == cur { format!("> {s} <") } else { s.to_string() },
                if i == cur { AMBER } else { DIM },
            );
        }
    }
}
