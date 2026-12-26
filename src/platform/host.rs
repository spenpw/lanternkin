//! What the game and the shell running it tell each other: which buttons the device has, and whether saving works.
//! The wording of controls and reasons comes from the shell, so nothing here knows about keys, files or browsers.
use crate::engine::gfx::*;

/// Anything the font can't draw becomes a question mark, since reasons can come straight from the system.
fn plain(s: &str) -> String {
    s.chars().map(|c| if has_glyph(c) { c } else { '?' }).collect()
}

#[derive(Default)]
pub struct Host {
    /// (what it does, which button) rows; a row without a button is a heading. Empty if the shell shows its own list.
    pub controls: Vec<(String, String)>,
    /// Something to say on the title screen, such as why an old save can't be loaded.
    pub notice: String,
    /// The controls are showing over the title screen.
    pub open: bool,
    /// The player chose Save and is owed an answer.
    pub asked: bool,
    /// Why the last save failed, until one works.
    fault: Option<String>,
}

/// How to tell the player about a save.
pub enum Word {
    Toast(&'static str),
    Say(String),
}

impl Host {
    pub fn set_notice(&mut self, s: &str) {
        self.notice = plain(s);
    }

    pub fn failing(&self) -> bool {
        self.fault.is_some()
    }

    /// Takes the result of writing a save. Autosaves only speak up when saving stops or starts working.
    pub fn report(&mut self, r: Result<(), String>) -> Option<Word> {
        let (asked, failing) = (std::mem::take(&mut self.asked), self.fault.is_some());
        match r {
            Ok(()) => {
                self.fault = None;
                if asked {
                    Some(Word::Toast("Game saved."))
                } else if failing {
                    Some(Word::Toast("Saving works again."))
                } else {
                    None
                }
            }
            Err(why) => {
                let why = plain(&why);
                let say = format!(
                    "The game could not be saved. {why}\n\
                    You can play on, but until a save works, closing the game loses what you've done since the last \
                    one."
                );
                self.fault = Some(why);
                (asked || !failing).then_some(Word::Say(say))
            }
        }
    }

    pub fn draw_controls(&self, c: &mut Canvas) {
        c.clear(0x352c63);
        for i in 0..15 {
            c.rect(0, i * 16, W, 8, 0x3a3069);
        }
        c.text(12, 8, "Controls", AMBER);
        let n = self.controls.len().max(1) as i32;
        let gap = (190 / n).min(18);
        c.panel(8, 24, 304, n * gap + 10);
        for (i, (what, button)) in self.controls.iter().enumerate() {
            let y = 24 + 6 + i as i32 * gap + (gap - 9) / 2;
            if button.is_empty() {
                c.text(18, y, what, AMBER);
                continue;
            }
            c.text(18, y, what, DIM);
            c.text_right(302, y, button, CREAM);
        }
        c.text(12, 226, "Press any of these to go on.", DIM);
    }

    /// The title screen's message, if there is one.
    pub fn draw_notice(&self, c: &mut Canvas) {
        let fault = self.fault.as_ref().map(|f| format!("Your last save did not work. {f}"));
        let Some(s) = fault.or_else(|| (!self.notice.is_empty()).then(|| self.notice.clone())) else {
            return;
        };
        let lines = wrap(&s, 216);
        let h = lines.len() as i32 * 13 + 13;
        c.panel(8, 98, 238, h);
        for (i, l) in lines.iter().enumerate() {
            c.text(19, 105 + i as i32 * 13, l, CREAM);
        }
    }

    /// A quiet reminder while playing that nothing is being kept.
    pub fn draw_failing(&self, c: &mut Canvas) {
        if !self.failing() {
            return;
        }
        c.panel(6, 212, text_w("Not saving") + 22, 22);
        c.text(17, 218, "Not saving", 0xffa090);
    }
}
