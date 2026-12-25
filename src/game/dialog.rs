//! The box at the bottom of the screen: pages of words, typed out, and a question at the end.

use crate::engine::gfx::{has_glyph, wrap, AMBER, CREAM, DIM, W};
use crate::game::{Ev, Game};

pub(crate) struct Dialog {
    pub(super) pages: Vec<Vec<String>>,
    pub(super) page: usize,
    pub(super) typed: usize,
    pub(super) yes: Option<Vec<Ev>>,
    pub(super) cur: usize,
}

impl Game {
    pub(crate) fn open(&mut self, s: &str, yes: Option<Vec<Ev>>) {
        debug_assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "the font can't print this: {s}");
        let mut pages = vec![];
        for part in s.split('\n') {
            for ch in wrap(part, 292).chunks(3) {
                pages.push(ch.to_vec());
            }
        }
        self.dlg = Some(Dialog { pages, page: 0, typed: 0, yes, cur: 0 });
    }

    pub(super) fn draw_dialog(&mut self) {
        let Some(d) = &self.dlg else { return };
        self.cv.panel(2, 180, W - 4, 58);
        let mut left = d.typed;
        for (i, l) in d.pages[d.page].iter().enumerate() {
            let n = l.len().min(left);
            left -= n;
            self.cv.text(13, 188 + i as i32 * 15, &l[..n], CREAM);
        }
        let total: usize = d.pages[d.page].iter().map(|l| l.len()).sum();
        if d.typed >= total {
            if d.page + 1 == d.pages.len() && d.yes.is_some() {
                self.cv.panel(252, 138, 62, 42);
                for (i, s) in ["Yes", "Not yet"].iter().enumerate() {
                    if i == d.cur {
                        self.cv.select(256, 143 + i as i32 * 16, 54, 15);
                    }
                    self.cv.text(261, 146 + i as i32 * 16, s, if i == d.cur { AMBER } else { DIM });
                }
            } else if self.ticks / 16 % 2 == 0 {
                self.cv.text(302, 226, "_", AMBER);
            }
        }
    }
}
