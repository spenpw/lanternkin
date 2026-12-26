//! The Lampmaker's Wardrobe: how the hero looks. The first choice is made as a new game begins. After that there is the
//! looking-glass in the lodge, and a tailor at the hearth of each village with pieces of their own. Looks only: nothing
//! here helps in battle.
pub mod art;
mod page;
pub mod pieces;

pub(crate) use page::Page;
pub use pieces::Outfit;

use super::Feature;
use crate::data::{look, Look};
use crate::game::{Event, Game};
use crate::menus::Menu;
use crate::world::maps::{Entity, Thing, DOWN, HKILN, HLOW, HMOSS, HSALT, LODGE};
use crate::world::patches::Patch;
use pieces::{Source, N_SLOTS, SLOTS};

pub static FEATURE: Feature = Feature {
    patches: &[
        Patch::Add(LODGE, &[(12, 1)], '(', '_', Entity::Thing(&MIRROR)),
        Patch::Add(HMOSS, &[TAILOR], '(', '_', Entity::Actor(TWILL, DOWN, meet_twill)),
        Patch::Add(HKILN, &[TAILOR], '(', '_', Entity::Actor(SELVEDGE, DOWN, meet_selvedge)),
        Patch::Add(HSALT, &[TAILOR], '(', '_', Entity::Actor(GUSSET, DOWN, meet_gusset)),
        Patch::Add(HLOW, &[TAILOR], '(', '_', Entity::Actor(HEMMING, DOWN, meet_hemming)),
    ],
    save,
    load,
    forget: |g| {
        g.wardrobe = Wardrobe::default();
        g.dress(Outfit::default());
    },
    ..Feature::PLAIN
};

/// Where the tailor stands in every hearth.
const TAILOR: (i32, i32) = (3, 2);
const TWILL: Look = look::wear(look::BUN, [0x8a5a3a, 0xf0b8d0, 0xe8b890, 0x4a5a4a]);
const SELVEDGE: Look = look::wear(look::CAP, [0xa04a38, 0x5a5a66, 0x7a5038, 0x3a3444]);
const GUSSET: Look = look::wear(look::LONG, [0x2f2a3a, 0xe8e0d0, 0xc98f68, 0x2f3f66]);
const HEMMING: Look = look::wear(look::HOOD, [0xd8d4e0, 0x3a3a6a, 0xf0c8a4, 0x2f2a4a]);

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Wardrobe {
    outfit: Outfit,
    /// The pieces that were bought: a bit for each, by slot.
    bought: [u16; N_SLOTS],
}

impl Wardrobe {
    pub fn outfit(&self) -> &Outfit {
        &self.outfit
    }
}

impl Game {
    /// Puts these clothes on the hero, everywhere they are seen.
    pub fn dress(&mut self, outfit: Outfit) {
        self.wardrobe.outfit = outfit;
        self.forget_person(look::HERO);
    }

    /// What the hero has on.
    pub fn outfit(&self) -> Outfit {
        self.wardrobe.outfit
    }

    /// What is being tried on, if the page is open.
    pub fn wardrobe_page(&self) -> Option<Outfit> {
        self.menu
            .iter()
            .find_map(|menu| if let Menu::Wardrobe(page) = menu { Some(page.trying()) } else { None })
    }

    /// Whether this piece is the player's to wear.
    pub fn owns(&self, slot: usize, piece: usize) -> bool {
        match SLOTS[slot].1[piece].source {
            Source::Free => true,
            Source::Sold(..) => self.wardrobe.bought[slot] >> piece & 1 == 1,
            Source::Won(done) => done(self),
        }
    }

    /// Pays for a piece. False if the coins won't stretch to it.
    fn buy_piece(&mut self, slot: usize, piece: usize) -> bool {
        let Source::Sold(_, price) = SLOTS[slot].1[piece].source else { return false };
        if self.owns(slot, piece) || self.coins < price {
            return false;
        }
        self.coins -= price;
        self.wardrobe.bought[slot] |= 1 << piece;
        true
    }
}

/// `wardrobe`, what is worn in each slot, and then what was bought. Left out for whoever never changed a thing.
fn save(g: &Game) -> String {
    if g.wardrobe == Wardrobe::default() {
        return String::new();
    }
    let worn = g.wardrobe.outfit.0.iter().map(|piece| *piece as i32);
    let bought = g.wardrobe.bought.iter().map(|bits| *bits as i32);
    let numbers: Vec<String> = worn.chain(bought).map(|n| n.to_string()).collect();
    format!("wardrobe {}\n", numbers.join(" "))
}

