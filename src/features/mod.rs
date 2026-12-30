//! What the game is made of besides walking, talking and battling. Each feature lives in a file or folder of its own and
//! hands over one `Feature`: tables of what it adds, and hooks for the moments it cares about. The game loop never calls
//! a feature by name. It asks this list.
//!
//! # How to add a feature
//!
//! 1. Make `src/features/yours.rs`, with a `pub static FEATURE: Feature = Feature { ..Feature::PLAIN };` in it.
//! 2. Add `mod yours;` and `&yours::FEATURE` below.
//! 3. Fill in the hooks you need. Something to remember goes in a struct of your own, as a field of `Game`, with `save`,
//!    `load` and `forget`. Flags go in `flags.rs`.
//!
//! CONTRIBUTING.md walks through a whole small one, with a map and somebody to talk to.
//!
//! leaf.rs is a small one to look at. The parts of the story are features too: src/story/mod.rs tells how they are made.
use crate::battle::Battle;
use crate::data::Weather;
use crate::engine::gfx::Canvas;
use crate::engine::pad::Pad;
use crate::game::{Figure, Game};
use crate::kin::Kin;
use crate::story::{self, Duel, Gate, Line, Trick};
use crate::world::maps::{Entity, Map};
use crate::world::patches::Patch;
use puzzle::Room;

pub mod bicycle;
pub mod candlewood;
pub mod cooking;
pub mod deeps;
pub mod evening;
pub mod feats;
pub mod festival;
pub mod flame;
pub mod friendship;
pub mod garden;
pub mod gather;
pub mod hall;
pub mod hearth;
pub mod hearths;
pub(crate) mod hooks;
pub mod leaf;
pub mod lessons;
pub mod letters;
pub mod names;
pub mod nursery;
pub mod pairs;
pub mod puzzle;
pub mod quay;
pub mod rekindle;
pub mod skills;
pub mod solmark;
pub mod sound;
pub mod stage;
pub mod treasure;
pub mod village;
pub mod wardrobe;
pub mod wicks;

/// Every feature. The order counts where two of them answer the same hook:
/// - lessons before rekindle: a keeper gives what they promised before asking for a rematch.
/// - the streams of the Long Sound before bicycle, which sets the pace of every other step.
/// - bicycle before skills: a flight cools the buns, and skills then takes the flight off the queue.
/// - festival and feats before gather, rekindle and leaf: only the first piece of news on arriving is shown, and those
///   two say theirs just once.
/// - evening first: it darkens the picture, and whatever else shines goes on top.
/// - friendship next: it hears how every battle ended, whoever deals with it.
/// - village before gather: a new day may bring a new gathering.
/// - the story in the order its maps are numbered, with Candlewood after it, and then
///   any newer feature with maps.
static FEATURES: &[&Feature] = &[
    &evening::FEATURE,
    &friendship::FEATURE,
    &village::FEATURE,
    &lessons::FEATURE,
    &sound::STREAMS,
    &bicycle::FEATURE,
    &skills::FEATURE,
    &puzzle::FEATURE,
    &festival::FEATURE,
    &stage::FEATURE,
    &feats::FEATURE,
    &gather::FEATURE,
    &rekindle::FEATURE,
    &leaf::FEATURE,
    &flame::FEATURE,
    &wardrobe::FEATURE,
    &wicks::FEATURE,
    &cooking::FEATURE,
    &treasure::FEATURE,
    &letters::FEATURE,
    &story::corrie::FEATURE,
    &story::trials_home::FEATURE,
    &story::trials_isles::FEATURE,
    &story::bushel::FEATURE,
    &story::farwick::FEATURE,
    &story::legends_a::FEATURE,
    &story::legends_b::FEATURE,
    &story::watch::FEATURE,
    &candlewood::FEATURE,
    &nursery::FEATURE,
    &hearth::FEATURE,
    &garden::FEATURE,
    &hall::FEATURE,
    &sound::FEATURE,
    &deeps::FEATURE,
    &quay::FEATURE,
    &solmark::VOYAGE,
    &solmark::COAST,
    &solmark::LIGHT,
    &solmark::RIVER,
    &solmark::RAFT,
    &solmark::SLUICE_HOUSE,
    &solmark::JUNGLE,
    &solmark::TREETOP,
    &solmark::ROPEWALK_HALL,
    &solmark::HOURS,
    &solmark::DESERT,
    &solmark::EVERNOON_CITY,
    &solmark::NOONING_TOWN,
    &solmark::WELL_HOUSE,
    &solmark::RED_STAIRS,
    &solmark::HALFWAY_HOUSE,
    &solmark::CARAVAN,
    &pairs::FEATURE,
    &hearths::FEATURE,
    &feats::PAGE,
    #[cfg(test)]
    &story::proving::FEATURE,
];

