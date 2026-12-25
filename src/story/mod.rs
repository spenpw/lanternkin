//! The new story, in chunks. Each file beside this one is one chunk: it owns its maps, people, battles and scenes, and
//! hands them over in one `Chunk`. The game asks this file, and this file asks every chunk, so building a chunk
//! should not need edits anywhere else.
//!
//! # How to build a chunk
//!
//! Everything goes in your own file, in `CHUNK` or your own `State`. Leave out what you don't need: `..Chunk::PLAIN`.
//! Flags come from the table in docs/STORY.md. Never invent one, never reuse one.
//! `src/story/proving.rs` is a small working chunk that uses every seam. It only exists in unit tests: copy from it.
//!
//! **A map.** Yours are already in `maps`, empty, under their final numbers (`maps::FROGWALK` and so on). Redraw them
//! in place; never add, drop or reorder one. Legend and markers work as in maps.rs. Give it a `Warp` out, and patch the
//! way in:
//!
//! **A door, person or thing on an old map.** Add a `Patch`. Don't edit maps.rs or isles.rs.
//! `Patch::Add(KILN, &[(7, 0)], 'marker', 'D', If(When::after(&[83]), '#', &Warp(COOPERAGE, '1', UP)))`
//! The marker letter must be new to that map. Each chunk has its own, so two chunks never clash on a map they share:
//! corrie `a d`, trials_home `e g i`, trials_isles `j l m`, bushel `( ) [ ] { }`, farwick `< > ?`, legends_a `v y z`,
//! legends_b `+ - / ;`, watch `* ' backtick`. On your own maps use what you like.
//! A walkable tile must never become solid. People may stand on one, but not where they'd block a path.
//! `Patch::Drop` takes something away, `Patch::Swap` puts something else in its place.
//!
//! **A condition.** `Ent::If(when, tile_until_then, &ent)` for anyone or anything. `When::after(&[a, b]).until(&[c])`
//! reads as "a and b have happened, c has not". `Ent::Mist(when, text)` is fog that lifts. It all follows the flags at
//! once.
//!
//! **A keeper.** Add a `Duel` with its flag, and `Ent::Keeper(flag, facing)` on a map. That's a whole keeper: they spot
//! you, fight, pay, and stay beaten. The number is the flag; `data::keeper(flag)` finds anyone, old or new. Options:
//! `friendly` (a loss costs nothing and nobody goes home), `late` (levels rise for a player who arrives late), `team`
//! (when it depends on the player), `sky`, `sight: 0` (never starts it), `tune`, and `then`, which queues a scene after
//! the win. `gates` makes a keeper wait for something. `lines` gives anyone already standing on a map new things to
//! say. `target` is the win rate that `cargo test balance_report -- --nocapture` holds you to.
//!
//! **A scene.** `Ent::Actor(look, facing, f)` runs `f(g, spot)` when spoken to; `Ent::Thing(&thing)` is the same for
//! objects. Queue what happens: `g.say("...")`, or `g.ev.push_back(...)` with `Ev::Ask`, `Give`, `Pay`, `Join`, `Wait`,
//! `Go`, `Do`, `Show`. `Ev::Fight(Foe::Rare(flag), kin)` starts a legend's battle, and `g.duel(flag)` a keeper's.
//! **Results first, scene second**: set flags with `g.flags[f] = true` before you say anything. Whatever sits in the
//! queue as a Flag, Pay, Give, Charm, Join or Light is already in the save file if the game closes half-way. What
//! `Ev::Do` or a "Yes" would do is not. To notice someone walking or arriving, use `step` and `arrive`. `arrive` runs
//! again when a saved game continues.
//!
//! **A puzzle.** Pieces from puzzle.rs work on your maps: add the bounds to `rooms`, with `F_NONE` as the flag so that
//! leaving resets it. Pieces can't sit inside an `If`. For your own rules use `Thing`s, `step`, `poke`, `shove`,
//! `blocks`, `floor` and `paint`, with the position kept in your `State`. Keep the rules free of drawing so a test can
//! solve them.
//!
//! **A battle trick.** Add a `Trick` with the same flag as the foe. It may change any part of a turn and may keep
//! numbers in `b.notes`. Don't add rules to battle.rs. For things around a battle, use `ready` and `ended`.
//!
//! **A save line.** `save` returns whole lines such as `"climb 1 0 3\n"`, `load` gets the key and its numbers. Only
//! ever add keys, and cope with a missing or silly line. Things in your `State` that you don't save start afresh each
//! time.
//!
//! **Pages.** `pages` adds a page to the journal (A opens them, Left and Right turn them). `Ev::Show` plays a
//! full-screen scene.
//!
//! Test with `Game::new`, flags set by hand and `tests/` bots. If a bot must get past your gates,
//! `story::open_gates(&mut flags)`.
use crate::battle::{Action, Battle, Rng};
use crate::data::{keeper, Keeper, Weather, SPECIES};
use crate::engine::audio::Tune;
use crate::engine::gfx::Canvas;
use crate::features::puzzle::Room;
use crate::game::{Game, Pad};
use crate::world::isles::local_sky;
use crate::world::maps::*;

