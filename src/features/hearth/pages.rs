//! The carpenter's catalogue, and the store cupboard.
use super::pieces::{From, N, PIECES};
use super::MOST;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::game::Game;
use crate::menus::{blank, choose, window, Turn};

/// Each with its cursor.
pub(crate) enum Page {
    Catalogue(usize),
    /// Something to put on this tile.
    Store(usize, (i32, i32)),
}

const ROWS: usize = 8;

/// What the carpenter makes.
fn goods() -> Vec<usize> {
    (0..N).filter(|piece| matches!(PIECES[*piece].from, From::Shop(_))).collect()
}

/// The store, after the rug on this tile if there is one.
fn choices(g: &Game, at: (i32, i32)) -> Vec<usize> {
    g.rug_at(at).into_iter().chain(g.stored()).collect()
}

impl Page {
    pub(crate) fn keys(&mut self, g: &mut Game, pad: &Pad, turn: &mut Turn) {
        match self {
            Page::Catalogue(cursor) => {
                let goods = goods();
                turn.moved = choose(cursor, goods.len(), pad);
                if pad.hit(Pad::A) {
                    let piece = goods[*cursor];
                    let bought = g.order(piece);
                    g.synth.sfx(if bought { Sfx::Coin } else { Sfx::Bump });
                }
                if turn.close {
                    g.autosave();
                }
            }
            Page::Store(cursor, at) => {
                let rows = choices(g, *at);
                turn.moved = choose(cursor, rows.len(), pad);
                let Some(&piece) = rows.get(*cursor).filter(|_| pad.hit(Pad::A)) else {
                    return;
                };
                if *cursor == 0 && g.rug_at(*at).is_some() {
                    g.take_away(piece, *at);
                } else if g.put(piece, *at) {
                    g.synth.sfx(Sfx::Ok);
                } else {
                    return g.synth.sfx(Sfx::Bump);
                }
                g.autosave();
                turn.leave = true;
            }
        }
    }

    pub(crate) fn draw(&self, g: &Game, c: &mut Canvas) {
        let (title, rows, cursor, help) = match self {
            Page::Catalogue(cursor) => ("Made by Wendle", goods(), *cursor, "A: buy one   B: done"),
            Page::Store(cursor, at) => ("What goes here?", choices(g, *at), *cursor, "A: put it here   B: nothing"),
        };
        blank(c, title);
        if let Page::Catalogue(_) = self {
            c.text_right(308, 8, &format!("$ {}", g.coins), AMBER);
        }
        c.panel(8, 24, 206, 136);
        c.panel(218, 24, 94, 136);
        c.panel(8, 164, 304, 50);
        c.text(12, 222, help, DIM);
        let top = window(cursor, rows.len(), ROWS);
        for (i, &piece) in rows.iter().enumerate().skip(top).take(ROWS) {
            let y = 31 + (i - top) as i32 * 16;
            if i == cursor {
                c.select(12, y - 3, 198, 16);
            }
            let (here, shade) = match (self, &PIECES[piece].from) {
                (Page::Store(_, at), _) if i == 0 && g.rug_at(*at).is_some() => ("take it up".into(), AMBER),
                (Page::Catalogue(_), From::Shop(price)) => {
                    (format!("$ {price}"), if g.coins >= *price { AMBER } else { RED })
                }
                _ => (format!("x{}", g.in_store(piece)), DIM),
            };
            c.text(20, y, PIECES[piece].name, CREAM);
            c.text_right(204, y, &here, shade);
        }
        let Some(&piece) = rows.get(cursor) else { return };
        // A bit of floor, with the piece on it.
        c.rect(228, 56, 74, 74, 0x8a5a3c);
        for plank in 0..6 {
            c.rect(228, 56 + plank * 12, 74, 11, if plank % 2 == 0 { 0xc08a58 } else { 0xb88250 });
        }
        let org = c.org;
        c.org = (org.0 + 257 * RES, org.1 + 96 * RES);
        (PIECES[piece].draw)(g, c, g.ticks as i32);
        c.org = org;
        let words = match (self, g.fits_here(piece, self)) {
            (Page::Store(..), false) if cursor > 0 || !PIECES[piece].flat => "It would be in the way there.",
            _ => PIECES[piece].about,
        };
        for (i, line) in wrap(words, 280).iter().enumerate() {
            c.text(18, 174 + i as i32 * 15, line, CREAM);
        }
        if let Page::Catalogue(_) = self {
            c.text_right(302, 196, &format!("You have {}", g.cottage.owned[piece]), DIM);
        }
    }
}

impl Game {
    fn order(&mut self, piece: usize) -> bool {
        let From::Shop(price) = PIECES[piece].from else { return false };
        let can = self.coins >= price && self.cottage.owned[piece] < MOST;
        if can {
            self.coins -= price;
            self.cottage.owned[piece] += 1;
        }
        can
    }

    fn fits_here(&self, piece: usize, page: &Page) -> bool {
        matches!(page, Page::Store(_, at) if self.fits(piece, *at))
    }
}
