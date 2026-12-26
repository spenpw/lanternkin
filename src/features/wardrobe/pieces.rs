//! Everything the hero can wear: what it is called, its colours and where it comes from. Saves know a piece by its place
//! in its list, so new ones go at the end.
use crate::engine::gfx::Rgb;
use crate::features::village::FINE_ROUND;
use crate::game::Game;
use crate::world::maps::{F_END, HKILN, HLOW, HMOSS, HSALT};

/// How many kinds of fish an angler has caught.
const WHOLE_CREEL: usize = 10;
/// The Long Watch has been won.
const WATCH_WON: usize = crate::flags::watch::WON;

pub const SKIN: usize = 0;
pub const HAIR: usize = 1;
pub const HAIR_COLOUR: usize = 2;
pub const COAT: usize = 3;
pub const SCARF: usize = 4;
pub const HAT: usize = 5;
pub const BAG: usize = 6;
pub const LANTERN: usize = 7;
pub const N_SLOTS: usize = 8;

pub enum Source {
    /// Everybody has it.
    Free,
    /// Whose tailor sells it, by map, and for how much.
    Sold(usize, i32),
    /// It is there once this has been done.
    Won(fn(&Game) -> bool),
}
use Source::*;

pub struct Piece {
    pub name: &'static str,
    /// Its colour, and a second one for a band, a pattern or the heart of a flame.
    pub colours: [Rgb; 2],
    pub source: Source,
}

const fn p(name: &'static str, colour: Rgb, second: Rgb, source: Source) -> Piece {
    Piece { name, colours: [colour, second], source }
}

// Shapes that the drawing knows by number.
pub const LONG: u8 = 1;
pub const CURLY: u8 = 2;
pub const PLAITS: u8 = 3;

pub const BARE: u8 = 1;
pub const STRAW: u8 = 2;
pub const FLOWERS: u8 = 3;
pub const KILN_CAP: u8 = 4;
pub const BOBBLE: u8 = 5;
pub const SOUWESTER: u8 = 6;
pub const BERET: u8 = 7;
pub const STARGAZER: u8 = 8;
pub const ANGLER: u8 = 9;
pub const CROWN: u8 = 10;

pub const SATCHEL: u8 = 1;
pub const CREEL: u8 = 2;

pub const JAR: u8 = 1;
pub const GLOBE: u8 = 2;
pub const FLOAT: u8 = 3;
pub const STAR: u8 = 4;

/// The name of each slot and what may go in it. The first piece is what the hero starts with.
pub static SLOTS: [(&str, &[Piece]); N_SLOTS] = [
    (
        "Skin",
        &[
            p("Peach", 0xf2c69c, 0, Free),
            p("Porcelain", 0xfbe0c4, 0, Free),
            p("Honey", 0xe0b08a, 0, Free),
            p("Copper", 0xc98f68, 0, Free),
            p("Chestnut", 0x9a6a4a, 0, Free),
            p("Umber", 0x7a5038, 0, Free),
            p("Ebony", 0x5a3a2c, 0, Free),
        ],
    ),
    (
        "Hair",
        &[p("Short", 0, 0, Free), p("Long", 0, 0, Free), p("Curly", 0, 0, Free), p("Plaits", 0, 0, Free)],
    ),
    (
        "Hair colour",
        &[
            p("Brown", 0x5f4038, 0, Free),
            p("Black", 0x2c2634, 0, Free),
            p("Red", 0xb04a3a, 0, Free),
            p("Fair", 0xe0b458, 0, Free),
            p("Grey", 0x9a9aa8, 0, Free),
            p("White", 0xf0ece4, 0, Free),
            p("Violet", 0x7a5fb0, 0, Free),
            p("Teal", 0x3f9a98, 0, Free),
        ],
    ),
    (
        "Coat",
        &[
            p("Amber", 0xe0a030, 0, Free),
            p("Moss", 0x4f9a58, 0, Free),
            p("Sea", 0x3f7fc0, 0, Free),
            p("Rose", 0xd8607a, 0, Free),
            p("Plum", 0x7a5fa0, 0, Free),
            p("Lily", 0xf0b8d0, 0, Sold(HMOSS, 240)),
            p("Ember", 0xc8503a, 0, Sold(HKILN, 320)),
            p("Sailcloth", 0xe8e0d0, 0, Sold(HSALT, 400)),
            p("Midnight", 0x3a3a6a, 0, Sold(HLOW, 600)),
        ],
    ),
    (
        "Scarf",
        &[
            p("None", 0, 0, Free),
            p("Reed", 0x5fa870, 0, Sold(HMOSS, 120)),
            p("Cinder", 0xd8483a, 0, Sold(HKILN, 160)),
            p("Harbour", 0x3f7fc0, 0, Sold(HSALT, 200)),
            p("Snow", 0xf4f0f8, 0, Sold(HLOW, 260)),
            p("Lily Dash", 0xf0c040, 0, Won(|g| g.village.wins.iter().any(|wins| *wins > 0))),
            p("Festival", 0xff9ac0, 0, Won(|g| g.village.wishes.best >= FINE_ROUND)),
        ],
    ),
    (
        "Hat",
        &[
            p("Lamplighter's", 0x3d4f8f, 0xffc14d, Free),
            p("None", 0, 0, Free),
            p("Straw hat", 0xe6c878, 0xc8503a, Sold(HMOSS, 200)),
            p("Flower crown", 0xf08aa8, 0xf8f4ff, Sold(HMOSS, 260)),
            p("Kiln cap", 0xa04a38, 0x5a3a30, Sold(HKILN, 240)),
            p("Bobble hat", 0x3f8f8a, 0xf4ead4, Sold(HKILN, 300)),
            p("Sou'wester", 0xf0c040, 0xc89030, Sold(HSALT, 340)),
            p("Beret", 0x8a3f58, 0x6a2f48, Sold(HSALT, 340)),
            p("Stargazer's", 0x3a3474, 0xffe08a, Sold(HLOW, 800)),
            p("Angler's", 0x6f8a4a, 0xe05a50, Won(|g| g.village.caught() >= WHOLE_CREEL)),
            p("Lamp crown", 0xffc14d, 0xfff6c0, Won(|g| g.flags[F_END])),
        ],
    ),
    (
        "Bag",
        &[
            p("None", 0, 0, Free),
            p("Satchel", 0x7a5236, 0xffc14d, Sold(HKILN, 280)),
            p("Creel", 0xc89a5a, 0x7a5a38, Sold(HSALT, 320)),
        ],
    ),
    (
        "Lantern",
        &[
            p("Amber", 0xffc14d, 0xfff6c0, Free),
            p("Glowmoss jar", 0x7fd86a, 0xe8ffc8, Sold(HMOSS, 300)),
            p("Kiln globe", 0xf08a7a, 0xffe4d8, Sold(HKILN, 450)),
            p("Net float", 0x6fc0f0, 0xe4f8ff, Sold(HSALT, 450)),
            p("Paper star", 0xffe07a, 0xfffbe0, Sold(HLOW, 700)),
            p("Dawn lamp", 0xf0a0d0, 0xfff0fa, Won(|g| g.flags[WATCH_WON])),
        ],
    ),
];

/// What the hero has on: a piece for each slot.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Outfit(pub [u8; N_SLOTS]);

impl Outfit {
    pub fn piece(&self, slot: usize) -> &'static Piece {
        &SLOTS[slot].1[self.0[slot] as usize]
    }

    /// The first colour of what is in this slot.
    pub fn colour(&self, slot: usize) -> Rgb {
        self.piece(slot).colours[0]
    }
}