fn load(g: &mut Game, key: &str, numbers: &[i32]) {
    if key != "wardrobe" || numbers.len() != 2 * N_SLOTS {
        return;
    }
    let mut outfit = Outfit::default();
    for slot in 0..N_SLOTS {
        let pieces = SLOTS[slot].1.len();
        if (0..pieces as i32).contains(&numbers[slot]) {
            outfit.0[slot] = numbers[slot] as u8;
        }
        g.wardrobe.bought[slot] = (numbers[N_SLOTS + slot] & ((1 << pieces) - 1)) as u16;
    }
    g.dress(outfit);
}

/// The first look in the glass, as a new game begins.
pub(crate) fn first_look(g: &mut Game) {
    g.menu.push(Menu::Wardrobe(Box::new(Page::new(g, "Who carries the lantern?"))));
}

static MIRROR: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| art::mirror(c, t),
    act: |g, _| {
        g.say("Nana's looking-glass. It has seen a lot of hats.");
        g.events
            .push_back(Event::Do(|g| g.menu.push(Menu::Wardrobe(Box::new(Page::new(g, "Looking-glass"))))));
    },
};

fn shop(g: &mut Game, words: &str) {
    g.say(words);
    g.events.push_back(Event::Do(|g| g.menu.push(Menu::Wardrobe(Box::new(Page::new(g, "Tailor"))))));
}

fn meet_twill(g: &mut Game, _: (i32, i32)) {
    shop(
        g,
        "Twill: Straw, petals and reed-green wool! Try on anything you like.\n\
        And whoever wins the Lily Dash gets a scarf you can't buy.",
    );
}

fn meet_selvedge(g: &mut Game, _: (i32, i32)) {
    shop(g, "Selvedge: Everything here is warm, and only some of it is singed. Try it on, no hurry.");
}

fn meet_gusset(g: &mut Game, _: (i32, i32)) {
    shop(
        g,
        "Gusset: If it keeps the sea out, I stitch it. Go on, try something.\n\
        Bring in ten kinds of fish and the anglers will find you a hat of their own.",
    );
}

fn meet_hemming(g: &mut Game, _: (i32, i32)) {
    shop(g, "Hemming: I sew by starlight, so mind the odd wandering button. What would you like to try?");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::gfx::{has_glyph, text_w};

    /// Room for the name of a piece on the page.
    const NAME_W: i32 = 84;

    #[test]
    fn every_piece_can_be_named_saved_and_come_by() {
        for (slot, (name, pieces)) in SLOTS.iter().enumerate() {
            assert!(pieces.len() <= 16 && matches!(pieces[0].source, Source::Free), "{name}");
            for (i, piece) in pieces.iter().enumerate() {
                assert!(piece.name.chars().all(has_glyph) && text_w(piece.name) <= NAME_W, "{}", piece.name);
                assert!(pieces[..i].iter().all(|other| other.name != piece.name), "{name}: {} twice", piece.name);
                if let Source::Sold(map, price) = piece.source {
                    assert!([HMOSS, HKILN, HSALT, HLOW].contains(&map) && price > 0);
                    let mut g = Game::new(1, None);
                    g.coins = price - 1;
                    assert!(!g.owns(slot, i) && !g.buy_piece(slot, i) && g.coins == price - 1);
                    g.coins = price;
                    assert!(g.buy_piece(slot, i) && g.owns(slot, i) && g.coins == 0);
                    assert!(!g.buy_piece(slot, i), "sold twice");
                }
            }
        }
    }

    #[test]
    fn clothes_are_saved_and_silly_lines_do_no_harm() {
        let mut g = Game::new(1, None);
        assert_eq!(save(&g), "", "an old save stays as it was");
        g.coins = 5000;
        assert!(g.buy_piece(pieces::HAT, 5));
        g.dress(Outfit([3, 2, 1, 4, 0, 5, 0, 0]));
        let text = g.to_save();
        let h = Game::new(2, Some(&text));
        assert_eq!((h.to_save(), &h.wardrobe), (text, &g.wardrobe));
        for bad in ["wardrobe", "wardrobe 9 9", "wardrobe 99 -4 99 99 99 99 99 99 -1 -1 -1 -1 -1 -1 -1 99999"] {
            let mut h = Game::new(2, Some(&format!("{}{bad}\n", Game::new(1, None).to_save())));
            let worn = *h.wardrobe.outfit();
            assert_eq!(worn, Outfit::default(), "{bad}");
            h.figure(look::HERO);
        }
    }
}
