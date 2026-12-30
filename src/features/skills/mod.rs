//! Field skills: what kin can do outside battle. Pruning, shining, crumbling, flying and swimming.
//!
//! A skill is learned once, by the player, from a Warden whose beacon has just been lit (`WARDENS`). After that any kin
//! that suits it can do it, and it never takes up a battle move. `suits` works that out from a kin's types and build,
//! so new kin need nothing. Somebody in the same village (`LESSONS`) reminds people how it goes, teaches it to anyone
//! whose save is from before the Wardens did, and gives a kin to anyone who has none that can do it.
//!
//! The road on from each beacon needs what was just learned: `ROADS`, and the gap in the causeway (`F_GAP`). These
//! stand on ground that used to be open, so for a beacon that was lit before there were any, `settle` clears them on
//! loading.
//!
//! To add something to open: draw a marker over a wall, tree or water tile and give it an `Entity::Nook` with the next
//! free number. Rules, all checked by `tests/skills.rs`:
//! - Only solid tiles may become nooks or new ground, so an old save never wakes up inside a hedge.
//! - Nothing a skill opens may lead past fog, a Warden or a keeper's line of sight that the road would not lead past.
//! - Nobody can be stranded: hedges and rocks stay open for good, and anyone cut off from every way out is always
//!   offered driftwood, or finds that the rock gives way from their side.
//! - Water carries you only where `WATERS` lists the map, and only once its light is back.
mod play;
mod teachers;
use crate::features::Feature;
pub use {play::*, teachers::*};
pub mod art;
use crate::battle::{Foe, Kin};
use crate::data::*;
use crate::engine::audio::Sfx;
pub use crate::flags::{skills::*, N_NOOKS};
use crate::game::{Event, Game, Go};
use crate::world::maps::*;

pub static FEATURE: Feature = Feature {
    mend: settle,
    enter: Game::arrived,
    shove: |g, x, y, _| g.paddles(x, y).then_some(true),
    bump: Game::across_the_road,
    strolled: |g| {
        let afloat = g.afloat();
        if afloat {
            g.bob();
        }
        afloat
    },
    // What the road needs comes before any scene: a skill still to learn, or a kin to lend.
    poke: |g, x, y| g.offers(x, y) && g.field_skill(x, y),
    touch: Game::field_skill,
    beaten: |g, keeper, first| {
        if let Some(light) = KEEPERS.get(keeper).and_then(|k| k.beacon).filter(|_| first) {
            g.warden_teaches(light);
        }
    },
    beckons: Game::beckons,
    hero: |g| g.riding().then_some(Game::draw_afloat),
    alone: Game::afloat,
    lamp: Game::shine,
    over: Game::draw_skill,
    ..Feature::PLAIN
};

pub const PRUNE: usize = 0;
pub const SHINE: usize = 1;
pub const CRUMBLE: usize = 2;
pub const FLY: usize = 3;
pub const SWIM: usize = 4;
pub const N_SKILLS: usize = 5;

pub struct Skill {
    pub name: &'static str,
    pub who: &'static str,
    pub how: &'static str,
}

pub const SKILLS: [Skill; N_SKILLS] = [
    Skill {
        name: "Prune",
        who: "A Moss kin could, or one with claws or antlers.",
        how: "Clears overgrown paths. Face one and press A.",
    },
    Skill {
        name: "Shine",
        who: "A Glow, Ember or Spark kin could, or one that carries a lamp.",
        how: "Brightens caves, and clears the deepest dark.",
    },
    Skill {
        name: "Crumble",
        who: "A Stone kin could, or one that is big and heavy.",
        how: "Breaks cracked rocks. Face one and press A.",
    },
    Skill {
        name: "Fly",
        who: "A Gale kin could, or one with wings, if it's big enough to carry you.",
        how: "Pick a village you know on the map and press A.",
    },
    Skill {
        name: "Swim",
        who: "A Tide kin could, as long as it isn't an Ember one too. So could a fish or a frog.",
        how: "Carries you over water. Face it and press A.",
    },
];