pub(crate) fn all() -> impl Iterator<Item = &'static Feature> {
    FEATURES.iter().copied()
}

/// What a feature adds to the game. Hooks marked (first) stop at the first feature that answers.
pub struct Feature {
    // ---- Tables
    /// New maps, in the order of their numbers in world/maps.rs.
    pub maps: &'static [Map],
    /// Changes to maps drawn elsewhere.
    pub patches: &'static [Patch],
    pub duels: &'static [Duel],
    pub gates: &'static [Gate],
    pub lines: &'static [Line],
    pub rooms: &'static [Room],
    /// Weather that hangs over a map.
    pub skies: &'static [(usize, Weather)],
    pub tricks: &'static [Trick],
    pub pages: &'static [Page],

    // ---- Saving
    /// Whole lines such as `"climb 1 0 3\n"`. Only ever add keys.
    pub save: fn(&Game) -> String,
    /// A line of the save, if the key is yours, and its numbers. Cope with a missing or silly line.
    pub load: fn(&mut Game, &str, &[i32]),
    /// A save is about to load: go back to what a save without your lines should get.
    pub forget: fn(&mut Game),
    /// The lines are read, but nobody has been put anywhere yet: settle the flags that an old save lacks.
    pub mend: fn(&mut Game),
    /// Once, after a save has loaded: settle what an old save has missed.
    pub loaded: fn(&mut Game),

    // ---- Coming and going
    /// Through a door, by air, out of the title screen or put back by a puzzle's bell. True if it is another map.
    pub enter: fn(&mut Game, bool),
    /// On arriving anywhere, after `enter`. Also when carried home to a hearth.
    pub arrive: fn(&mut Game),
    /// On another map, once everything has settled: say so in `toast`, if it is still empty.
    pub news: fn(&mut Game),
    /// This many steps have gone by. A battle takes as long as 30, and arriving takes none.
    pub time: fn(&mut Game, i32),

    // ---- Every frame in the open
    /// Talking and menus included.
    pub tick: fn(&mut Game),
    /// Only with no words or menus up.
    pub frame: fn(&mut Game, &Pad),

    // ---- Walking
    /// Which way the player goes next, if that isn't simply the button held. (first)
    pub steer: fn(&mut Game) -> Option<Option<u8>>,
    /// How much of a tile this frame covers, in 48ths. (first)
    pub pace: fn(&mut Game, &Pad) -> Option<i32>,
    /// Something of yours stands on this tile of the current map, just now.
    pub blocks: fn(&Game, i32, i32) -> bool,
    /// Something of yours always stands on this tile of this map.
    pub fixed: fn(&Game, usize, i32, i32) -> bool,
    /// The player walks against something solid, facing this way. `None` if it isn't yours or won't move, `Some(false)`
    /// while it hasn't given way, and `Some(true)` once they may step onto the tile. Runs every frame. (first)
    pub shove: fn(&mut Game, i32, i32, u8) -> Option<bool>,
    /// Walking into this is as good as pressing A there: it explains itself.
    pub bump: fn(&Game, i32, i32) -> bool,
    /// After each finished step. True if something came of it, so that nobody spots the player as well. (first)
    pub step: fn(&mut Game) -> bool,
    /// The same, once nobody has. True if no wild kin should come now. (first)
    pub strolled: fn(&mut Game) -> bool,
    /// Wild kin keep to themselves.
    pub quiet: fn(&Game) -> bool,
    /// This wild kin would rather stay where it is than meet the player.
    pub shy: fn(&Game, &Kin) -> bool,
    /// A wild kin is about to step out of the grass. Somebody else may come instead.
    pub wild: fn(&mut Game, Kin) -> Kin,

    // ---- Talking
    /// A was pressed facing this tile. True if that was all. Runs before anything else, for plain tiles too. (first)
    pub poke: fn(&mut Game, i32, i32) -> bool,
    /// The same, once nobody wanted that: for whatever of yours always stands there. (first)
    pub touch: fn(&mut Game, i32, i32) -> bool,
    /// Somebody on the map is about to say what they always say. True if they had something better. (first)
    pub greet: fn(&mut Game, &Entity) -> bool,
    /// A villager here has just said what they always say, and may go on.
    pub chat: fn(&mut Game, i32, i32),
    /// A was pressed with nothing there.
    pub idle: fn(&mut Game),

