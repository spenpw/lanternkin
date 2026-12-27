//! The new story, in chunks. Each file beside this one is one chunk: it owns its maps, people, battles and scenes, and
//! hands them over as a `Feature`, like everything else in the game (see src/features/mod.rs, which lists them all and
//! says what each hook is for). Building a chunk should not need edits anywhere else.
//!
//! # How to build a chunk
//!
//! Everything goes in your own file, in `FEATURE` or your own `State`. Leave out what you don't need:
//! `..Feature::PLAIN`.
//!
//! Flags and nooks are listed in src/flags.rs, under your chunk's name. Add yours there: a test finds clashes.
//! `src/story/proving.rs` is a small working chunk that uses most hooks. It only exists in unit tests: copy from it.
//!
//! **A map.** Yours are already in `maps`, empty, under their final numbers (`maps::FROGWALK` and so on). Redraw them
//! in place; never add, drop or reorder one. Legend and markers work as in src/world/maps.rs. Give it a `Warp` out, and patch the
//! way in:
//!
//! **A door, person or thing on an old map.** Add a `Patch`. Don't edit home.rs or isles.rs.
//! `Patch::Add(KILN, &[(7, 0)], 'marker', 'D', If(When::after(&[83]), '#', &Warp(COOPERAGE, '1', UP)))`
//! The marker letter must be new to that map. Each chunk has its own, so two chunks never clash on a map they share:
//! corrie `a d`, trials_home `e g i`, trials_isles `j l m`, bushel `( ) [ ] { }`, farwick `< > ?`, legends_a `v y z`,
//! legends_b `+ - / ;`, watch `* ' backtick`. On your own maps use what you like.
//! A walkable tile must never become solid. People may stand on one, but not where they'd block a path.
//! `Patch::Drop` takes something away, `Patch::Swap` puts something else in its place.
//!
//! **A condition.** `Entity::If(when, tile_until_then, &ent)` for anyone or anything. `When::after(&[a, b]).until(&[c])`
//! reads as "a and b have happened, c has not". `Entity::Mist(when, text)` is fog that lifts. It all follows the flags at
//! once.
//!
//! **A keeper.** Add a `Duel` with its flag, and `Entity::Keeper(flag, facing)` on a map. That's a whole keeper: they
//! spot you, fight, pay, and stay beaten. The number is the flag; `data::keeper(flag)` finds anyone, old or new.
//! Options: `friendly` (a loss costs nothing and nobody goes home), `late` (levels rise for a player who arrives
//! late), `again` (they rise only for one past level 50), `team` (when it depends on the player), `sky`, `sight: 0`
//! (never starts it), `tune`, and `then`, which queues a scene after the win. `gates` makes a keeper wait for
//! something. `lines` gives anyone already standing on a map new things to say. `target` is the win rate that
//! `cargo test balance_report -- --nocapture` holds you to.
//!
//! **A scene.** `Entity::Actor(look, facing, f)` runs `f(g, spot)` when spoken to; `Entity::Thing(&thing)` is the same for
//! objects. Queue what happens: `g.say("...")`, or `g.events.push_back(...)` with `Event::Ask`, `Give`, `Pay`, `Join`, `Wait`,
//! `Go`, `Do`, `Show`. `Event::Fight(Foe::Rare(flag), kin)` starts a legend's battle, and `g.duel(flag)` a keeper's.
//! **Results first, scene second**: set flags with `g.flags[f] = true` before you say anything. Whatever sits in the
//! queue as a Flag, Pay, Give, Charm, Join or Light is already in the save file if the game closes half-way. What
//! `Event::Do` or a "Yes" would do is not. To notice someone walking or arriving, use `step` and `arrive`. `arrive` runs
//! again when a saved game continues.
//!
//! **A puzzle.** Pieces from src/features/puzzle work on your maps: add the bounds to `rooms`, with `F_NONE` as the flag so that
//! leaving resets it. Pieces can't sit inside an `If`. For your own rules use `Thing`s, `step`, `poke`, `shove`,
//! `blocks`, `floor` and `paint`, with the position kept in your `State`. Keep the rules free of drawing so a test can
//! solve them.
//!
//! **A battle trick.** Add a `Trick` with the same flag as the foe. It may change any part of a turn and may keep
//! numbers in `battle.notes`. Don't add rules to src/battle. For things around a battle, use `ready` and `ended`.
//!
//! **A save line.** `save` returns whole lines such as `"climb 1 0 3\n"`, `load` gets the key and its numbers. Only
//! ever add keys, and cope with a missing or silly line. Things in your `State` that you don't save start afresh each
//! time.
//!
//! **Pages.** `pages` adds a page to the journal (A opens them, Left and Right turn them). `Event::Show` plays a
//! full-screen scene.
//!
//! Test with `Game::new`, flags set by hand and `tests/` bots. If a bot must get past your gates,
//! `story::open_gates(&mut flags)`.
use crate::battle::{Action, Ally, Battle, Rng};
use crate::data::{keeper, Keeper, Weather};
use crate::engine::audio::Tune;
use crate::features;
use crate::features::puzzle::Room;
use crate::game::Game;
use crate::world::isles::local_sky;
use crate::world::maps::*;