#[derive(Clone, Copy)]
pub enum Thing {
    /// In the way until this skill clears it.
    Snag(usize),
    /// A treasure in a place that skills lead to.
    Find(&'static [Prize]),
}

/// Water that can be swum, and the kin met on it as (kind, how common). They are as strong as the wild kin ashore.
pub const WATERS: &[(usize, &[(usize, u32)])] = &[
    (WICK, &[]),
    (MOSS, &[]),
    (SALT, &[]),
    (LOW, &[]),
    (QUAY, &[]),
    (CIDER, &[]),
    (FERN, &[(59, 12), (110, 8)]),
    (DOWNS, &[(110, 12), (59, 10)]),
    (WHISPER, &[(10, 12), (59, 8), (92, 6)]),
    (CAVE, &[(10, 12), (45, 8), (92, 8)]),
    (GROTTO, &[(45, 12), (142, 12), (92, 8)]),
    (VAULT, &[(152, 12), (203, 8), (93, 10), (143, 4)]),
    (SHORE, &[(142, 14), (149, 10), (153, 10), (144, 8), (185, 3)]),
    (FELL, &[(11, 8), (60, 10), (142, 8)]),
    (MARSH, &[(190, 12), (195, 8), (60, 8)]),
    (RIME, &[(81, 12), (210, 10), (152, 6)]),
    (FLATS, &[(185, 12), (93, 10), (22, 8)]),
    (NIGHT, &[(190, 12), (195, 10), (145, 6)]),
    (STAR, &[(204, 12), (143, 4), (148, 8)]),
    (DIMHAVEN, &[(278, 12), (276, 6)]),
    (SHIVER, &[(278, 10), (276, 10), (269, 8), (210, 3)]),
    (LOCKMOUTH, &[(278, 8), (269, 6), (150, 6), (276, 4)]),
    (LARDER, &[(269, 10), (278, 10)]),
    (SEDGEWAYS, &[(290, 10), (279, 10), (286, 6), (150, 4)]),
    (MILL, &[(290, 12), (281, 6)]),
    (WATERSTAIR, &[(286, 12), (290, 8), (282, 2), (281, 3)]),
    (TANGLE, &[(302, 10), (300, 8), (290, 6), (150, 4)]),
    (BLOOMS, &[(300, 10), (302, 10), (286, 4)]),
    (RIVERBED, &[(302, 8), (290, 8), (314, 6)]),
    (NOONING, &[(290, 10), (302, 6)]),
    (RAFTERING, &[(286, 8), (279, 10), (150, 6)]),
    (SOUND, &[(142, 10), (143, 8), (149, 6), (150, 5), (154, 5), (145, 5), (152, 6), (17, 3)]),
];

/// Where you land, and the only places flying goes: just outside the door of each village's hearth.
pub const VILLAGES: [(usize, char); 10] = [
    (WICK, '2'),
    (MOSS, '2'),
    (KILN, '2'),
    (SALT, '2'),
    (LOW, '5'),
    (QUAY, '2'),
    (DIMHAVEN, '2'),
    (RAFTERING, '2'),
    (OVERLEAF, '3'),
    (NOONING, '4'),
];

// ---------------------------------------------------------------- who can do what
/// Whether a kin suits a skill, from its types and the way it is built.
pub fn suits(kind: usize, skill: usize) -> bool {
    let s = &SPECIES[kind];
    let (recipe, size) = crate::kin::art::build_of(kind);
    let plan = recipe.split(' ').next().unwrap_or("");
    let has = |l: &[&str]| recipe.split(' ').any(|f| l.contains(&f));
    let is = |t: Ty| s.types().contains(&t);
    match skill {
        PRUNE => {
            is(Ty::Moss)
                || ["prowl", "stag", "crab", "hermit"].contains(&plan)
                || has(&["antler", "horn", "tusk", "nub"])
        }
        SHINE => {
            is(Ty::Glow) || is(Ty::Ember) || is(Ty::Spark) || has(&["lamp", "droplamp", "lantern", "lure", "angler"])
        }
        CRUMBLE => is(Ty::Stone) || ["hulk", "brute", "golem", "menhir"].contains(&plan) || has(&["club"]),
        // A brick oven has wings, but no illusions.
        FLY => {
            size >= 0.82
                && !has(&["oven"])
                && (is(Ty::Gale)
                    || ["bird", "flyer", "moth", "owl", "bee", "heron", "kite", "glider"].contains(&plan)
                    || has(&["bat", "wing", "gauze"]))
        }
        SWIM => {
            !is(Ty::Ember) && is(Ty::Tide)
                || (["fish", "gemfish", "whale", "frog", "newt"].contains(&plan) && !(is(Ty::Ember) && is(Ty::Stone)))
        }
        _ => false,
    }
}

pub fn skills_of(kind: usize) -> Vec<usize> {
    (0..N_SKILLS).filter(|&k| suits(kind, k)).collect()
}

// ---------------------------------------------------------------- places
/// Water, or somewhere that is water for part of the story. `Game::wet` knows which it is now.
pub fn swimmable(map: usize, x: i32, y: i32) -> bool {
    (MAPS[map].tile(x, y) == '~' || matches!(MAPS[map].ent(x, y), Some(Entity::If(_, '~', _))))
        && WATERS.iter().any(|w| w.0 == map)
}

/// Whether somebody could be here in a save: on dry ground, or out on the water.
pub fn stands(map: usize, x: i32, y: i32) -> bool {
    !solid(MAPS[map].tile(x, y)) || swimmable(map, x, y)
}

pub fn lives_in_water(map: usize, kind: usize) -> bool {
    WATERS.iter().any(|w| w.0 == map && w.1.iter().any(|k| k.0 == kind))
}

pub fn landing(map: usize) -> Option<(i32, i32)> {
    VILLAGES.iter().find(|v| v.0 == map).and_then(|v| MAPS[map].find(v.1)).map(|(x, y)| (x, y + 1))
}

/// Nobody takes off under a roof, underground, or from the middle of a puzzle.
pub fn open_sky(map: usize) -> bool {
    !MAPS[map].biome.roofed() && !MAPS[map].entities.iter().any(|e| matches!(e.2, Entity::Piece(_)))
}
