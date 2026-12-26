//! Everything that opens over the world: the main menu, its pages, shops and questions about kin.
//!
//! Pages lie on a stack, and the one on top gets the buttons. To add a page, add it to `Menu`, write its `keys` and `draw`
//! in a file here, and name both in `menu_keys` and `draw_menu`. A page that belongs to a feature can live with the feature.
//! Something to read at the back of the journal needs none of this: see `Page` in src/features/mod.rs.
pub(crate) mod bag;
mod craft;
mod favours;
pub mod guide;
pub(crate) mod journal;
mod kin_page;
mod lodge;
mod main_menu;
mod map_page;
mod options;
mod parts;
mod party;
pub(crate) use parts::{blank, icon, window};
pub use parts::{draw_party, draw_types, types_w};

use crate::engine::audio::Sfx;
use crate::engine::gfx::Canvas;
use crate::engine::pad::Pad;
use crate::features::cooking;
use crate::features::flame::Reading;
use crate::features::garden;
use crate::features::hearth;
use crate::features::lessons;
use crate::features::names::Naming;
use crate::features::nursery;
use crate::features::village;
use crate::features::wardrobe;
use crate::game::{Event, Game};

/// A page that is open, with its cursor. Kin are given by their place in the party.
pub(crate) enum Menu {
    Main(usize),
    /// The cursor, and the item that waits for a kin to be used on.
    Party(usize, Option<usize>),
    /// A kin, and the cursor among what can be done with it.
    PartyAct(usize, usize),
    Info(usize, usize),
    /// A kin, the slot to fill, and the cursor among the moves it knows.
    Teach(usize, usize, usize),
    Bag(usize),
    Journal(usize),
    /// One of the pages behind the journal, by its number in `features::pages`.
    Page(usize),
    Map,
    Options(usize),
    Controls,
    Craft(usize),
    Favours(usize),
    Train(usize, usize),
    Charm(usize, usize),
    Shop(usize),
    /// Which side: 0 the party, 1 the lodge.
    Lodge(usize, usize),
    /// A market cart, and the cursor among its goods.
    Market(usize, usize),
    Lesson(lessons::Page),
    Name(Naming),
    Leaf(usize),
    Flame(Reading),
    Wardrobe(Box<wardrobe::Page>),
    Cook(cooking::Pot),
    /// Who sits by the fire in the Warming House: the cursor among the party and the lodge.
    Fireside(usize),
    /// Furniture for the player's own cottage.
    Hearth(hearth::Page),
    /// A bed in the Lantern Garden, and the cursor among the berries to plant there.
    Seeds(usize, usize),
}

/// What a page made of the buttons.
pub(crate) struct Turn {
    /// The cursor moved, which has a sound.
    pub moved: bool,
    /// This page closes. B does that everywhere, unless the page decides otherwise.
    pub close: bool,
    /// Another page opens, on top of this one or in its place.
    pub open: Option<Menu>,
    /// Every page closes at once.
    pub leave: bool,
}

/// Moves a cursor up and down through a list, round its ends. True if it moved.
pub(crate) fn choose(cursor: &mut usize, rows: usize, pad: &Pad) -> bool {
    if rows == 0 {
        return false;
    }
    let before = *cursor;
    if pad.hit(Pad::DOWN) {
        *cursor = (*cursor + 1) % rows;
    }
    if pad.hit(Pad::UP) {
        *cursor = (*cursor + rows - 1) % rows;
    }
    before != *cursor
}

/// Right as 1, Left as -1.
fn sideways(pad: &Pad) -> i32 {
    pad.hit(Pad::RIGHT) as i32 - pad.hit(Pad::LEFT) as i32
}

