//! The island of Tarnholm. Maps are ASCII; digits and symbols mark entities.
use crate::data::Look;
use crate::engine::audio::Tune;
use crate::engine::gfx::Canvas;
pub use crate::flags::{item_flag, world::*, N_FLAGS};
use crate::game::Game;
use std::sync::LazyLock;

pub use lanternkin_core::walk::{delta, solid, wild_tile, DOWN, LEFT, RIGHT, UP};

/// What somebody says, by what has happened: flags and words. The last flag that is up counts.
pub type Lines = &'static [(usize, &'static str)];

#[derive(Clone, Copy)]
pub enum Entity {
    /// Destination map, destination marker, direction to step off that marker.
    Warp(usize, char, u8),
    Npc(Look, u8, Lines),
    Keeper(usize, u8),
    Item(usize, usize, i32),
    Sign(&'static str),
    Fog(usize),
    Beacon(usize),
    Host(Look),
    Shop(Look),
    Starter(u16),
    Boss,
    /// One of a kind: species, level, and the flag set once it is befriended.
    Guardian(u16, u8, usize),
    /// Someone with a favour to ask: index into QUESTS.
    Asker(usize, Look, u8),
    /// Runs the endless trial once the story is over.
    Trial,
    /// Offers one of the pastimes in features/village, after a word about the news.
    Pastime(usize, Look, u8, Lines),
    /// A villager who turns up once a flag is set.
    Later(usize, Look, u8, Lines),
    /// A market cart three tiles wide: which one, who runs it, and the flag that brings it.
    Stall(usize, Look, usize),
    /// Part of a puzzle room: see features/puzzle.
    Piece(crate::features::puzzle::Piece),
    /// Anything above, but only while the condition holds. Until then the tile is the one given here.
    If(When, char, &'static Entity),
    /// Fog that lifts once its condition holds, and what it says before that.
    Mist(When, &'static str),
    /// Someone whose words and deeds are written in code.
    Actor(Look, u8, Deed),
    /// An object with its own drawing, such as a jar or a scale.
    Thing(&'static Thing),
    /// Something a skill opens up or leads to, and its own number in the save: see features/skills.
    Nook(usize, crate::features::skills::Thing),
}

use Entity::*;

impl Entity {
    /// What this is, whether or not it is there at the moment.
    pub fn core(&'static self) -> &'static Entity {
        if let If(_, _, e) = self {
            e.core()
        } else {
            self
        }
    }
}

/// What happens when the player faces something at this spot and presses A.
pub type Deed = fn(&mut Game, (i32, i32));

pub struct Thing {
    /// Solid things block the way; the others are drawn flat on the ground, below everyone.
    pub solid: bool,
    /// Draws it. The canvas is already moved, so (0, 0) to (16, 16) is its tile. Also given: its spot, and the time in
    /// frames.
    pub draw: fn(&Game, &mut Canvas, (i32, i32), i32),
    pub act: Deed,
}

/// A condition on the story flags: all of `on` set and none of `off`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct When {
    pub on: &'static [usize],
    pub off: &'static [usize],
}

impl When {
    pub const ALWAYS: When = When { on: &[], off: &[] };
    /// Once every one of these has happened.
    pub const fn after(on: &'static [usize]) -> When {
        When { on, off: &[] }
    }

    /// Until any one of these happens.
    pub const fn before(off: &'static [usize]) -> When {
        When { on: &[], off }
    }

    pub const fn until(self, off: &'static [usize]) -> When {
        When { on: self.on, off }
    }

    pub fn holds(&self, flags: &[bool]) -> bool {
        self.on.iter().all(|f| flags[*f]) && !self.off.iter().any(|f| flags[*f])
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Biome {
    Meadow,
    Indoor,
    Cave,
    Shore,
    Marsh,
    Tower,
    Forest,
    Fell,
    Snow,
    Ash,
    Flats,
    Orchard,
    Night,
    Foundry,
    Star,
    /// The bottom of the sea.
    Deep,
    /// The cold coast of Solmark: shingle, pale grass and a grey sea.
    Strand,
    /// Solmark's river country: water meadows, willows and reeds gone the colour of straw.
    River,
    /// Solmark's jungle: red earth, leaves as big as sheets, and drops with the tops of trees at the bottom.
    Jungle,
    /// Under the great desert: a city of yellow stone.
    Buried,
    /// Solmark's great desert: rose-coloured sand, dunes, striped cliffs, and the bed of a river that has gone.
    Desert,
}

impl Biome {
    /// Whether there's a roof, a hill or a whole sea overhead. Nobody flies, rides or meets the weather there.
    pub fn roofed(self) -> bool {
        matches!(self, Biome::Indoor | Biome::Cave | Biome::Buried | Biome::Deep | Biome::Tower)
    }
}

#[derive(Clone, Copy)]
pub struct Map {
    pub name: &'static str,
    pub rows: &'static [&'static str],
    pub entities: &'static [(char, char, Entity)],
    pub biome: Biome,
    pub tune: Tune,
    pub roof: u32,
    /// Colours stay muted until this flag is set.
    pub lit_by: usize,
    pub dark: bool,
    pub wild: &'static [(u16, u32)],
    pub lvls: (u8, u8),
}

pub const WICK: usize = 0;
pub const LODGE: usize = 1;
pub const FERN: usize = 2;
pub const MOSS: usize = 3;
pub const CAVE: usize = 4;
pub const KILN: usize = 5;
pub const SHORE: usize = 6;
pub const SALT: usize = 7;
pub const MARSH: usize = 8;
pub const TALLOW: usize = 9;
pub const HMOSS: usize = 10;
pub const HKILN: usize = 11;
pub const HSALT: usize = 12;
pub const COTTAGE: usize = 13;
pub const CMOSS: usize = 14;
pub const CKILN: usize = 15;
pub const CSALT: usize = 16;
pub const DOWNS: usize = 17;
pub const WHISPER: usize = 18;
pub const GROTTO: usize = 19;
pub const FELL: usize = 20;
pub const VAULT: usize = 21;
pub const LOW: usize = 22;
pub const HLOW: usize = 23;
pub const RIME: usize = 24;
pub const CIDER: usize = 25;
pub const FLATS: usize = 26;
pub const ASH: usize = 27;
pub const FOUNDRY: usize = 28;
pub const NIGHT: usize = 29;
pub const STAR: usize = 30;
pub const TUMBLE: usize = 31;
pub const GALLERY: usize = 32;
pub const HALL: usize = 33;
pub const LOFT: usize = 34;
pub const BAKERY: usize = 35;

// The new story. Each map is drawn in the file under src/story/ that owns it.
pub const FROGWALK: usize = 36;
pub const KILNWAY: usize = 37;
pub const ROPELOFT: usize = 38;
pub const QUIET: usize = 39;
pub const RODYARD: usize = 40;
pub const STAIR: usize = 41;
pub const COOPERAGE: usize = 42;
pub const CELLAR: usize = 43;
pub const FARWICK: usize = 44;
pub const GRANARY: usize = 45;
pub const FROSTLIGHT: usize = 46;
pub const LAMPBELOW: usize = 47;
pub const WINTER: usize = 48;
pub const WALKWOOD: usize = 49;
pub const BREATHROCK: usize = 50;
pub const TEMPER: usize = 51;
pub const ELEVEN: usize = 52;
pub const FIRSTSTAR: usize = 53;
pub const LONGWATCH: usize = 54;
pub const LAMPROOM: usize = 55;
pub const CANDLEWOOD: usize = 56;
pub const WARMHOUSE: usize = 57;
pub const MYHOUSE: usize = 58;
pub const GARDEN: usize = 59;
pub const SHUTTERS: usize = 60;
pub const SOUND: usize = 61;
pub const LAMPROAD: usize = 62;
pub const SUNKEN: usize = 63;
pub const QUAY: usize = 64;
pub const HQUAY: usize = 65;
pub const PLAYHOUSE: usize = 66;
pub const SHIPYARD: usize = 67;
pub const LODGING: usize = 68;
pub const QUAYLIGHT: usize = 69;
pub const MARKETROW: usize = 70;

// Solmark, the second land, and the ship that goes there. They are in src/features/solmark.
pub const CANDLE: usize = 71;
pub const BELOWDECK: usize = 72;
pub const DIMHAVEN: usize = 73;
pub const SHIVER: usize = 74;
pub const LOCKMOUTH: usize = 75;
pub const HDIM: usize = 76;
pub const DIMHOMES: usize = 77;
pub const CUPBOARD: usize = 78;
pub const LARDER: usize = 79;
pub const LAMPWALK: usize = 80;
pub const SEDGEWAYS: usize = 81;
pub const MILL: usize = 82;
pub const WATERSTAIR: usize = 83;
pub const EVENING: usize = 84;
pub const RAFTERING: usize = 85;
pub const HRAFT: usize = 86;
pub const RAFTHOMES: usize = 87;
pub const SLUICES: usize = 88;
pub const TANGLE: usize = 89;
pub const SWALLOWED: usize = 90;
pub const BLOOMS: usize = 91;
pub const OVERLEAF: usize = 92;
pub const HLEAF: usize = 93;
pub const LEAFHOMES: usize = 94;
pub const ROPEOFFICE: usize = 95;
pub const ROPEWALK: usize = 96;
pub const SANDS: usize = 97;
pub const RIVERBED: usize = 98;
pub const EVERNOON: usize = 99;
pub const NOONING: usize = 100;
pub const HNOON: usize = 101;
pub const NOONHOMES: usize = 102;
pub const WELLHOUSE: usize = 103;
pub const REDSTAIRS: usize = 104;
pub const HALFWAY: usize = 105;

/// Whether a map lies in Solmark, across the sea. The ship belongs to neither land.
pub fn in_solmark(map: usize) -> bool {
    (DIMHAVEN..=HALFWAY).contains(&map)
}

/// Whether the sea lies between two maps. It is too far for any wings.
pub fn overseas(from: usize, to: usize) -> bool {
    let aboard = |map| matches!(map, CANDLE | BELOWDECK);
    !aboard(from) && !aboard(to) && in_solmark(from) != in_solmark(to)
}

/// How many there are. A new map takes this number, and this goes up by one.
pub const N_MAPS: usize = 106;

/// Every map, with the story's own people and doors already added: see `story::Patch`.
pub static MAPS: LazyLock<Vec<Map>> = LazyLock::new(|| super::patches::settle_maps(super::home::DRAWN));

impl Map {
    pub fn w(&self) -> i32 {
        self.rows[0].len() as i32
    }

    pub fn h(&self) -> i32 {
        self.rows.len() as i32
    }

    pub fn raw(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w() || y >= self.h() {
            return ' ';
        }
        self.rows[y as usize].as_bytes()[x as usize] as char
    }

    /// Terrain with entity markers resolved to what lies beneath them.
    pub fn tile(&self, x: i32, y: i32) -> char {
        let c = self.raw(x, y);
        self.entities.iter().find(|e| e.0 == c).map_or(c, |e| e.1)
    }

    /// The same, for a game that has come this far: something conditional leaves its other tile until its time.
    pub fn tile_in(&self, x: i32, y: i32, flags: &[bool]) -> char {
        let c = self.raw(x, y);
        match self.entities.iter().find(|e| e.0 == c) {
            Some((_, _, If(w, shut, _))) if !w.holds(flags) => *shut,
            Some(e) => e.1,
            None => c,
        }
    }

    pub fn ent(&self, x: i32, y: i32) -> Option<&'static Entity> {
        let (c, entities) = (self.raw(x, y), self.entities);
        entities.iter().find(|e| e.0 == c).map(|e| &e.2)
    }

    /// Everyone and everything on the map, there now or not.
    pub fn all(&self) -> impl Iterator<Item = &'static Entity> {
        let entities = self.entities;
        entities.iter().map(|e| e.2.core())
    }

    /// Every spot where the player leaves this map walking left or right, or past a tree right in front of the way out.
    pub fn side_exits(&self) -> Vec<(i32, i32)> {
        let mut exits = vec![];
        for (mark, _, ent) in self.entities {
            let Warp(_, _, dir) = ent.core() else { continue };
            for (y, row) in self.rows.iter().enumerate() {
                for (x, _) in row.match_indices(*mark) {
                    let (x, y) = (x as i32, y as i32);
                    if matches!(*dir, LEFT | RIGHT) || self.tile(x, y + 1) == 'T' {
                        exits.push((x, y));
                    }
                }
            }
        }
        exits
    }

    pub fn find(&self, c: char) -> Option<(i32, i32)> {
        self.rows.iter().enumerate().find_map(|(y, r)| r.find(c).map(|x| (x as i32, y as i32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_are_sound() {
        for (mi, m) in MAPS.iter().enumerate() {
            for (y, r) in m.rows.iter().enumerate() {
                assert_eq!(r.len(), m.w() as usize, "{} row {y}", m.name);
                for c in r.chars() {
                    let known =
                        m.entities.iter().any(|e| e.0 == c) || "TRWwDLf~*#%^=|kphbtc.,:\"_rxosunVq&".contains(c);
                    assert!(known, "{} row {y}: unknown tile {c}", m.name);
                }
            }
            for (c, _, e) in m.entities {
                assert!(m.find(*c).is_some(), "{}: marker {c} unused", m.name);
                if let Warp(to, mk, d) = e.core() {
                    let t = &MAPS[*to];
                    let (x, y) = t.find(*mk).unwrap_or_else(|| panic!("{} -> {} {mk}", m.name, t.name));
                    let (dx, dy) = delta(*d);
                    assert!(
                        crate::features::skills::stands(*to, x + dx, y + dy),
                        "{} -> {}: lands in a wall",
                        m.name,
                        t.name
                    );
                    assert!(
                        t.entities.iter().any(|(k, _, e)| k == mk && matches!(e.core(), Warp(b, ..) if *b == mi)),
                        "one-way warp from {}",
                        m.name
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn entities_resolve() {
    let (x, y) = MAPS[MOSS].find('B').unwrap();
    assert!(matches!(MAPS[MOSS].ent(x, y), Some(Beacon(0))));
}

/// Every door opens, and no fog bank or gate can be walked around.
#[cfg(test)]
#[test]
fn doors_open_and_fog_holds() {
    let fog = |m: &Map, x: i32, y: i32| matches!(m.ent(x, y).map(Entity::core), Some(Fog(_) | Mist(..)));
    for m in MAPS.iter() {
        for y in 0..m.h() {
            for x in 0..m.w() {
                if m.tile(x, y) == 'D' {
                    assert!(
                        matches!(m.ent(x, y).map(Entity::core), Some(Warp(..))),
                        "{}: door at {x},{y} leads nowhere",
                        m.name
                    );
                }
                if fog(m, x, y) {
                    // Whatever lies behind a fog tile must be unreachable while the fog stands.
                    let open = |x: i32, y: i32| !solid(m.tile(x, y)) && !fog(m, x, y);
                    let sides: Vec<_> =
                        (0..4).map(delta).map(|d| (x + d.0, y + d.1)).filter(|p| open(p.0, p.1)).collect();
                    let Some(&start) = sides.first() else { continue };
                    let (mut seen, mut q) = (vec![start], vec![start]);
                    while let Some(p) = q.pop() {
                        for d in 0..4 {
                            let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                            if open(n.0, n.1) && !seen.contains(&n) {
                                seen.push(n);
                                q.push(n);
                            }
                        }
                    }
                    assert!(
                        sides.len() < 2 || sides.iter().any(|p| !seen.contains(p)),
                        "{}: fog at {x},{y} can be walked around",
                        m.name
                    );
                    let gate = |p: &(i32, i32)| matches!(m.ent(p.0, p.1).map(Entity::core), Some(Warp(..)));
                    assert!(
                        !seen.iter().any(|p| gate(p) && (0..4).map(delta).any(|d| fog(m, p.0 + d.0, p.1 + d.1)))
                            || seen.len() < 6,
                        "{}: exit behind the fog is reachable",
                        m.name
                    );
                }
            }
        }
    }
}

/// Every kin can be befriended somewhere, or grown from one that can. The two legends of the new story may still be
/// waiting for theirs, but never turn up in the grass.
#[cfg(test)]
#[test]
fn every_kin_is_obtainable() {
    use crate::data::{FIRST_OF_SOLMARK, FIRST_OF_THE_DEEP, N_COMMON, SPECIES};
    use crate::features::{deeps, evening, skills};
    // Only over there, on land or in the water.
    let across = |map: usize, kind: usize| kind >= FIRST_OF_SOLMARK && in_solmark(map);
    let mut got = vec![false; SPECIES.len()];
    for i in [0, 2, 4, 25] {
        got[i] = true;
    }
    for (i, m) in MAPS.iter().enumerate() {
        for w in m.wild {
            let kind = w.0 as usize;
            let deep = (FIRST_OF_THE_DEEP..FIRST_OF_SOLMARK).contains(&kind) && deeps::under(i);
            assert!(
                kind < N_COMMON || deep || across(i, kind),
                "{} runs wild on {}",
                SPECIES[w.0 as usize].name,
                m.name
            );
            got[w.0 as usize] = true;
        }
        let elsewhere = |kind: usize| skills::lives_in_water(i, kind) || evening::comes_out(i, kind);
        for kind in (N_COMMON..SPECIES.len()).filter(|&kind| elsewhere(kind)) {
            assert!(across(i, kind), "{} is at home on {}", SPECIES[kind].name, m.name);
            got[kind] = true;
        }
        for e in m.all() {
            if let Guardian(kind, ..) = e {
                got[*kind as usize] = true;
            }
        }
    }
    for _ in 0..4 {
        for (i, s) in SPECIES.iter().enumerate() {
            if got[i] {
                if let Some(e) = s.evo {
                    got[e.1 as usize] = true;
                }
                for a in &s.alt {
                    got[a.1 as usize] = true;
                }
            }
        }
    }
    got[24] = true; // the Hush itself
    let missing: Vec<_> = (0..N_COMMON)
        .chain(FIRST_OF_THE_DEEP..SPECIES.len())
        .filter(|&i| !got[i])
        .map(|i| SPECIES[i].name)
        .collect();
    assert!(missing.is_empty(), "{} kin cannot be found: {missing:?}", missing.len());
}

#[cfg(test)]
#[test]
fn treasures_keepers_and_quests_appear_once() {
    use crate::{
        data::{KEEPERS, QUESTS},
        story,
    };
    let (mut items, mut keepers, mut quests, mut flags) = (vec![], vec![], vec![], vec![]);
    for m in MAPS.iter() {
        for e in m.all() {
            match *e {
                Item(i, ..) => {
                    items.push(i);
                    flags.push(item_flag(i));
                }
                Keeper(k, _) => {
                    keepers.push(k);
                    flags.push(k);
                }
                Asker(q, ..) => quests.push(q),
                Guardian(_, _, f) => flags.push(f),
                _ => {}
            }
        }
    }

    // A story keeper may instead be called on from a scene, so not every one stands on a map.
    keepers.retain(|k| *k < KEEPERS.len() || story::duel(*k).is_none());
    for (v, n) in [(&mut items, 50), (&mut keepers, KEEPERS.len()), (&mut quests, QUESTS.len())] {
        v.sort();
        assert_eq!(*v, (0..n).collect::<Vec<_>>());
    }
    let n = flags.len();
    flags.sort();
    flags.dedup();
    assert!(
        n == flags.len() && flags.iter().all(|f| *f < N_FLAGS && !(F_START..=F_ALWAYS).contains(f)),
        "{flags:?}"
    );
}