pub mod bushel;
pub mod corrie;
pub mod farwick;
pub mod legends_a;
pub mod legends_b;
#[cfg(test)]
mod proving;
pub mod trials_home;
pub use trials_home::F_KEEPSAKE;
pub mod trials_isles;
pub mod watch;

/// Every chunk, in the order their maps are numbered.
static CHUNKS: &[&Chunk] = &[
    &corrie::CHUNK,
    &trials_home::CHUNK,
    &trials_isles::CHUNK,
    &bushel::CHUNK,
    &farwick::CHUNK,
    &legends_a::CHUNK,
    &legends_b::CHUNK,
    &watch::CHUNK,
    &crate::features::candlewood::CHUNK,
    #[cfg(test)]
    &proving::CHUNK,
];

/// What a chunk adds to the game. Hooks marked (first) stop at the first chunk that answers yes.
pub struct Chunk {
    pub maps: &'static [Map],
    pub patches: &'static [Patch],
    pub duels: &'static [Duel],
    pub gates: &'static [Gate],
    pub lines: &'static [Line],
    pub rooms: &'static [Room],
    /// Weather that hangs over a map.
    pub skies: &'static [(usize, Weather)],
    pub tricks: &'static [Trick],
    pub pages: &'static [Page],

    /// Once, after a save has loaded: settle what an old save has missed.
    pub loaded: fn(&mut Game),
    /// On arriving anywhere, also on the same map after a puzzle bell and when a saved game continues.
    pub arrive: fn(&mut Game),
    /// After each finished step. True if something came of it, so that nobody spots the player as well. (first)
    pub step: fn(&mut Game) -> bool,
    /// Every frame on the overworld, talking and menus included.
    pub tick: fn(&mut Game),
    /// A was pressed facing this tile. True if that was all. Runs before anything else, for plain tiles too. (first)
    pub poke: fn(&mut Game, i32, i32) -> bool,
    /// The player walks against something solid, facing this way. `None` if it isn't yours or won't move, `Some(false)`
    /// while it hasn't given way, and `Some(true)` once the tile is free and they may step onto it. Runs every frame.
    /// (first)
    pub shove: fn(&mut Game, i32, i32, u8) -> Option<bool>,
    /// Something of yours stands on this tile of the current map.
    pub blocks: fn(&Game, i32, i32) -> bool,
    /// A battle is about to begin.
    pub ready: fn(&mut Game, &mut Battle),
    /// A battle is over and the party is back. True if you have dealt with the result yourself. (first)
    pub ended: fn(&mut Game, &Battle) -> bool,
    /// Draw flat on the ground of the current map, below everyone. A tile is 16 across; (0, 0) is the map's corner.
    pub floor: fn(&Game, &mut Canvas, i32),
    /// The same, above everyone.
    pub paint: fn(&Game, &mut Canvas, i32),
    /// Why this entry of the main menu ("Bag", "Craft"...) is closed at the moment. (first)
    pub bars: fn(&Game, &str) -> Option<&'static str>,
    /// Something from the bag was used outside a battle.
    pub used: fn(&mut Game, usize),
    /// Wild kin keep to themselves.
    pub quiet: fn(&Game) -> bool,
    /// How many extra things crafting makes.
    pub spare: fn(&Game) -> i32,
    pub save: fn(&State) -> String,
    /// A line of the save, if the key is yours.
    pub load: fn(&mut State, &str, &[i32]),
}

impl Chunk {
    pub const PLAIN: Chunk = Chunk {
        maps: &[],
        patches: &[],
        duels: &[],
        gates: &[],
        lines: &[],
        rooms: &[],
        skies: &[],
        tricks: &[],
        pages: &[],
        loaded: |_| {},
        arrive: |_| {},
        step: |_| false,
        tick: |_| {},
        poke: |_, _, _| false,
        shove: |_, _, _, _| None,
        blocks: |_, _, _| false,
        ready: |_, _| {},
        ended: |_, _| false,
        floor: |_, _, _| {},
        paint: |_, _, _| {},
        bars: |_, _| None,
        used: |_, _| {},
        quiet: |_| false,
        spare: |_| 0,
        save: |_| String::new(),
        load: |_, _, _| {},
    };
}