impl Game {
    /// Gives the buttons to the page on top.
    pub(crate) fn menu_keys(&mut self, pad: &Pad) {
        // Something agreed to on a page, such as a flight, closes it.
        if let Some(Event::Skill(_) | Event::Go(..) | Event::Do(_)) = self.events.front() {
            return self.menu.clear();
        }
        let Some(mut top) = self.menu.pop() else { return };
        let mut turn = Turn { moved: false, close: pad.hit(Pad::B), open: None, leave: false };
        match &mut top {
            Menu::Main(cursor) => main_menu::keys(self, cursor, pad, &mut turn),
            Menu::Party(cursor, item) => party::keys(self, cursor, *item, pad, &mut turn),
            Menu::PartyAct(kin, cursor) => party::action_keys(self, *kin, cursor, pad, &mut turn),
            Menu::Teach(kin, slot, cursor) => party::teach_keys(self, *kin, *slot, cursor, pad, &mut turn),
            Menu::Info(kin, cursor) => kin_page::keys(self, kin, cursor, pad, &mut turn),
            Menu::Train(kin, cursor) => kin_page::train_keys(self, *kin, cursor, pad, &mut turn),
            Menu::Charm(kin, cursor) => kin_page::charm_keys(self, *kin, cursor, pad, &mut turn),
            Menu::Bag(cursor) => bag::keys(self, cursor, pad, &mut turn),
            Menu::Shop(cursor) => bag::shop_keys(self, cursor, pad, &mut turn),
            Menu::Market(cart, cursor) => bag::market_keys(self, *cart, cursor, pad, &mut turn),
            Menu::Craft(cursor) => craft::keys(self, cursor, pad, &mut turn),
            Menu::Favours(cursor) => favours::keys(self, cursor, pad, &mut turn),
            Menu::Journal(cursor) => journal::keys(self, cursor, pad, &mut turn),
            Menu::Leaf(cursor) => journal::leaf_keys(self, cursor, pad, &mut turn),
            Menu::Page(page) => journal::page_keys(self, *page, pad, &mut turn),
            Menu::Map => map_page::keys(self, pad, &mut turn),
            Menu::Options(cursor) => options::keys(self, cursor, pad, &mut turn),
            Menu::Controls => turn.close = pad.hit(!0),
            Menu::Lodge(side, cursor) => lodge::keys(self, side, cursor, pad, &mut turn),
            Menu::Lesson(page) => {
                let lesson = self.lesson_page(page, pad);
                (turn.moved, turn.close, turn.open) = (lesson.moved, lesson.close, lesson.push.map(Menu::Lesson));
            }
            Menu::Name(naming) => {
                turn.close = self.naming(naming, pad);
                if std::mem::take(&mut naming.look) {
                    turn.open = self.read_flame(naming.who).map(Menu::Flame);
                }
            }
            Menu::Flame(reading) => turn.close = self.reading(reading, pad),
            Menu::Wardrobe(page) => turn.close = page.keys(self, pad),
            Menu::Cook(pot) => turn.close = self.cook(pot, pad),
            Menu::Fireside(cursor) => self.choose_guests(cursor, pad, &mut turn),
            Menu::Hearth(page) => page.keys(self, pad, &mut turn),
            Menu::Seeds(bed, cursor) => garden::seed_keys(self, *bed, cursor, pad, &mut turn),
        }
        if turn.leave {
            return self.menu.clear();
        }
        if turn.moved {
            self.synth.sfx(Sfx::Blip);
        }
        if turn.close {
            self.synth.sfx(Sfx::Back);
        } else {
            self.menu.push(top);
        }
        if let Some(page) = turn.open {
            self.synth.sfx(Sfx::Ok);
            self.menu.push(page);
        }
    }

    pub(crate) fn draw_menus(&mut self) {
        let pages = std::mem::take(&mut self.menu);
        for (depth, page) in pages.iter().enumerate() {
            match page {
                Menu::Map => map_page::draw(self),
                // Pages opened from here replace it rather than piling on top.
                Menu::Main(_) if depth + 1 < pages.len() => {}
                _ => self.lend(|g, c| draw_menu(g, c, page)),
            }
        }
        self.menu = pages;
    }

    /// The page for painting a name, if it is open.
    pub(crate) fn name_screen(&self) -> Option<&Naming> {
        if let Some(Menu::Name(naming)) = self.menu.last() {
            Some(naming)
        } else {
            None
        }
    }
}

/// Draws one page. Full-screen ones hide whatever is below them.
fn draw_menu(g: &Game, c: &mut Canvas, page: &Menu) {
    match page {
        Menu::Main(cursor) => main_menu::draw(g, c, *cursor),
        Menu::Party(cursor, item) => party::draw(g, c, *cursor, *item),
        Menu::PartyAct(_, cursor) => party::draw_actions(g, c, *cursor),
        Menu::Teach(kin, _, cursor) => party::draw_teach(g, c, *kin, *cursor),
        Menu::Info(kin, cursor) => kin_page::draw(g, c, *kin, *cursor),
        Menu::Train(kin, cursor) => kin_page::draw_train(g, c, *kin, *cursor),
        Menu::Charm(kin, cursor) => kin_page::draw_charm(g, c, *kin, *cursor),
        Menu::Bag(cursor) => bag::draw(g, c, *cursor),
        Menu::Shop(cursor) => bag::draw_shop(g, c, *cursor),
        Menu::Market(cart, cursor) => {
            let goods = g.village.goods(*cart, village::Village::tier(&g.flags));
            village::draw_market(c, &goods, *cursor, g.coins);
        }
        Menu::Craft(cursor) => craft::draw(g, c, *cursor),
        Menu::Favours(cursor) => favours::draw(g, c, *cursor),
        Menu::Journal(cursor) => journal::draw(g, c, *cursor),
        Menu::Leaf(cursor) => journal::draw_leaf(g, c, *cursor),
        Menu::Page(page) => journal::draw_page(g, c, *page),
        Menu::Map => {}
        Menu::Options(cursor) => options::draw(g, c, *cursor),
        Menu::Controls => g.host.draw_controls(c),
        Menu::Lodge(side, cursor) => lodge::draw(g, c, *side, *cursor),
        Menu::Lesson(page) => {
            let view = lessons::View { party: &g.party, have: &g.lessons, coins: g.coins, mats: &g.mats };
            lessons::draw(c, page, &view);
        }
        Menu::Name(naming) => {
            if let Some(kin) = g.whose(naming.who) {
                naming.draw(c, kin, g.ticks);
            }
        }
        Menu::Flame(reading) => match reading.who {
            Some(who) => {
                if let Some(kin) = g.whose(who) {
                    reading.draw(c, kin, g.ticks as i32);
                }
            }
            None => draw_party(c, &g.party, reading.cur, "Whose flame shall I read?", g.ticks),
        },
        Menu::Wardrobe(page) => page.draw(g, c),
        Menu::Cook(pot) => g.draw_pot(c, pot),
        Menu::Fireside(cursor) => nursery::draw_list(g, c, *cursor),
        Menu::Hearth(page) => page.draw(g, c),
        Menu::Seeds(_, cursor) => garden::draw_seeds(g, c, *cursor),
    }
}
