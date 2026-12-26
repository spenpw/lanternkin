//! The page where the hero tries things on. Nothing is theirs until it is paid for, and whatever isn't goes back on the
//! peg when they leave.
use super::art;
use super::pieces::{Outfit, Source, N_SLOTS, SLOTS};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::game::Game;
use crate::menus::choose;
use crate::world::maps::{F_START, LEFT};
use crate::world::tiles;

/// The last row, which is where the cursor starts.
const DONE: usize = N_SLOTS;

pub(crate) struct Page {
    title: &'static str,
    cursor: usize,
    /// What they had on when they came.
    before: Outfit,
    /// What they are trying on, and how that looks.
    trying: Outfit,
    figure: [[Sprite; 3]; 3],
}

impl Page {
    pub fn new(g: &Game, title: &'static str) -> Self {
        let outfit = *g.wardrobe.outfit();
        Page {
            title,
            cursor: DONE,
            before: outfit,
            trying: outfit,
            figure: tiles::hero(&outfit),
        }
    }

    pub fn trying(&self) -> Outfit {
        self.trying
    }

    /// Whether this piece can be tried on here: it is the player's own, or for sale.
    fn offered(g: &Game, slot: usize, piece: usize) -> bool {
        g.owns(slot, piece) || matches!(SLOTS[slot].1[piece].source, Source::Sold(map, _) if map == g.map)
    }

    /// The price of what is being tried on in this slot, if it is still to be paid.
    fn owed(&self, g: &Game, slot: usize) -> Option<i32> {
        let piece = self.trying.0[slot] as usize;
        match SLOTS[slot].1[piece].source {
            Source::Sold(_, price) if !g.owns(slot, piece) => Some(price),
            _ => None,
        }
    }

    fn bill(&self, g: &Game) -> i32 {
        (0..N_SLOTS).filter_map(|slot| self.owed(g, slot)).sum()
    }

    fn turn(&mut self, g: &Game, by: i32) {
        let slot = self.cursor;
        let pieces = SLOTS[slot].1.len() as i32;
        let mut piece = self.trying.0[slot] as i32;
        loop {
            piece = (piece + by).rem_euclid(pieces);
            if Self::offered(g, slot, piece as usize) {
                break;
            }
        }
        self.trying.0[slot] = piece as u8;
        self.figure = tiles::hero(&self.trying);
    }

    /// One frame of buttons. True once the page closes.
    pub fn keys(&mut self, g: &mut Game, pad: &Pad) -> bool {
        if choose(&mut self.cursor, N_SLOTS + 1, pad) {
            g.synth.sfx(Sfx::Blip);
        }
        let by = pad.hit(Pad::RIGHT) as i32 - pad.hit(Pad::LEFT) as i32;
        if by != 0 && self.cursor < DONE {
            self.turn(g, by);
            g.synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::A) {
            if self.cursor == DONE {
                if self.bill(g) > g.coins {
                    g.synth.sfx(Sfx::Bump);
                } else {
                    (0..N_SLOTS).for_each(|slot| self.pay(g, slot));
                    self.leave(g);
                    return true;
                }
            } else if self.owed(g, self.cursor).is_some_and(|price| price > g.coins) {
                g.synth.sfx(Sfx::Bump);
            } else if self.owed(g, self.cursor).is_some() {
                self.pay(g, self.cursor);
            } else {
                self.turn(g, 1);
                g.synth.sfx(Sfx::Blip);
            }
        }
        if pad.hit(Pad::B) {
            self.leave(g);
            return true;
        }
        false
    }

    fn pay(&self, g: &mut Game, slot: usize) {
        if self.owed(g, slot).is_some() && g.buy_piece(slot, self.trying.0[slot] as usize) {
            g.synth.sfx(Sfx::Coin);
        }
    }

    /// Puts back what wasn't paid for, and keeps the rest on.
    fn leave(&mut self, g: &mut Game) {
        for slot in 0..N_SLOTS {
            if self.owed(g, slot).is_some() {
                self.trying.0[slot] = self.before.0[slot];
            }
        }
        g.dress(self.trying);
        if g.flags[F_START] {
            g.autosave();
        }
    }

    pub fn draw(&self, g: &Game, c: &mut Canvas) {
        c.clear(0x352c63);
        for i in 0..15 {
            c.rect(0, i * 16, W, 8, 0x3a3069);
        }
        c.text(12, 8, self.title, AMBER);
        c.text_right(308, 8, &format!("$ {}", g.coins), AMBER);
        c.panel(8, 24, 104, 170);
        self.draw_hero(c, g.ticks as i32);
        c.panel(116, 24, 196, 170);
        for (slot, (name, pieces)) in SLOTS.iter().enumerate() {
            let y = 31 + slot as i32 * 17;
            if slot == self.cursor {
                c.select(120, y - 3, 188, 16);
            }
            c.text(126, y, name, CREAM);
            let piece = pieces[self.trying.0[slot] as usize].name;
            c.text_right(302, y, &format!("< {piece} >"), if self.owed(g, slot).is_some() { RED } else { AMBER });
        }
        let y = 33 + DONE as i32 * 17;
        if self.cursor == DONE {
            c.select(120, y - 3, 188, 16);
        }
        let bill = self.bill(g);
        let done = if bill == 0 { "That's me!".into() } else { format!("Buy it all for $ {bill}") };
        c.text_center(214, y, &done, if bill > g.coins { RED } else { CREAM });
        c.panel(8, 197, 304, 22);
        let about = match (self.cursor < DONE).then(|| self.owed(g, self.cursor)).flatten() {
            Some(price) if price > g.coins => format!("$ {price}. That's more than you have."),
            Some(price) => format!("$ {price}. Press A to buy it."),
            None if bill > 0 => "Anything you don't buy stays here.".into(),
            None => "Up and Down to choose, Left and Right to change.".into(),
        };
        c.text(18, 203, &about, CREAM);
        c.text(12, 224, "A: choose   B: done", DIM);
    }

    /// The hero, three times life size, turning round.
    fn draw_hero(&self, c: &mut Canvas, t: i32) {
        const WIDE: i32 = 60;
        const HIGH: i32 = 56;
        // The way the hero faces: front, right, back and left, with a few steps on the way.
        let turn = (t / 80 % 4) as usize;
        let (side, dir) = [(1usize, 1usize), (2, 3), (0, 0), (2, 2)][turn];
        let step = [0usize, 1, 0, 2][(t / 10 % 4) as usize];
        // Drawn small first, where the big one will cover it.
        let (left, top) = (30, 70);
        c.rect(left, top, WIDE / RES, HIGH / RES, NAVY);
        c.org = ((left + 7) * RES, (top + 12) * RES);
        c.ellipse(8, 13, 6, 2, INK, 0.28);
        c.blit(&self.figure[side][step], -4, -9, dir == LEFT as usize);
        art::lantern(c, &self.trying, [(14, 6), (-1, 6), (0, 7), (12, 7)][dir]);
        c.org = (0, 0);
        let at = |x: i32, y: i32| ((top * RES + y) * PW + left * RES + x) as usize;
        let small: Vec<Rgb> =
            (0..HIGH).flat_map(|y| (0..WIDE).map(move |x| (x, y))).map(|(x, y)| c.px[at(x, y)]).collect();
        for (i, colour) in small.into_iter().enumerate() {
            let (x, y) = (i as i32 % WIDE, i as i32 / WIDE);
            c.fine(30 + x * 3, 130 + y * 3, 3, 3, colour);
        }
    }
}