/// A change to a map drawn elsewhere.
pub enum Patch {
    /// Map, spots, marker, the tile underneath, and who or what it is.
    Add(usize, &'static [(i32, i32)], char, char, Ent),
    /// Put something else where this marker stands.
    Swap(usize, char, Ent),
    /// Take away whatever this marker stands for, and leave its tile.
    Drop(usize, char),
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
    /// The weather for this battle, whatever hangs over the place.
    pub sky: Option<Weather>,
    /// How many tiles away they notice the player. With 0 they wait to be spoken to.
    pub sight: i32,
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
            sky: None,
            sight: 4,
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

impl State {
    pub fn to_save(&self) -> String {
        let mut s = self.first.map_or(String::new(), |f| format!("first {f}\n"));
        for c in CHUNKS {
            s += &(c.save)(self);
        }
        s
    }

    pub fn load(&mut self, key: &str, n: &[i32]) {
        if key == "first" {
            self.first = n.first().map(|v| *v as u16).filter(|v| matches!(v, 0 | 2 | 4));
        }
        for c in CHUNKS {
            (c.load)(self, key, n);
        }
    }
}

// ---------------------------------------------------------------- lookups
pub fn duels() -> impl Iterator<Item = &'static Duel> {
    CHUNKS.iter().flat_map(|c| c.duels)
}

pub fn duel(flag: usize) -> Option<&'static Duel> {
    duels().find(|d| d.flag == flag)
}

pub fn trick(flag: usize) -> Option<&'static Trick> {
    CHUNKS.iter().flat_map(|c| c.tricks).find(|t| t.flag == flag)
}

pub fn rooms() -> impl Iterator<Item = Room> {
    CHUNKS.iter().flat_map(|c| c.rooms).copied()
}

pub fn pages() -> Vec<&'static Page> {
    CHUNKS.iter().flat_map(|c| c.pages).collect()
}

/// The weather that hangs over a map.
pub fn sky(map: usize) -> Weather {
    CHUNKS.iter().flat_map(|c| c.skies).find(|s| s.0 == map).map_or_else(|| local_sky(map), |s| s.1)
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
    CHUNKS.iter().flat_map(|c| c.gates).find(|g| g.keeper == k && !g.when.holds(flags)).map(|g| g.text)
}

/// New words for someone on an old map.
pub fn line(map: usize, mark: char, flags: &[bool]) -> Option<&'static str> {
    CHUNKS
        .iter()
        .flat_map(|c| c.lines)
        .filter(|l| l.map == map && l.mark == mark && l.when.holds(flags))
        .last()
        .map(|l| l.text)
}

/// The apprentices a Warden waits for.
pub fn tapers(keeper: usize) -> &'static [usize] {
    CHUNKS.iter().flat_map(|c| c.gates).find(|g| g.keeper == keeper).map_or(&[], |g| g.when.on)
}

/// Sets whatever every waiting keeper waits for. For tests that only want to walk through.
pub fn open_gates(flags: &mut [bool]) {
    for f in CHUNKS.iter().flat_map(|c| c.gates).flat_map(|g| g.when.on) {
        flags[*f] = true;
    }
}

// ---------------------------------------------------------------- hooks
pub(crate) fn loaded(g: &mut Game) {
    for c in CHUNKS {
        (c.loaded)(g);
    }
}

pub(crate) fn arrive(g: &mut Game) {
    for c in CHUNKS {
        (c.arrive)(g);
    }
}

pub(crate) fn step(g: &mut Game) -> bool {
    CHUNKS.iter().any(|c| (c.step)(g))
}

pub(crate) fn tick(g: &mut Game) {
    for c in CHUNKS {
        (c.tick)(g);
    }
}

pub(crate) fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    CHUNKS.iter().any(|c| (c.poke)(g, x, y))
}

pub(crate) fn shove(g: &mut Game, x: i32, y: i32, d: u8) -> Option<bool> {
    CHUNKS.iter().find_map(|c| (c.shove)(g, x, y, d))
}

pub(crate) fn blocks(g: &Game, x: i32, y: i32) -> bool {
    CHUNKS.iter().any(|c| (c.blocks)(g, x, y))
}

pub(crate) fn ready(g: &mut Game, b: &mut Battle) {
    for c in CHUNKS {
        (c.ready)(g, b);
    }
}

pub(crate) fn ended(g: &mut Game, b: &Battle) -> bool {
    CHUNKS.iter().any(|c| (c.ended)(g, b))
}