    // ---- Battles
    /// A battle is about to begin.
    pub ready: fn(&mut Game, &mut Battle),
    /// A battle is over and the party is back. True if you have dealt with the result yourself. (first)
    pub ended: fn(&mut Game, &Battle) -> bool,
    /// This keeper has been beaten and has said so. True if it was the first time. Queue what follows.
    pub beaten: fn(&mut Game, usize, bool),
    /// A kin of a new kind has been befriended.
    pub befriended: fn(&mut Game),

    // ---- Menus
    /// Why this entry of the main menu ("Bag", "Craft"...) is closed at the moment. (first)
    pub bars: fn(&Game, &str) -> Option<&'static str>,
    /// Something from the bag was used outside a battle.
    pub used: fn(&mut Game, usize),
    /// How many extra things crafting makes.
    pub spare: fn(&Game) -> i32,

    // ---- Drawing, from the ground up. A tile is 16 across, and (0, 0) is the map's corner. The number is the frame.
    /// Flat on the ground of the current map, below everyone.
    pub floor: fn(&Game, &mut Canvas, i32),
    /// People and things that stand on the map, to be drawn among the others.
    pub(crate) stand: fn(&Game, &mut Vec<Figure>),
    /// How to draw the player, if not on foot. The canvas starts at the corner of their tile. (first)
    pub hero: fn(&Game) -> Option<fn(&mut Game, i32)>,
    /// The lead kin doesn't walk behind the player just now.
    pub alone: fn(&Game) -> bool,
    /// Whoever stands here has something new to say, and gets a mark over their head.
    pub beckons: fn(&Game, i32, i32) -> bool,
    /// Something makes whoever stands here turn this way. (first)
    pub heed: fn(&Game, i32, i32) -> Option<u8>,
    /// Above everyone.
    pub paint: fn(&Game, &mut Canvas, i32),
    /// The same, but bright even where the Hush lies.
    pub light: fn(&Game, &mut Canvas, i32),
    /// How much further the player sees in the dark.
    pub lamp: fn(&Game) -> f32,
    /// Above light and weather.
    pub over: fn(&mut Game, i32),
    /// Small signs in front of everything, while no words or menus are up. The canvas starts at the screen's corner.
    pub signs: fn(&Game, &mut Canvas),
}

impl Feature {
    /// Adds nothing and minds nothing.
    pub const PLAIN: Feature = Feature {
        maps: &[],
        patches: &[],
        duels: &[],
        gates: &[],
        lines: &[],
        rooms: &[],
        skies: &[],
        tricks: &[],
        pages: &[],
        save: |_| String::new(),
        load: |_, _, _| {},
        forget: |_| {},
        mend: |_| {},
        loaded: |_| {},
        enter: |_, _| {},
        arrive: |_| {},
        news: |_| {},
        time: |_, _| {},
        tick: |_| {},
        frame: |_, _| {},
        steer: |_| None,
        pace: |_, _| None,
        blocks: |_, _, _| false,
        fixed: |_, _, _, _| false,
        shove: |_, _, _, _| None,
        bump: |_, _, _| false,
        step: |_| false,
        strolled: |_| false,
        quiet: |_| false,
        shy: |_, _| false,
        wild: |_, kin| kin,
        poke: |_, _, _| false,
        touch: |_, _, _| false,
        greet: |_, _| false,
        chat: |_, _, _| {},
        idle: |_| {},
        ready: |_, _| {},
        ended: |_, _| false,
        beaten: |_, _, _| {},
        befriended: |_| {},
        bars: |_, _| None,
        used: |_, _| {},
        spare: |_| 0,
        floor: |_, _, _| {},
        stand: |_, _| {},
        hero: |_| None,
        alone: |_| false,
        beckons: |_, _, _| false,
        heed: |_, _, _| None,
        paint: |_, _, _| {},
        light: |_, _, _| {},
        lamp: |_| 0.0,
        over: |_, _| {},
        signs: |_, _| {},
    };
}

/// A page in the back of the journal.
pub struct Page {
    pub title: &'static str,
    /// Whether the player may see it yet.
    pub open: fn(&Game) -> bool,
    /// The page is already blank, with its title. The time is in frames.
    pub draw: fn(&Game, &mut Canvas, i32),
    /// Up, Down and A are yours.
    pub keys: fn(&mut Game, &Pad),
}

pub fn pages() -> Vec<&'static Page> {
    all().flat_map(|feature| feature.pages).collect()
}
