//! Things to carry: items, charms, crafting materials and the recipes.
use super::types::Ty::{self, *};

pub struct Item {
    pub name: &'static str,
    pub price: i32,
    pub desc: &'static str,
}

const fn it(name: &'static str, price: i32, desc: &'static str) -> Item {
    Item { name, price, desc }
}

pub const DEW: usize = 0;
pub const HONEY: usize = 1;
pub const BALM: usize = 2;
pub const EMBERSEED: usize = 3;
pub const LANTERN: usize = 4;
pub const BRIGHT: usize = 5;
pub const FERNHEART: usize = 6;
pub const COALHEART: usize = 7;
pub const RILLHEART: usize = 8;
pub const GALEHEART: usize = 9;
pub const CRAGHEART: usize = 10;
pub const BOLTHEART: usize = 11;
pub const NIGHTHEART: usize = 12;
pub const DAYHEART: usize = 13;
pub const N_ITEMS: usize = 14;

/// Items that make sense in the middle of a battle come first.
pub const N_BATTLE: usize = 6;

#[rustfmt::skip]
pub const ITEMS: &[Item] = &[
    it("Dewdrop", 60, "Restores 25 HP, and more past level 50."),
    it("Honeyglow", 180, "Restores 70 HP, and more past level 50."),
    it("Clear Balm", 80, "Cures scorch, chill, snooze and daze."),
    it("Emberseed", 300, "Rekindles a guttered kin with half its HP."),
    it("Paper Lantern", 80, "Offer it to a wild kin to befriend it. Works best on tired kin."),
    it("Glass Lantern", 220, "A brighter invitation. Wild kin find it hard to refuse."),
    it("Fern Heart", 1800, "A heartstone as green as deep woods. Certain kin blaze up into something new near it."),
    it("Coal Heart", 1800, "A heartstone that never cools. Certain kin blaze up into something new near it."),
    it("Rill Heart", 1800, "A heartstone with water moving inside. Certain kin blaze up into something new near it."),
    it("Gale Heart", 1800, "A heartstone that hums in the wind. Certain kin blaze up into something new near it."),
    it("Crag Heart", 1800, "A heartstone heavier than it looks. Certain kin blaze up into something new near it."),
    it("Bolt Heart", 1800, "A heartstone that snaps at your fingers. Certain kin blaze up into something new near it."),
    it("Night Heart", 1800, "A heartstone that drinks the light. Certain kin blaze up into something new near it."),
    it("Day Heart", 1800, "A heartstone that is always warm. Certain kin blaze up into something new near it."),
];

pub struct Charm {
    pub name: &'static str,
    pub desc: &'static str,
    pub mats: [i32; 4],
}

const fn ch(name: &'static str, desc: &'static str, mats: [i32; 4]) -> Charm {
    Charm { name, desc, mats }
}

pub const WARM_STONE: u8 = 1;
pub const THORN_BAND: u8 = 2;
pub const SWIFT_BELL: u8 = 3;
pub const OAK_BUTTON: u8 = 4;
pub const WHETSTONE: u8 = 5;
pub const FOCUS_KNOT: u8 = 6;
pub const LAST_WICK: u8 = 7;
pub const PRISM: u8 = 8;
pub const RIBBON: u8 = 9;
pub const LOCKET: u8 = 10;
pub const VANE: u8 = 11;
pub const CLOVER: u8 = 12;

#[rustfmt::skip]
pub const CHARMS: &[Charm] = &[
    ch("No charm", "Nothing held.", [0; 4]),
    ch("Warm Stone", "Mends a little HP every turn.", [2, 5, 0, 3]),
    ch("Thorn Band", "Attackers are hurt when they strike.", [6, 0, 0, 3]),
    ch("Swift Bell", "Speed up by a fifth.", [0, 2, 6, 0]),
    ch("Oak Button", "Guard up by a fifth.", [4, 0, 0, 5]),
    ch("Whetstone", "Attack up by a sixth.", [0, 4, 0, 6]),
    ch("Focus Knot", "Comes in with 1 extra Focus.", [4, 0, 5, 0]),
    ch("Last Wick", "Survives one knockout blow from full HP.", [3, 6, 0, 3]),
    ch("Prism Shard", "Strong match-ups hit a fifth harder.", [0, 0, 5, 6]),
    ch("Clear Ribbon", "Shrugs off the first status each time in.", [5, 0, 5, 0]),
    ch("Glow Locket", "Gains half again as much glow.", [5, 5, 5, 5]),
    ch("Weather Vane", "Weather it calls lasts far longer.", [0, 3, 6, 2]),
    ch("Clover Pin", "Brilliant hits land more often.", [7, 0, 3, 0]),
];

pub const MATS: [&str; 4] = ["Petal", "Cinder", "Shell", "Shard"];

/// Which crafting material a type leaves behind.
pub fn mat_of(ty: Ty) -> usize {
    match ty {
        Moss | Glow | Plain => 0,
        Ember | Spark => 1,
        Tide | Gale => 2,
        Stone | Gloom => 3,
    }
}

/// Item recipes: item, how many it makes, materials.
pub const RECIPES: &[(usize, i32, [i32; 4])] = &[
    (DEW, 2, [2, 0, 1, 0]),
    (HONEY, 1, [3, 0, 1, 0]),
    (BALM, 2, [2, 0, 2, 0]),
    (EMBERSEED, 1, [2, 4, 0, 1]),
    (LANTERN, 3, [2, 2, 0, 0]),
    (BRIGHT, 1, [0, 2, 0, 3]),
];