pub(crate) fn floor(g: &Game, c: &mut Canvas, t: i32) {
    for k in CHUNKS {
        (k.floor)(g, c, t);
    }
}

pub(crate) fn paint(g: &Game, c: &mut Canvas, t: i32) {
    for k in CHUNKS {
        (k.paint)(g, c, t);
    }
}

pub(crate) fn bars(g: &Game, entry: &str) -> Option<&'static str> {
    CHUNKS.iter().find_map(|c| (c.bars)(g, entry))
}

pub(crate) fn used(g: &mut Game, item: usize) {
    for c in CHUNKS {
        (c.used)(g, item);
    }
}

pub(crate) fn quiet(g: &Game) -> bool {
    CHUNKS.iter().any(|c| (c.quiet)(g))
}

pub(crate) fn spare(g: &Game) -> i32 {
    CHUNKS.iter().map(|c| (c.spare)(g)).sum()
}

// ---------------------------------------------------------------- maps
/// The game's maps: those drawn in maps.rs, then every chunk's own, all with every patch applied.
pub fn settle_maps(drawn: &[Map]) -> Vec<Map> {
    let mut maps = drawn.to_vec();
    assert!(maps.len() == FROGWALK, "the story's maps start at {FROGWALK}, so new ones go at the very end");
    for c in CHUNKS {
        maps.extend_from_slice(c.maps);
    }
    for c in CHUNKS {
        patch(&mut maps, c.patches);
    }
    maps
}

/// Applies patches. The tables they make live as long as the game, like every other map.
pub fn patch(maps: &mut [Map], patches: &[Patch]) {
    for p in patches {
        let (Patch::Add(i, ..) | Patch::Swap(i, ..) | Patch::Drop(i, _)) = *p;
        let m = &mut maps[i];
        let mut rows: Vec<Vec<char>> = m.rows.iter().map(|r| r.chars().collect()).collect();
        let mut ents = m.ents.to_vec();
        match *p {
            Patch::Add(_, spots, mark, under, ent) => {
                assert!(
                    !ents.iter().any(|e| e.0 == mark) && !m.rows.iter().any(|r| r.contains(mark)),
                    "{}: marker {mark} is taken",
                    m.name
                );
                for &(x, y) in spots {
                    let was = m.raw(x, y);
                    assert!(
                        was != ' ' && !ents.iter().any(|e| e.0 == was),
                        "{}: {x},{y} is off the map or already taken",
                        m.name
                    );
                    if let Ent::If(_, shut, _) = ent {
                        assert!(
                            shut == was,
                            "{}: {x},{y} is {was} on the map, but {shut} until the condition holds",
                            m.name
                        );
                    }
                    assert!(
                        solid(was) || !solid(under),
                        "{}: {x},{y} can be walked on today, and must stay so",
                        m.name
                    );
                    rows[y as usize][x as usize] = mark;
                }
                ents.push((mark, under, ent));
            }
            Patch::Swap(_, mark, ent) => {
                ents.iter_mut()
                    .find(|e| e.0 == mark)
                    .unwrap_or_else(|| panic!("{}: nothing at marker {mark}", m.name))
                    .2 = ent
            }
            Patch::Drop(_, mark) => {
                let at = ents
                    .iter()
                    .position(|e| e.0 == mark)
                    .unwrap_or_else(|| panic!("{}: nothing at marker {mark}", m.name));
                let under = ents.remove(at).1;
                for c in rows.iter_mut().flatten() {
                    if *c == mark {
                        *c = under;
                    }
                }
            }
        }
        let rows: Vec<&'static str> = rows.into_iter().map(|r| &*r.into_iter().collect::<String>().leak()).collect();
        (m.rows, m.ents) = (rows.leak(), ents.leak());
    }
}

// ---------------------------------------------------------------- teams
/// The kin the player set out with: 0, 2 or 4.
pub fn first_kin(g: &Game) -> u16 {
    g.story.first.unwrap_or(0)
}

/// The one of Nana's three with the edge over yours.
pub fn edge_kin(first: u16) -> u16 {
    match first {
        0 => 4,
        2 => 0,
        _ => 2,
    }
}

/// The one that stayed by the hearth.
pub fn third_kin(first: u16) -> u16 {
    match first {
        0 => 2,
        2 => 4,
        _ => 0,
    }
}

/// The form a kin has grown into by this level.
pub fn grown(mut sp: u16, lvl: u8) -> u16 {
    while let Some((l, to)) = SPECIES[sp as usize].evo {
        if lvl < l {
            break;
        }
        sp = to;
    }
    sp
}

