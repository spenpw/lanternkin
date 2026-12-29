//! The box at the bottom of the screen: pages of words, typed out, and perhaps a question at the end.
use crate::engine::audio::Sfx;
use crate::engine::gfx::{has_glyph, wrap, Canvas, AMBER, CREAM, DIM, W};
use crate::engine::pad::Pad;
use crate::game::{Event, Game};

const WIDTH: i32 = 292;
const LINES: usize = 3;

pub(crate) struct Dialog {
    pages: Vec<Vec<String>>,
    page: usize,
    /// Letters of this page shown so far.
    typed: usize,
    /// For a question: what follows a yes, and where the cursor is. 0 is "Yes".
    yes: Option<Vec<Event>>,
    cursor: usize,
}

impl Dialog {
    fn letters(&self) -> usize {
        self.pages[self.page].iter().map(|line| line.len()).sum()
    }

    fn on_last_page(&self) -> bool {
        self.page + 1 == self.pages.len()
    }

    /// A question is waiting for its answer.
    #[cfg(test)]
    pub(crate) fn asks(&self) -> bool {
        self.yes.is_some() && self.on_last_page() && self.typed >= self.letters()
    }

    /// A press of A would agree.
    #[cfg(test)]
    pub(crate) fn agrees(&self) -> bool {
        self.asks() && self.cursor == 0
    }

    /// These words are on one of its pages, however the lines are broken.
    #[cfg(test)]
    pub(crate) fn says(&self, words: &str) -> bool {
        self.pages.iter().any(|lines| lines.join(" ").contains(words))
    }

    fn draw(&self, c: &mut Canvas, ticks: u64) {
        c.panel(2, 180, W - 4, 58);
        let mut left = self.typed;
        for (i, line) in self.pages[self.page].iter().enumerate() {
            let shown = line.len().min(left);
            left -= shown;
            c.text(13, 188 + i as i32 * 15, &line[..shown], CREAM);
        }
        if self.typed < self.letters() {
            return;
        }
        if self.on_last_page() && self.yes.is_some() {
            c.panel(252, 138, 62, 42);
            for (i, answer) in ["Yes", "Not yet"].iter().enumerate() {
                let y = 143 + i as i32 * 16;
                if i == self.cursor {
                    c.select(256, y, 54, 15);
                }
                c.text(261, y + 3, answer, if i == self.cursor { AMBER } else { DIM });
            }
        } else if (ticks / 16).is_multiple_of(2) {
            c.text(302, 226, "_", AMBER);
        }
    }
}

impl Game {
    /// Shows words at once. Each line of them starts a page. With `yes` it's a question.
    pub(crate) fn open(&mut self, words: &str, yes: Option<Vec<Event>>) {
        debug_assert!(words.chars().all(|c| c == '\n' || has_glyph(c)), "the font can't print this: {words}");
        let mut pages = vec![];
        for part in words.split('\n') {
            pages.extend(wrap(part, WIDTH).chunks(LINES).map(<[String]>::to_vec));
        }
        self.dialog = Some(Dialog { pages, page: 0, typed: 0, yes, cursor: 0 });
    }

    /// Moves the cursor of a question that has just been asked to no.
    pub(super) fn doubt(&mut self) {
        if let Some(dialog) = &mut self.dialog {
            dialog.cursor = 1;
        }
    }

    pub(super) fn dialog_keys(&mut self, pad: &Pad) {
        let Some(dialog) = &mut self.dialog else { return };
        let letters = dialog.letters();
        if dialog.typed < letters {
            if dialog.typed % 3 == 0 {
                self.synth.sfx(Sfx::Blip);
            }
            dialog.typed += if self.fast_text || pad.held(Pad::B) { 4 } else { 1 };
            if pad.hit(Pad::A) {
                dialog.typed = letters;
            }
            return;
        }
        let last = dialog.on_last_page();
        if last && dialog.yes.is_some() && pad.hit(Pad::UP | Pad::DOWN) {
            dialog.cursor = 1 - dialog.cursor;
            self.synth.sfx(Sfx::Blip);
        }
        if !pad.hit(Pad::A | Pad::B) {
            return;
        }
        if !last {
            dialog.page += 1;
            dialog.typed = 0;
            return;
        }
        let agreed = dialog.yes.take().filter(|_| dialog.cursor == 0 && !pad.hit(Pad::B));
        self.dialog = None;
        if let Some(events) = agreed {
            self.synth.sfx(Sfx::Ok);
            for event in events.into_iter().rev() {
                self.events.push_front(event);
            }
        }
    }

    pub(super) fn draw_dialog(&mut self) {
        if let Some(dialog) = &self.dialog {
            dialog.draw(&mut self.canvas, self.ticks);
        }
    }
}