pub use crate::features::{Feature, Page};
pub use crate::world::patches::Patch;

pub mod bushel;
pub mod corrie;
pub mod farwick;
pub mod legends_a;
pub mod legends_b;
#[cfg(test)]
pub(crate) mod proving;
mod teams;
pub use teams::*;
pub mod trials_home;
pub use trials_home::F_KEEPSAKE;
pub mod trials_isles;
pub mod watch;

/// How many stand on each side of a duel.
#[derive(Clone, Copy)]
pub enum Pair {
    /// One against one.
    No,
    /// Two against two, both of the player's own.
    Two,
    /// Two against two, with somebody at the player's side.
    With(fn(&Game) -> Ally),
}

/// A keeper of the new story.
pub struct Duel {
    /// Their number, and the flag that says they are beaten.
    pub flag: usize,
    pub who: Keeper,
    /// A team that depends on the game so far, instead of `who.team`.
    pub team: Option<fn(&Game) -> Vec<(u16, u8)>>,
    /// Losing costs nothing: everyone is mended on the spot and this is said.
    pub friendly: Option<&'static str>,
    /// Raises levels for players who come here late.
    pub late: bool,
    /// Fought again and again, so that levels rise for players past level 50, but for nobody else. `late` does that too.
    pub again: bool,
    /// The weather for this battle, whatever hangs over the place.
    pub sky: Option<Weather>,
    /// How many tiles away they notice the player. With 0 they wait to be spoken to.
    pub sight: i32,
    pub pair: Pair,
    pub tune: Option<Tune>,
    /// The lowest and highest win rate that is fair, in per cent.
    pub target: (u32, u32),
    /// Queue what follows a win, after the words and the coins.
    pub then: Option<fn(&mut Game)>,
}

impl Duel {
    pub const fn new(flag: usize, who: Keeper, target: (u32, u32)) -> Duel {
        Duel {
            flag,
            who,
            team: None,
            friendly: None,
            late: false,
            again: false,
            sky: None,
            sight: 4,
            pair: Pair::No,
            tune: None,
            target,
            then: None,
        }
    }
}

/// A keeper, old or new, who only talks until the condition holds.
pub struct Gate {
    pub keeper: usize,
    pub when: When,
    pub text: &'static str,
}

/// New words for whoever stands at this marker, once the condition holds. The last one that holds counts.
pub struct Line {
    pub map: usize,
    pub mark: char,
    pub when: When,
    pub text: &'static str,
}

/// A full-screen scene of `len` frames. Holding A hurries it. Drawn with the frame reached.
pub struct Show {
    pub draw: fn(&mut Game, i32),
    pub len: i32,
    pub tune: Option<Tune>,
}

/// House rules for the battle with one foe, found by its flag.
pub struct Trick {
    pub flag: usize,
    /// Both sides have just stepped out.
    pub start: fn(&mut Battle),
    /// What the foe does this turn, if not its usual choice.
    pub choose: fn(&Battle, &mut Rng) -> Option<Action>,
    /// Both have chosen. `acts` holds what. False ends the turn here, for instance because `over` is now set.
    pub before: fn(&mut Battle, Action, &mut Rng) -> bool,
    /// Added to a side's speed. 10000 always goes first.
    pub speed: fn(&Battle, usize) -> f32,
    /// Whether a side may use the move in this slot. Always leave at least the free move.
    pub allowed: fn(&Battle, usize, usize) -> bool,
    /// The turn is done, but nobody has fallen over yet. `used` and `took` say what happened.
    pub after: fn(&mut Battle, &mut Rng),
    /// The chance that this lantern works, given what it would have been.
    pub bond: fn(&Battle, usize, u32) -> u32,
    /// A line under the foe, with a bar from 0 to 1, or a number below 0 for no bar.
    pub gauge: fn(&Battle) -> Option<(String, f32)>,
}

impl Trick {
    pub const PLAIN: Trick = Trick {
        flag: 0,
        start: |_| {},
        choose: |_, _| None,
        before: |_, _, _| true,
        speed: |_, _| 0.0,
        allowed: |_, _, _| true,
        after: |_, _| {},
        bond: |_, _, c| c,
        gauge: |_| None,
    };
}

/// What the new story remembers besides flags. Each chunk has a corner of its own.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    /// The kin the player set out with, in the save as `first`.
    pub first: Option<u16>,
    /// Friendly keepers who have just won, and won't start again until the player has been elsewhere.
    pub rested: Vec<usize>,
    pub corrie: corrie::State,
    pub trials_home: trials_home::State,
    pub trials_isles: trials_isles::State,
    pub bushel: bushel::State,
    pub farwick: farwick::State,
    pub legends_a: legends_a::State,
    pub legends_b: legends_b::State,
    pub watch: watch::State,
    #[cfg(test)]
    pub proving: proving::State,
}