/// Levels for someone who arrives late: two below the player's second-strongest kin if that is more than written, but
/// no higher than 46.
pub fn late(team: &mut [(u16, u8)], party: impl Iterator<Item = u8>) {
    let mut l: Vec<u8> = party.collect();
    l.sort_unstable_by(|a, b| b.cmp(a));
    let Some(&second) = l.get(1).or(l.first()) else { return };
    let least = second.saturating_sub(2).min(46);
    for k in team {
        if k.1 < least {
            *k = (grown(k.0, least), least);
        }
    }
}

impl Duel {
    /// Their team for this player, before the difficulty setting.
    pub fn line_up(&self, g: &Game) -> Vec<(u16, u8)> {
        let mut t = self.team.map_or_else(|| self.who.team.to_vec(), |f| f(g));
        if self.late {
            late(&mut t, g.party.iter().map(|k| k.lvl));
        }
        t
    }
}

/// The first kin of a save from before the game remembered it. The three can also be met in the wild late in the game,
/// so if several have been befriended, the furthest along is the likeliest.
pub(crate) fn guess_first(g: &Game) -> Option<u16> {
    let best = |f: u16| {
        g.party
            .iter()
            .chain(&g.lodge)
            .filter(|k| k.sp == f || k.sp == f + 1)
            .map(|k| k.lvl as i32 + 1)
            .max()
            .unwrap_or(0)
    };
    [0u16, 2, 4].into_iter().filter(|f| g.friend[*f as usize]).max_by_key(|f| (best(*f), -(*f as i32)))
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
                (190..=255).contains(&d.flag),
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
        for c in CHUNKS {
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
    }

    #[test]
    fn patches_add_swap_and_drop() {
        let base = MAPS[WICK];
        let person = Ent::Sign("Hello");
        let mut m = [base];
        patch(
            &mut m,
            &[
                Patch::Add(0, &[(0, 0), (1, 0)], '(', 'D', Ent::If(When::after(&[190]), 'T', &Ent::Sign("A door"))),
                Patch::Swap(0, '7', person),
                Patch::Drop(0, '4'),
            ],
        );
        let mut flags = vec![false; N_FLAGS];
        assert_eq!((m[0].tile_in(0, 0, &flags), m[0].tile(1, 0)), ('T', 'D'));
        flags[190] = true;
        assert_eq!(m[0].tile_in(0, 0, &flags), 'D');
        let (x, y) = base.find('7').unwrap();
        assert!(matches!(m[0].ent(x, y), Some(Ent::Sign("Hello"))));
        let (x, y) = base.find('4').unwrap();
        assert!(m[0].ent(x, y).is_none() && m[0].raw(x, y) == '.');
        // Mistakes are caught the first time the game starts.
        let bad = |p: Patch| std::panic::catch_unwind(move || patch(&mut [MAPS[WICK]], &[p])).is_err();
        assert!(bad(Patch::Add(0, &[(2, 7)], '(', 'T', person)), "a path became a wall");
        assert!(bad(Patch::Add(0, &[(0, 0)], '7', 'T', person)), "a marker was used twice");
        assert!(
            bad(Patch::Add(0, &[(0, 0)], '(', 'D', Ent::If(When::ALWAYS, '%', &Ent::Boss))),
            "a wall changed its look early"
        );
        assert!(bad(Patch::Drop(0, '(')) && bad(Patch::Swap(0, '(', person)));
    }

    #[test]
    fn latecomers_meet_stronger_teams() {
        let raise = |party: &[u8], mut team: Vec<(u16, u8)>| {
            late(&mut team, party.iter().copied());
            team
        };
        // on time: hardly a difference
        assert_eq!(raise(&[14, 13, 9], vec![(4, 12), (6, 10)]), [(4, 12), (6, 11)]);
        // the second-strongest counts, and Tuffet has grown
        assert_eq!(raise(&[40, 30, 9], vec![(4, 12), (6, 29)]), [(5, 28), (6, 29)]);
        // never above 46, never below what is written
        assert_eq!(raise(&[50, 50], vec![(4, 12), (5, 48)]), [(5, 46), (5, 48)]);
        assert_eq!(raise(&[20], vec![(4, 12)]), [(5, 18)]);
        assert_eq!([0, 2, 4].map(|f| (edge_kin(f), third_kin(f))), [(4, 2), (0, 4), (2, 0)]);
        // The edge is a real one: Corrie's pick is strong against yours, and yours isn't against it.
        for f in [0u16, 2, 4] {
            let (you, me) = (&SPECIES[f as usize], &SPECIES[edge_kin(f) as usize]);
            assert!(you.takes(me.ty) > 1.0 && me.takes(you.ty) <= 1.0, "{} against {}", me.name, you.name);
        }
    }
}
