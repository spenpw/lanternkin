//! Puts a frame together: whichever mode the game is in, then menus, words and the fade over it.

use crate::data::look;
use crate::data::Look;
use crate::engine::gfx::{Canvas, Sprite};
use crate::features::candlewood;
use crate::game::{Game, Mode};
use crate::world::tiles;

impl Game {
    pub(super) fn draw(&mut self) {
        if !self.drawing {
            return;
        }
        let t = self.ticks;
        match std::mem::replace(&mut self.mode, Mode::World) {
            Mode::Title(c) => {
                self.draw_title(c);
                self.mode = Mode::Title(c);
            }
            Mode::Ending(e) => {
                self.draw_ending(e);
                self.mode = Mode::Ending(e);
            }
            Mode::Show(s, e) => {
                (s.draw)(self, e);
                self.mode = Mode::Show(s, e);
            }
            Mode::Play(a) => {
                let i = self.person(look::HERO);
                a.draw(&mut self.canvas, &self.village, &self.people[i].1[2][0], t);
                self.mode = Mode::Play(a);
            }
            Mode::Wood(a) => {
                let i = self.person(look::HERO);
                candlewood::art::draw(&mut self.canvas, &a, &self.wood, &self.people[i].1, t);
                self.mode = Mode::Wood(a);
            }
            Mode::Battle(a) => {
                a.draw(&mut self.canvas, &self.bag, t);
                self.mode = Mode::Battle(a);
            }
            Mode::World => {
                self.draw_world();
                self.draw_menus();
                self.draw_dialog();
            }
        }
        if let Some((f, _)) = self.fade {
            self.canvas.fade(0x120d24, 1.0 - (f - 16).abs() as f32 / 16.0);
        }
    }

    /// Hands the screen to something that also wants to read the game.
    pub(crate) fn lend(&mut self, f: impl FnOnce(&Game, &mut Canvas)) {
        let blank = Canvas { px: vec![], org: (0, 0) };
        let mut cv = std::mem::replace(&mut self.canvas, blank);
        f(self, &mut cv);
        self.canvas = cv;
    }

    /// The standing figure of someone, ready to blit at a tile's (-4, -9): front, back and side by three steps.
    pub fn figure(&mut self, l: Look) -> [[Sprite; 3]; 3] {
        let i = self.person(l);
        self.people[i].1.clone()
    }

    pub(crate) fn person(&mut self, l: Look) -> usize {
        if let Some(i) = self.people.iter().position(|p| p.0 == l) {
            return i;
        }
        self.people.push((l, tiles::person(l, l == look::HERO)));
        self.people.len() - 1
    }
}