// ---------------------------------------------------------------- lookups
pub fn duels() -> impl Iterator<Item = &'static Duel> {
    features::all().flat_map(|c| c.duels)
}

pub fn duel(flag: usize) -> Option<&'static Duel> {
    duels().find(|d| d.flag == flag)
}

pub fn trick(flag: usize) -> Option<&'static Trick> {
    features::all().flat_map(|c| c.tricks).find(|t| t.flag == flag)
}

pub fn rooms() -> impl Iterator<Item = Room> {
    features::all().flat_map(|c| c.rooms).copied()
}

/// The weather that hangs over a map.
pub fn sky(map: usize) -> Weather {
    features::all().flat_map(|c| c.skies).find(|s| s.0 == map).map_or_else(|| local_sky(map), |s| s.1)
}

pub fn tune(k: usize) -> Tune {
    duel(k).and_then(|d| d.tune).unwrap_or(if keeper(k).is_some_and(|k| k.beacon.is_some()) {
        Tune::Warden
    } else {
        Tune::Battle
    })
}

/// What a keeper says instead of fighting, while they wait for something.
pub fn waits(k: usize, flags: &[bool]) -> Option<&'static str> {
    features::all()
        .flat_map(|c| c.gates)
        .find(|g| g.keeper == k && !g.when.holds(flags))
        .map(|g| g.text)
}

/// New words for someone on an old map.
pub fn line(map: usize, mark: char, flags: &[bool]) -> Option<&'static str> {
    features::all()
        .flat_map(|c| c.lines)
        .filter(|l| l.map == map && l.mark == mark && l.when.holds(flags))
        .last()
        .map(|l| l.text)
}

/// The apprentices a Warden waits for.
pub fn tapers(keeper: usize) -> &'static [usize] {
    features::all().flat_map(|c| c.gates).find(|g| g.keeper == keeper).map_or(&[], |g| g.when.on)
}

/// Sets whatever every waiting keeper waits for. For tests that only want to walk through.
pub fn open_gates(flags: &mut [bool]) {
    for f in features::all().flat_map(|c| c.gates).flat_map(|g| g.when.on) {
        flags[*f] = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::KEEPERS;

    #[test]
    fn chunks_fit_together() {
        let mut flags: Vec<usize> = duels().map(|d| d.flag).collect();
        for d in duels() {
            assert!(
                (184..crate::flags::N_FLAGS).contains(&d.flag),
                "{} needs a flag from the story's own range, not {}",
                d.who.name,
                d.flag
            );
            assert!(d.target.0 < d.target.1 && d.target.1 <= 100, "{}: odd target", d.who.name);
            assert!(d.team.is_some() || !d.who.team.is_empty(), "{} has no team", d.who.name);
            assert!(d.who.beacon.is_none());
        }
        let n = flags.len();
        flags.sort();
        flags.dedup();
        assert_eq!(n, flags.len(), "two keepers share a flag");
        for c in features::all() {
            for g in c.gates {
                assert!(keeper(g.keeper).is_some(), "a gate for nobody: {}", g.keeper);
            }
            for l in c.lines {
                assert!(
                    MAPS[l.map].find(l.mark).is_some_and(|(x, y)| MAPS[l.map].ent(x, y).is_some()),
                    "{}: a line for nobody at {}",
                    MAPS[l.map].name,
                    l.mark
                );
            }
        }
        assert!(crate::features::puzzle::ROOMS.len() <= 64, "puzzle rooms are remembered in 64 bits");
        // The first keepers keep their numbers, and none of those reaches the treasures.
        assert_eq!(KEEPERS.len(), 34);
        assert!(
            (0..34).all(|k| keeper(k).unwrap().name == KEEPERS[k].name)
                && keeper(34).is_none()
                && keeper(F_ITEM).is_none()
        );
    }

    #[test]
    fn story_maps_keep_their_numbers() {
        let names = [
            "The Frogwalk",
            "The Long Kiln",
            "The Rope Loft",
            "The Quiet Hall",
            "The Rod Yard",
            "The Sleeping Stair",
            "The Cooperage",
            "The Salt Cellar",
            "Farwick",
            "The Granary",
            "The Frostlight Shelf",
            "The Lamp Below",
            "First Winter's Bed",
            "The Walking Wood",
            "Breath Rock",
            "The Mountain's Temper",
            "Eleven Minutes Past",
            "The First Star",
            "The Long Watch",
            "The Lamp Room",
        ];
        for (i, n) in names.iter().enumerate() {
            assert_eq!(MAPS[FROGWALK + i].name, *n);
        }
        assert_eq!(FROGWALK + names.len(), LAMPROOM + 1);
        // The last one is the tests' own, from proving.rs.
        assert_eq!(MAPS.len(), N_MAPS + 1, "N_MAPS in src/world/maps.rs has to count every map");
    }
}
