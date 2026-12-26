//! Ways in for tests and for the picture gallery.

use crate::features;
use crate::game::{Event, Game, Mode};
use crate::menus::Menu;
#[cfg(test)]
use crate::{battle::Outcome, kin::Kin};

impl Game {
    /// Opens the page behind the journal that has this title.
    pub fn show_page(&mut self, title: &str) {
        let page = features::pages().iter().position(|page| page.title == title);
        self.menu.push(Menu::Page(page.unwrap_or_else(|| panic!("no page called {title}"))));
    }

    /// One-line description of what the game is waiting on, for tests and bug reports.
    pub fn debug(&self) -> String {
        let b = if let Mode::Battle(a) = &self.mode { a.debug() } else { String::new() };
        format!(
            "menus {} events {} dialog {} fade {} prog {} {b}",
            self.menu.len(),
            self.events.len(),
            self.dialog.is_some(),
            self.fade.is_some(),
            self.stride
        )
    }

    /// Queue a story event directly; used by the screenshot gallery.
    pub fn debug_event(&mut self, e: Event) {
        self.events.push_back(e);
    }

    /// Ends the current battle at once.
    #[cfg(test)]
    pub(crate) fn finish(&mut self, o: Outcome) {
        let Mode::Battle(mut a) = std::mem::replace(&mut self.mode, Mode::World) else {
            panic!("no battle: {}", self.debug())
        };
        a.battle.over = Some(o);
        self.end_fight(a.battle);
    }

    /// As if this kin had gained a level in the current battle.
    #[cfg(test)]
    pub(crate) fn grew_in_battle(&mut self, kin: usize) {
        if let Mode::Battle(a) = &mut self.mode {
            a.battle.grew[kin] = true;
        }
    }

    /// The player's kin in the current battle.
    #[cfg(test)]
    pub(crate) fn arena_mine(&mut self) -> Option<&mut Vec<Kin>> {
        if let Mode::Battle(a) = &mut self.mode {
            Some(&mut a.battle.mine)
        } else {
            None
        }
    }

    /// How many rows the journal has.
    #[cfg(test)]
    pub(crate) fn debug_kinds(&self) -> usize {
        crate::menus::journal::kinds(self).len()
    }

    /// A page, a list or a question is open.
    #[cfg(test)]
    pub(crate) fn asked(&self) -> bool {
        !self.menu.is_empty()
    }
}
