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
            Mode::Title(cursor) => {
                self.draw_title(cursor);
                self.mode = Mode::Title(cursor);
            }
            Mode::Ending(frame) => {
                self.draw_ending(frame);
                self.mode = Mode::Ending(frame);
            }
            Mode::Show(show, frame) => {
                (show.draw)(self, frame);
                self.mode = Mode::Show(show, frame);
            }
            Mode::Play(play) => {
                let hero = self.person(look::HERO);
                play.draw(&mut self.canvas, &self.village, &self.people[hero].1[2][0], t);
                self.mode = Mode::Play(play);
            }
            Mode::Wood(inside) => {
                let hero = self.person(look::HERO);
                candlewood::art::draw(&mut self.canvas, &inside, &self.wood, &self.people[hero].1, t);
                self.mode = Mode::Wood(inside);
            }
            Mode::Battle(arena) => {
                arena.draw(&mut self.canvas, &self.bag, t);
                self.mode = Mode::Battle(arena);
            }
            Mode::World => {
                self.draw_world();
                self.draw_menus();
                self.draw_dialog();
            }
        }
        if let Some((frame, _)) = self.fade {
            self.canvas.fade(0x120d24, 1.0 - (frame - 16).abs() as f32 / 16.0);
        }
    }

    /// Hands the screen to something that also wants to read the game.
    pub(crate) fn lend(&mut self, f: impl FnOnce(&Game, &mut Canvas)) {
        let blank = Canvas { px: vec![], org: (0, 0) };
        let mut canvas = std::mem::replace(&mut self.canvas, blank);
        f(self, &mut canvas);
        self.canvas = canvas;
    }

    /// The standing figure of someone, ready to blit at a tile's (-4, -9): front, back and side by three steps.
    pub fn figure(&mut self, look: Look) -> [[Sprite; 3]; 3] {
        let i = self.person(look);
        self.people[i].1.clone()
    }

    /// Draw this one afresh the next time they are seen.
    pub(crate) fn forget_person(&mut self, look: Look) {
        self.people.retain(|person| person.0 != look);
    }

    /// The row of `people` with this look in it, drawn now if it wasn't yet.
    pub(crate) fn person(&mut self, look: Look) -> usize {
        if let Some(i) = self.people.iter().position(|person| person.0 == look) {
            return i;
        }
        let figure = if look == look::HERO {
            tiles::hero(self.wardrobe.outfit())
        } else {
            tiles::person(look)
        };
        self.people.push((look, figure));
        self.people.len() - 1
    }
}
