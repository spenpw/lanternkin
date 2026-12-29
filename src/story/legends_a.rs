//! The first four legends and the journal's legend pages (docs/STORY.md section 6).
//! Flags 92 to 95, already in use: "befriended". Nooks 72 to 75. Markers on old maps: `v y z`. The save line is
//! `legends`.
//!
//! What a legend needs is one `Legend` in a list. Everything below then works by itself, for every list in `legends()`:
//! the journal page and its clues, standing in the lair, the meeting, the battle, and the bout for someone who has
//! already befriended it. Each puzzle has rules of its own without any drawing (`Shelf`, `Pools`, `Ice`, `Wood`), so
//! tests can search them. Puzzles are never saved: leaving puts everything back, and a save made inside wakes up at the
//! door.
//!
//! To add another (legends_b.rs has five more):
//! - Add it to `LEGENDS` there. `id` is the row in the journal and the place in the save: Dawnhart is 0, flags 92 to 99
//!   are 1 to 8, Wickerlorn is 9 and Stillwick 10. One in the open, without a lair, has `room` and `door` of no use:
//!   see Dawnhart.
//! - Draw the lair with `G` where the legend waits: `('G', '.', waits(&Entity::Guardian(kin, level, flag)))`. It is there
//!   from the start if `seat` is `HOME`. For one that moves, or hides until the puzzle is done, write your own `seat`.
//!   `room` is the part of the map that is a puzzle: whoever loads a save in there is put at `door`.
//! - `Patch::Drop` the old guardian, and change its `G` in tests/old_ground.txt to a dot. Put something flat on the
//!   spot that shows the way (see `TRACE`), and `STONE` in the lair: its hint at the battle comes from `stone` in
//!   legends_b.rs.
//! - Add a `Trick` with the legend's flag. It needs no special case for the bout: there lanterns don't work and cost
//!   nothing, levels rise, and losing is free. `tests/balance.rs` holds every legend to its `target` as soon as it's
//!   listed.
//! - A clue comes from anyone who already stands on a map. Leave `say` empty if their usual words tell it.
use super::trials_isles::{hero, place, tile};
use super::{Feature, Page, Patch, Trick};
use crate::battle::{Action, Battle, Foe, Kin, Outcome, Rng, Step};
use crate::data::*;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::flags::{legends_a::*, nooks::legends_a as nooks};
use crate::game::{Event, Figure, Game, Pad};
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{cloud, P as TILE};
use std::collections::{HashMap, VecDeque};
use std::sync::LazyLock;

pub type At = (i32, i32);
pub(super) fn step(p: At, d: u8) -> At {
    (p.0 + delta(d).0, p.1 + delta(d).1)
}

pub(super) fn within(a: [i32; 4], p: At) -> bool {
    (a[0]..=a[2]).contains(&p.0) && (a[1]..=a[3]).contains(&p.1)
}

// ---------------------------------------------------------------- legends
pub struct Legend {
    /// Its row in the journal, and its number in the save.
    pub id: usize,
    /// Nobody speaks of it before this flag is set.
    pub after: usize,
    pub kin: u16,
    pub level: u8,
    /// Set once it is befriended.
    pub flag: usize,
    pub lair: usize,
    /// The puzzle's part of the lair, and where a save made in there wakes up.
    pub room: [i32; 4],
    pub door: At,
    /// Where it stands at the moment, if it can be seen at all.
    pub seat: fn(&Game) -> Option<At>,
    /// Said as the battle begins.
    pub meets: &'static str,
    /// The story told about it, for the journal.
    pub tale: &'static str,
    pub clues: [Clue; 3],
    /// How often four well-grown kin of its level win, in per cent, without a thought for its trick.
    pub target: (u32, u32),
}

/// Something somebody knows. `say` is added to what they usually say, once; `note` is what the journal keeps.
pub struct Clue {
    pub map: usize,
    pub mark: char,
    pub say: &'static str,
    pub note: &'static str,
}

/// It waits at the lair's `G`.
pub const HOME: fn(&Game) -> Option<At> = |g| MAPS[g.map].find('G');
/// For the entity list of a lair. The map says who lives there, but it is this file that puts them there.
pub const fn waits(who: &'static Entity) -> Entity {
    Entity::If(When::after(&[F_NONE]), '.', who)
}

/// Every legend, in the order of the journal.
pub fn legends() -> impl Iterator<Item = &'static Legend> {
    LEGENDS.iter().chain(super::legends_b::LEGENDS)
}

fn lair(map: usize) -> Option<&'static Legend> {
    legends().find(|l| l.id > 0 && l.lair == map)
}

/// Rows kept in the save.
const ROWS: usize = 12;

static LEGENDS: &[Legend] = &[
    Legend {
        id: 0,
        after: F_BEACON,
        kin: 25,
        level: 25,
        flag: F_END,
        lair: TALLOW,
        room: [0; 4],
        door: (0, 0),
        seat: |_| None,
        meets: "",
        tale: "When folk stopped tending the last lamp, its keeper stayed on in the dark. The dark got in. Then \
            somebody came with a light.",
        clues: [
            Clue { map: SALT, mark: '6', say: "", note: "Saltspire: the Hush was a guardian once." },
            Clue {
                map: MARSH,
                mark: '3',
                say: "",
                note: "A lost lamplighter: it isn't wicked, only very lonely.",
            },
            Clue {
                map: LODGE,
                mark: '2',
                say: "",
                note: "Nana Tallow: it has one place left to hide. Her old post.",
            },
        ],
        target: (0, 100),
    },
    Legend {
        id: 1,
        after: F_BEACON,
        kin: 48,
        level: 24,
        flag: AURORYX,
        lair: FROSTLIGHT,
        room: SHELF,
        door: (9, 13),
        seat: |g| Some(g.story.legends_a.shelf.at),
        meets: "Auroryx lowers its head until its horns touch your lantern. The whole sky leans in to look.",
        tale: "The lights in the winter sky are its hoofprints. They fade by morning, so nobody has ever followed \
            them home.",
        clues: [
            Clue {
                map: FELL,
                mark: 'A',
                say: "There's a cave at the top of the summit path that isn't on my map. Cold light comes out of it. \
                    I didn't go in. I had a sandwich to finish.",
                note: "Bram: cold light comes from a cave at the very top of the fell.",
            },
            Clue {
                map: FELL,
                mark: 'B',
                say: "",
                note: "Una: don't chase it. Just hold up your lantern.",
            },
            Clue {
                map: SHORE,
                mark: '4',
                say: "My kite raced something up on the fell once. Every lap it got quicker. Then I dug my heels in, \
                    and it had nobody to run from.",
                note: "Pim: it gets quicker every lap, until you dig your heels in.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 2,
        after: F_BEACON,
        kin: 49,
        level: 27,
        flag: FATHOMAW,
        lair: LAMPBELOW,
        room: [2, 1, 16, 18],
        door: (9, 20),
        seat: HOME,
        meets: "Two pale eyes open under the water, a long way apart. Something rises, very gently, so as not to \
            splash you.",
        tale: "It swallowed the first lamp ever lit on Tarnholm. It has been trying to give it back ever since, but \
            nobody waits for the end of the sentence.",
        clues: [
            Clue {
                map: VAULT,
                mark: 'B',
                say: "The first lamp lies below us, behind the wall where the drag marks end. So does the one who \
                    swallowed it.",
                note: "Nerith: it lies below the vault, behind the wall. Speak softly.",
            },
            Clue {
                map: VAULT,
                mark: 'A',
                say: "Those old wheels don't empty anything, you know. They only move the water next door. I found \
                    that out in my good trousers.",
                note: "Coll: the wheels only move the water next door.",
            },
            Clue {
                map: GROTTO,
                mark: 'A',
                say: "A drowned lamp isn't broken. It has forgotten how, that's all. Show it another light and it'll \
                    remember.",
                note: "Orla: a drowned lamp remembers when it's shown a light.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 3,
        after: F_BEACON,
        kin: 250,
        level: 32,
        flag: BOREALISK,
        lair: WINTER,
        room: [2, 1, 17, 15],
        door: (17, 19),
        seat: HOME,
        meets: "The snowdrift opens one eye. It has been asleep since before there were calendars, and it isn't sure \
            you're not a dream.",
        tale: "The first winter lay down on Rimeholm for a rest. It meant to leave in spring. It's still having a \
            lie-down.",
        clues: [
            Clue {
                map: RIME,
                mark: 'B',
                say: "The first winter is asleep past the frost flowers, down in the south-west. I've kept the quiet \
                    for it ever since I took the post.",
                note: "Frith: the first winter sleeps past the frost flowers, south-west.",
            },
            Clue {
                map: RIME,
                mark: 'A',
                say: "Ice bends the light, did you know? Turn a slab and the sunbeam turns with it. Whatever it \
                    lands on starts to drip. Mostly my boots.",
                note: "Nils: ice bends sunlight, and what it lands on thaws.",
            },
            Clue {
                map: RIME,
                mark: 'H',
                say: "And if you hear it breathe: in, in, and out on the third. Froze my whole boat. All but the \
                    pot, and that had only just come off the fire.",
                note: "A sailor: it breathes out on the third. A fire just before helps.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 4,
        after: F_BEACON,
        kin: 253,
        level: 34,
        flag: ELDERGROVE,
        lair: WALKWOOD,
        room: [2, 1, 15, 30],
        door: (8, 31),
        seat: HOME,
        meets: "\"Good evening,\" you say. The tree thinks about it. Then, in a voice like a door in an old house, \
            it says it back.",
        tale: "The first tree on the isle got up one evening to see what lay beyond the hill. It liked the look of \
            it, and it's still going.",
        clues: [
            Clue {
                map: CIDER,
                mark: 'B',
                say: "",
                note: "Sorrel: the oldest tree on the isle has eyes. Say good evening.",
            },
            Clue {
                map: CIDER,
                mark: 'A',
                say: "I count my trees every night. Nine. Then I shut my eyes, count again, and one's standing where \
                    there wasn't one. It's always that one that's going somewhere.",
                note: "Bea: shut your eyes. Follow the tree that wasn't there before.",
            },
            Clue {
                map: CIDER,
                mark: 'H',
                say: "That big old tree drinks through its roots and never tires. I've only seen it lift its feet \
                    for a bonfire, or a really good gale.",
                note: "A picker: it drinks and never tires, unless fire or wind lifts its feet.",
            },
        ],
        target: (60, 90),
    },
];

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    /// Which clues have been heard, a bit each, by legend. Saved.
    clues: [u8; ROWS],
    /// Something to add to what somebody is saying.
    aside: Option<&'static str>,
    /// The journal's cursor.
    cur: usize,
    /// The map the player was last on.
    at: usize,
    /// The legend here has gone for now: befriended a moment ago, or beaten in a bout.
    spent: bool,
    /// What a bout must not use up.
    lanterns: Option<[i32; 2]>,
    shelf: Shelf,
    pools: Pools,
    ice: Ice,
    wood: Wood,
}

// ---------------------------------------------------------------- maps
const SHELF: [i32; 4] = [3, 2, 16, 11];
const SHELF_MAP: Map = Map {
    name: "The Frostlight Shelf",
    biome: Biome::Snow,
    tune: Tune::Fell,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "####################",
        "####################",
        "#######......#######",
        "#####..........#####",
        "####.....G......####",
        "####....#.......####",
        "###..............###",
        "###..............###",
        "###........#.....###",
        "####............####",
        "####............####",
        "######........######",
        "#########.##########",
        "####...........#####",
        "####..S........d.f##",
        "#####..........#####",
        "#########.##########",
        "#########1##########",
    ],
    entities: &[
        ('1', '.', Entity::Warp(FELL, 'v', DOWN)),
        ('G', '.', waits(&Entity::Guardian(48, 24, AURORYX))),
        ('S', '.', Entity::Thing(&STONE)),
        ('d', '.', Entity::Nook(nooks::SHELF_ROCK, Snag(CRUMBLE))),
        ('f', '.', Entity::Nook(nooks::SHELF_BOX, Find(&[Prize::Item(GALEHEART, 1), Prize::Item(BRIGHT, 2)]))),
    ],
};

const BELOW_MAP: Map = Map {
    name: "The Lamp Below",
    biome: Biome::Cave,
    tune: Tune::Vault,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%",
        "%%%%~~~~~~~~~~~%%%%",
        "%%%~~~~~~G~~~~~~%%%",
        "%%ooooooooooooooo%%",
        "%%ooooooooooooSoo%%",
        "%%%%q%%%%%%%%%q%%%%",
        "%%qqqqq%ooo%qqqqq%%",
        "%%qqqqq%oooqqqqqq%%",
        "%%qqqqqqoXo%qqqqq%%",
        "%%qqqqq%ooo%qqqqq%%",
        "%%%%q%%%ooo%%%q%%%%",
        "%%ooooo%ooo%ooooY%%",
        "%%ooooo%ooo%ooooo%%",
        "%%%%q%%%ooo%%%q%%%%",
        "%%qqqqq%oWo%qqqqq%%",
        "%%qqqqqqooo%qqqqq%%",
        "%%qqqqq%oooqqqqqq%%",
        "%%qqqqq%ooo%qqqqq%%",
        "%%%%q%%%%%%%%%q%%%%",
        "%%ooooooPoooooooo%%",
        "%%%ooooooooooooo%%%",
        "%%%%%%%%%o%%%%%%%%%",
        "%%%%%%%%%1%%%%%%%%%",
    ],
    entities: &[
        ('1', 'o', Entity::Warp(VAULT, 'v', DOWN)),
        ('G', '~', Entity::If(When::after(&[F_NONE]), '~', &Entity::Guardian(49, 27, FATHOMAW))),
        ('S', 'o', Entity::Thing(&STONE)),
        ('P', 'o', Entity::Thing(&PLAQUE)),
        ('W', 'o', Entity::Thing(&WHEEL)),
        ('X', 'o', Entity::Thing(&WHEEL)),
        ('Y', 'o', Entity::Thing(&WHEEL)),
    ],
};

const WINTER_MAP: Map = Map {
    name: "First Winter's Bed",
    biome: Biome::Snow,
    tune: Tune::Rime,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "####################",
        "#######.....########",
        "######...G...#######",
        "#######....S########",
        "#########.##########",
        "##................##",
        "##........#.......##",
        "##................##",
        "##................##",
        "##................##",
        "############.#######",
        "##................##",
        "##................##",
        "##......#.........##",
        "##................##",
        "####.###############",
        "##................##",
        "##..........P.....##",
        "##................##",
        "##.................1",
        "##................##",
        "####################",
    ],
    entities: &[
        ('1', '.', Entity::Warp(RIME, 'v', RIGHT)),
        ('G', '.', waits(&Entity::Guardian(250, 32, BOREALISK))),
        ('S', '.', Entity::Thing(&STONE)),
        ('P', '.', Entity::Thing(&PLAQUE)),
    ],
};

const WOOD_MAP: Map = Map {
    name: "The Walking Wood",
    biome: Biome::Forest,
    tune: Tune::Whisper,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "TTTTTTTTTTTTTTTTTT",
        "TTTTTT.....TTTTTTT",
        "TTTTT,......TTTTTT",
        "TTTT....G...,TTTTT",
        "TTTTT......STTTTTT",
        "TTTTT##...###TTTTT",
        "TT######.#######TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT........P.....TT",
        "TT..............TT",
        "TT######.#######TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT........P.....TT",
        "TT..............TT",
        "TT######.#######TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT..............TT",
        "TT........P.....TT",
        "TT..............TT",
        "TT######.#######TT",
        "TTT,.......TTTTTTT",
        "1.....Q.....d.fTTT",
        "###......,.#######",
        "##################",
    ],
    entities: &[
        ('1', '.', Entity::Warp(CIDER, 'v', LEFT)),
        ('G', '.', waits(&Entity::Guardian(253, 34, ELDERGROVE))),
        ('S', '.', Entity::Thing(&STONE)),
        ('P', '.', Entity::Thing(&STUMP)),
        (
            'Q',
            '.',
            Entity::Sign(
                "THE WALKING WOOD\n\
                Trees are shy. Have a good look at them. Then sit on the stump, shut your eyes, and give them a \
                moment.\n\
                If somebody new is standing there, that's the one who knows the way. Say good evening.",
            ),
        ),
        ('d', '.', Entity::Nook(nooks::WOOD_HEDGE, Snag(PRUNE))),
        ('f', '.', Entity::Nook(nooks::WOOD_BOX, Find(&[Prize::Item(FERNHEART, 1), Prize::Item(HONEY, 3)]))),
    ],
};

pub static FEATURE: Feature = Feature {
    maps: &[SHELF_MAP, BELOW_MAP, WINTER_MAP, WOOD_MAP],
    patches: &[
        // Where each of them used to stand there is a trace, and the way in is beside it.
        Patch::Drop(FELL, 'G'),
        Patch::Add(FELL, &[(30, 7)], 'y', '.', Entity::Thing(&TRACE)),
        Patch::Add(FELL, &[(30, 6)], 'v', 'V', Entity::Warp(FROSTLIGHT, '1', UP)),
        Patch::Drop(VAULT, 'G'),
        Patch::Add(VAULT, &[(25, 2)], 'y', 'o', Entity::Thing(&TRACE)),
        Patch::Add(VAULT, &[(25, 1)], 'v', 'V', Entity::Warp(LAMPBELOW, '1', UP)),
        Patch::Drop(RIME, 'G'),
        Patch::Add(RIME, &[(9, 20)], 'y', '.', Entity::Thing(&TRACE)),
        Patch::Add(RIME, &[(7, 20)], 'v', '.', Entity::Warp(WINTER, '1', LEFT)),
        Patch::Drop(CIDER, 'G'),
        Patch::Add(CIDER, &[(24, 4)], 'y', '.', Entity::Thing(&TRACE)),
        Patch::Add(CIDER, &[(26, 4)], 'v', '.', Entity::Warp(WALKWOOD, '1', RIGHT)),
    ],
    tricks: &[
        Trick {
            flag: AURORYX,
            speed: |_, s| if s == 1 { 20_000.0 } else { 0.0 },
            after: gallop,
            bond: |b, _, c| match b.notes[PACE] {
                0 => c * 3 / 2,
                3 => c / 2,
                _ => c,
            },
            gauge: |b| Some(("Pace".into(), b.notes[PACE] as f32 / 3.0)),
            ..Trick::PLAIN
        },
        Trick {
            flag: FATHOMAW,
            start: |b| {
                b.say("Fog rolls out of its mouth. Somewhere behind the teeth hangs a lamp, long gone dark.");
                b.set_sky(Weather::Fog);
                b.sides[1].stage[1] = 1;
            },
            after: rekindle,
            bond: |b, _, c| if b.notes[LIT] == 1 { (c * 3).min(95) } else { c * 2 / 3 },
            gauge: |b| Some((if b.notes[LIT] == 1 { "Lamp: awake" } else { "Lamp: asleep" }.into(), -1.0)),
            ..Trick::PLAIN
        },
        Trick {
            flag: BOREALISK,
            after: breath,
            gauge: |b| {
                Some(if b.notes[WARM] == 1 {
                    ("Breath: warm".into(), -1.0)
                } else {
                    ("Breath".into(), (b.turns % 3) as f32 / 2.0)
                })
            },
            ..Trick::PLAIN
        },
        Trick {
            flag: ELDERGROVE,
            after: drink,
            bond: |b, _, c| if b.notes[LIFTED] == 1 { (c * 2).min(95) } else { c },
            gauge: |b| Some((if b.notes[LIFTED] == 1 { "Roots: lifted" } else { "Roots: drinking" }.into(), -1.0)),
            ..Trick::PLAIN
        },
    ],
    pages: &[Page {
        title: "Old legends",
        open: |g| legends().any(|l| known(g, l)),
        draw: draw_page,
        keys: page_keys,
    }],
    loaded: |g| {
        if let Some(l) = lair(g.map) {
            if within(l.room, (g.x, g.y)) {
                (g.x, g.y) = l.door;
                (g.from, g.tail) = (l.door, (l.door.0, l.door.1, UP));
            }
        }
    },
    arrive,
    step: tread,
    tick,
    poke,
    shove,
    blocks,
    ready,
    ended,
    floor: |g, c, t| {
        ground(g, c, t);
        stand(g, c, t, false);
    },
    stand: |g, figures| match g.map {
        RIME => figures.push(way_in((7, 20), true)),
        CIDER => figures.push(way_in((26, 4), false)),
        _ => {}
    },
    paint: |g, c, t| {
        stand(g, c, t, true);
        above(g, c, t);
    },
    save: |g| {
        let c = &g.story.legends_a.clues;
        if c.iter().all(|c| *c == 0) {
            String::new()
        } else {
            format!("legends {}\n", c.map(|c| c.to_string()).join(" "))
        }
    },
    load: |g, k, n| {
        if k == "legends" {
            for (c, v) in g.story.legends_a.clues.iter_mut().zip(n) {
                *c = (*v & 7) as u8;
            }
        }
    },
    ..Feature::PLAIN
};

// ---------------------------------------------------------------- clues and pages
fn known(g: &Game, l: &Legend) -> bool {
    g.flags[l.flag] || g.story.legends_a.clues[l.id] != 0
}

fn heard(g: &Game, l: &Legend, i: usize) -> bool {
    g.flags[l.flag] || g.story.legends_a.clues[l.id] >> i & 1 == 1
}

/// Whoever stands here may know something about a legend. They say it after their usual words, and the journal keeps
/// it.
fn ask_around(g: &mut Game, x: i32, y: i32) {
    // Rivals have other things on their mind until they're beaten, or when they want a rematch.
    let free = match g.here(g.map, x, y) {
        Some(Entity::Npc(..)) => true,
        Some(Entity::Keeper(k, _)) => g.flags[*k] && !g.relit(*k),
        _ => false,
    };
    if !free {
        return;
    }
    let mark = g.this_map().raw(x, y);
    for l in legends().filter(|l| g.flags[l.after]) {
        for (i, c) in l.clues.iter().enumerate() {
            if (c.map, c.mark) == (g.map, mark) && !heard(g, l, i) {
                g.story.legends_a.clues[l.id] |= 1 << i;
                g.story.legends_a.aside = Some(c.say);
                return;
            }
        }
    }
}

fn page_keys(g: &mut Game, pad: &Pad) {
    let n = legends().count();
    let c = &mut g.story.legends_a.cur;
    let was = *c;
    if pad.hit(Pad::DOWN) {
        *c = (*c + 1) % n;
    }
    if pad.hit(Pad::UP) {
        *c = (*c + n - 1) % n;
    }
    if was != *c {
        g.synth.sfx(Sfx::Blip);
    }
}

fn draw_page(g: &Game, c: &mut Canvas, t: i32) {
    let cur = g.story.legends_a.cur;
    let n = legends().count() as i32;
    c.panel(8, 24, 100, (n * 17 + 14).max(210));
    for (i, l) in legends().enumerate() {
        let y = 32 + i as i32 * 17;
        if i == cur {
            c.select(12, y - 3, 92, 17);
        }
        c.text(
            18,
            y,
            if known(g, l) { SPECIES[l.kin as usize].name } else { "- - -" },
            if g.flags[l.flag] {
                AMBER
            } else if known(g, l) {
                CREAM
            } else {
                0x7a6f98
            },
        );
    }
    c.panel(112, 24, 200, 210);
    let Some(l) = legends().nth(cur) else { return };
    if !known(g, l) {
        c.text_big(212, 88, "?", 4, DIM);
        for (i, s) in wrap("Somebody out there knows this story. Ask around.", 170).iter().enumerate() {
            c.text(124, 160 + i as i32 * 14, s, DIM);
        }
        return;
    }
    let friend = g.flags[l.flag];
    let s = &SPECIES[l.kin as usize];
    let art = kin::art::sprite(l.kin as usize, 56);
    c.ellipse(148, 82, 24, 4, INK, 0.4);
    // Nobody knows quite what it looks like until it has been met.
    let bob = (t / 30) % 2;
    if friend || g.seen[l.kin as usize] {
        c.blit(&art, 120, 29 - bob, false);
    } else {
        c.blit_fx(&art, 120, 29 - bob, false, 0x3a3060, 0.94, 56);
    }
    c.text(186, 34, s.name, AMBER);
    let been = g.been[l.lair];
    for (i, w) in wrap(
        &if been || friend {
            MAPS[l.lair].name.to_string()
        } else {
            "Nobody knows where it lives.".into()
        },
        118,
    )
    .iter()
    .take(2)
    .enumerate()
    {
        c.text(186, 50 + i as i32 * 13, w, DIM);
    }
    if friend {
        c.text(186, 76, "Befriended", 0x9ff0b0);
    }
    let mut y = 92;
    for w in wrap(l.tale, 184) {
        c.text(120, y, &w, CREAM);
        y += 12;
    }
    y += 4;
    for (i, k) in l.clues.iter().enumerate() {
        c.ellipse(123, y + 5, 3, 3, if heard(g, l, i) { 0xffc14d } else { 0x4a3f70 }, 1.0);
        if heard(g, l, i) {
            for w in wrap(k.note, 176) {
                c.text(131, y, &w, 0xf0d9a8);
                y += 12;
            }
        } else {
            c.text(131, y, "- - -", 0x7a6f98);
            y += 12;
        }
        y += 2;
    }
}

// ---------------------------------------------------------------- the meeting
/// Whether the legend can be seen in its lair just now, and where.
pub fn seat(g: &Game) -> Option<At> {
    lair(g.map).filter(|_| !g.story.legends_a.spent).and_then(|l| (l.seat)(g))
}

/// Its battle, or for someone it already travels with, a bout with the light it left here.
fn meet(g: &mut Game, l: &Legend) {
    if !g.party.iter().any(|k| k.alive()) {
        return g.say("Your kin are worn out. This deserves better than that. Come back when they've rested.");
    }
    let name = SPECIES[l.kin as usize].name;
    let bout = g.flags[l.flag];
    let mut team = [(l.kin, l.level)];
    if bout {
        super::late(&mut team, g.party.iter().map(|k| k.level));
    }
    let mut k = Kin::wild(l.kin, team[0].1, &mut g.rng);
    if bout {
        k.gild = false;
    }
    for v in &mut k.gift {
        *v = (*v).max(9);
    }
    k.hp = k.max_hp();
    let fight = Event::Fight(Foe::Rare(l.flag), vec![k]);
    if bout {
        g.events.push_back(Event::Ask(
            format!(
                "{name} travels the island now, but it left a little of its light behind to mind the place. The \
                light bows to you.\n\
                A friendly bout?"
            ),
            vec![fight],
        ));
    } else {
        g.say(l.meets);
        g.events.push_back(fight);
    }
}

fn ready(g: &mut Game, battle: &mut Battle) {
    g.story.legends_a.lanterns = None;
    if let Foe::Rare(f) = battle.foe {
        if g.flags[f] && lair(g.map).is_some_and(|l| l.flag == f) {
            battle.warmth = 0;
            g.story.legends_a.lanterns = Some([g.bag[LANTERN], g.bag[BRIGHT]]);
        }
    }
}

fn ended(g: &mut Game, battle: &Battle) -> bool {
    let Some(l) = lair(g.map).filter(|l| battle.foe == Foe::Rare(l.flag)) else {
        return false;
    };
    let name = SPECIES[l.kin as usize].name;
    let Some(kept) = g.story.legends_a.lanterns.take() else {
        let caught = battle.over == Some(Outcome::Caught);
        // Stillwick has no seat, and leaves nothing behind.
        if caught && (l.seat)(g).is_some() {
            g.say(&format!(
                "{name} leaves a little of its light behind, to mind the place.\n\
                It's paler than {name} is, and it will be here if you ever come back for a friendly bout."
            ));
        }
        g.story.legends_a.spent = caught;
        return false;
    };
    (g.bag[LANTERN], g.bag[BRIGHT]) = (kept[0], kept[1]);
    match battle.over {
        Some(Outcome::Won) => {
            g.story.legends_a.spent = true;
            let mut got = [0; 4];
            for t in SPECIES[l.kin as usize].types() {
                got[mat_of(t)] += 2;
            }
            for (m, n) in g.mats.iter_mut().zip(got) {
                *m = (*m + n).min(999);
            }
            let list: Vec<String> =
                (0..4).filter(|i| got[*i] > 0).map(|i| format!("{} {}s", got[i], MATS[i])).collect();
            g.synth.sfx(Sfx::Level);
            g.say(&format!(
                "The light of {name} bows, folds itself up small, and goes out like a candle at bedtime. It'll be \
                back the next time you are.\n\
                Where it stood, you find {}.",
                list.join(" and ")
            ));
        }
        Some(Outcome::Lost) => {
            for k in &mut g.party {
                k.heal_full();
            }
            g.say(&format!(
                "The light of {name} stops at once, and breathes on each of your kin in turn. Everyone is up again, \
                and nobody's any the poorer."
            ));
        }
        _ => {}
    }
    true
}

// ---------------------------------------------------------------- tricks
// Places in `Battle::notes`.
const PACE: usize = 0;
const LIT: usize = 0;
const WARM: usize = 0;
const LIFTED: usize = 0;
/// Whether the player's move this turn was of one of these types.
fn moved(battle: &Battle, of: &[Ty]) -> bool {
    battle.used[0].is_some_and(|m| of.contains(&MOVES[m as usize].ty))
}

fn both_up(battle: &Battle) -> bool {
    battle.kin(0).alive() && battle.kin(1).alive()
}

/// Auroryx is always first, and quicker each turn. Bracing gives it nobody to race.
fn gallop(battle: &mut Battle, _: &mut Rng) {
    if !both_up(battle) {
        return;
    }
    if matches!(battle.acts[0], Some(Action::Brace)) {
        if battle.notes[PACE] > 0 {
            battle.say("You stand your ground. With nobody to race, Auroryx slows to a walk.");
        }
        battle.notes[PACE] = 0;
        (battle.sides[1].stage[0], battle.sides[1].stage[2]) = (0, 0);
        return;
    }
    battle.notes[PACE] = (battle.notes[PACE] + 1).min(3);
    // The quicker it goes, the harder it lands.
    (battle.sides[1].stage[0], battle.sides[1].stage[2]) = (battle.notes[PACE] - 1, battle.notes[PACE]);
    match battle.notes[PACE] {
        1 => battle.say("Auroryx breaks into a run."),
        2 => battle.say("Auroryx runs faster still. It's only a streak of light!"),
        _ => {
            battle.say("Auroryx laps you, and catches you on the way past!");
            battle.steps.push(Step::Strike(1, 0, Ty::Glow));
            let d = battle.kin(0).max_hp() / 4;
            battle.hurt(0, d);
        }
    }
}

/// Any Glow move wakes the lamp in Fathomaw.
fn rekindle(battle: &mut Battle, _: &mut Rng) {
    if battle.notes[LIT] == 1 || !battle.kin(1).alive() || !moved(battle, &[Ty::Glow]) {
        return;
    }
    battle.notes[LIT] = 1;
    battle.steps.push(Step::Aura(1, 0xffe08a));
    battle.say("Deep inside Fathomaw, the drowned lamp flickers. It remembers!");
    battle.set_sky(Weather::Clear);
    battle.sides[1].stage[1] = -1;
    battle.say("The fog melts away. Fathomaw lets down its guard and holds quite still, listening to the light.");
}

/// Borealisk breathes in, and in, and out.
fn breath(battle: &mut Battle, _: &mut Rng) {
    if !battle.kin(1).alive() {
        return;
    }
    match battle.turns % 3 {
        1 => {
            battle.notes[WARM] = 0;
            battle.say("Borealisk draws a long, slow breath.");
        }
        2 if moved(battle, &[Ty::Ember]) => {
            battle.notes[WARM] = 1;
            battle.steps.push(Step::Aura(1, 0xff9a5a));
            battle.say("The warmth tickles its nose. Borealisk forgets what it was about to do.");
        }
        2 => battle.say("Borealisk holds its breath. Frost creeps up the glass of your lantern."),
        _ if battle.notes[WARM] == 1 => {
            battle.notes[WARM] = 0;
            battle.say("Borealisk breathes out. It's only a puff of mist, and it looks rather pleased with it.");
        }
        _ => {
            battle.say("Borealisk breathes out. The first winter rolls over all your kin!");
            battle.steps.push(Step::Aura(0, 0xb8e8ff));
            let at = battle.sides[0].at;
            for (i, k) in battle.mine.iter_mut().enumerate() {
                if i != at && k.alive() {
                    k.hp = (k.hp - k.max_hp() / 10).max(1);
                }
            }
            if battle.kin(0).alive() {
                let d = battle.kin(0).max_hp() / 5;
                battle.hurt(0, d);
                battle.afflict(0, Status::Chill, false);
            }
        }
    }
}

/// Eldergrove drinks from the ground each turn, unless flame or wind has just lifted its roots.
fn drink(battle: &mut Battle, _: &mut Rng) {
    if !battle.kin(1).alive() {
        return;
    }
    battle.notes[LIFTED] = (moved(battle, &[Ty::Ember, Ty::Gale]) && battle.took[1] > 0) as i32;
    if battle.notes[LIFTED] == 1 {
        return battle.say("Eldergrove lifts its roots out of the way. It can't drink like that.");
    }
    let (hp, max) = (battle.kin(1).hp, battle.kin(1).max_hp());
    if hp < max {
        battle.mend(1, max / 9);
        battle.say("Eldergrove drinks from the ground, and mends.");
    }
}

// ---------------------------------------------------------------- the Frostlight Shelf
/// Flat stones, and what is carved on them. It only comes to someone who waits on the first.
const STONES: [(At, &str); 3] = [
    ((13, 5), "a lantern, held up high"),
    ((9, 9), "someone running"),
    ((5, 7), "a net, with nothing in it"),
];

/// Frames of standing still before it sets off, and between its steps.
const PATIENCE: i32 = 80;
const AMBLE: i32 = 26;
const HOP: i32 = 15;
#[derive(Clone, PartialEq, Debug)]
struct Shelf {
    at: At,
    from: At,
    hop: i32,
    left: bool,
    /// Frames the player has stood still on a stone, and whether it has come all the way.
    still: i32,
    near: bool,
    prints: Vec<At>,
}

impl Default for Shelf {
    fn default() -> Shelf {
        Shelf {
            at: (9, 4),
            from: (9, 4),
            hop: 0,
            left: false,
            still: 0,
            near: false,
            prints: vec![],
        }
    }
}

fn snow(p: At) -> bool {
    within(SHELF, p) && !solid(SHELF_MAP.tile(p.0, p.1))
}

fn far(a: At, b: At) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// How many steps every spot on the shelf is from this one, going round `wall`.
fn steps_from(p: At, wall: At) -> HashMap<At, i32> {
    let (mut seen, mut q) = (HashMap::from([(p, 0)]), VecDeque::from([p]));
    while let Some(a) = q.pop_front() {
        for d in 0..4 {
            let n = step(a, d);
            if snow(n) && n != wall && !seen.contains_key(&n) {
                seen.insert(n, seen[&a] + 1);
                q.push_back(n);
            }
        }
    }
    seen
}

impl Shelf {
    pub fn go(&mut self, to: At) {
        if to.0 != self.at.0 {
            self.left = to.0 < self.at.0;
        }
        self.prints.push(self.at);
        if self.prints.len() > 12 {
            self.prints.remove(0);
        }
        (self.from, self.at, self.hop) = (self.at, to, HOP);
    }

    /// Somebody moved, so it moves: up to three steps, to wherever is best away from them.
    fn run(&mut self, me: At, rng: &mut Rng) {
        (self.still, self.near) = (0, false);
        let reach = steps_from(self.at, me);
        let mut best = (i32::MIN, self.at);
        // In the same order every time, so that a game can be played back.
        for y in SHELF[1]..=SHELF[3] {
            for x in SHELF[0]..=SHELF[2] {
                let p = (x, y);
                // Never in the only way out.
                if p == (9, 11) || reach.get(&p).is_none_or(|n| *n > 3 || *n == 0) {
                    continue;
                }
                let v = far(p, me).min(8) * 4 + rng.below(7) as i32;
                if v > best.0 {
                    best = (v, p);
                }
            }
        }
        self.go(best.1);
    }

    /// One step towards somebody who is standing still.
    fn come(&mut self, me: At) {
        let way = steps_from(me, (0, 0));
        if let Some(p) =
            (0..4).map(|d| step(self.at, d)).filter(|p| *p != me && way.contains_key(p)).min_by_key(|p| way[p])
        {
            self.go(p);
        }
        self.near = far(self.at, me) == 1;
    }
}

// ---------------------------------------------------------------- the Lamp Below
/// Four basins: the floor of each, the gaps that have steps down to the floor, and the line of planks that floats up
/// when it is full, from the first gap to the last. Dry, all of the floor can be walked on. Full, only the planks.
struct Basin {
    area: [i32; 4],
    steps: &'static [At],
    planks: &'static [At],
}

const BASINS: [Basin; 4] = [
    Basin {
        area: [2, 14, 6, 17],
        steps: &[(4, 13), (4, 18), (7, 15)],
        planks: &[(4, 18), (4, 17), (4, 16), (4, 15), (5, 15), (6, 15), (7, 15)],
    },
    Basin {
        area: [12, 14, 16, 17],
        steps: &[(14, 18), (11, 16)],
        planks: &[(14, 18), (14, 17), (14, 16), (14, 15), (14, 14), (14, 13)],
    },
    Basin {
        area: [2, 6, 6, 9],
        steps: &[(4, 5), (4, 10)],
        planks: &[(7, 8), (6, 8), (5, 8), (4, 8), (4, 9), (4, 10)],
    },
    Basin {
        area: [12, 6, 16, 9],
        steps: &[(14, 10), (11, 7)],
        planks: &[(14, 10), (14, 9), (14, 8), (14, 7), (14, 6), (14, 5)],
    },
];

/// Where each wheel stands, and the two basins its pipe joins.
const WHEELS: [(At, [usize; 2]); 3] = [((9, 14), [0, 2]), ((9, 8), [2, 3]), ((16, 11), [1, 2])];
const GEMS: [u32; 4] = [0xe8605a, 0xf4c43a, 0x6fd08a, 0xb890f0];
const RISE: i32 = 48;
#[derive(Clone, PartialEq, Debug)]
struct Pools {
    full: [bool; 4],
    ease: [i32; 4],
    turn: [i32; 3],
}

impl Default for Pools {
    fn default() -> Pools {
        let full = [false, false, true, true];
        Pools { full, ease: full.map(|f| if f { RISE } else { 0 }), turn: [0; 3] }
    }
}

impl Pools {
    /// Which basin a tile belongs to, gaps included.
    fn basin(p: At) -> Option<usize> {
        BASINS.iter().position(|b| within(b.area, p) || b.steps.contains(&p) || b.planks.contains(&p))
    }

    fn shut(&self, p: At) -> bool {
        Self::basin(p).is_some_and(|i| {
            let b = &BASINS[i];
            if self.full[i] {
                !b.planks.contains(&p)
            } else {
                !within(b.area, p) && !b.steps.contains(&p)
            }
        })
    }

    /// Moves the water from one end of the pipe to the other. False if both ends are the same.
    fn turn(&mut self, w: usize) -> bool {
        let [a, b] = WHEELS[w].1;
        if self.full[a] == self.full[b] {
            return false;
        }
        self.full.swap(a, b);
        true
    }
}

// ---------------------------------------------------------------- First Winter's Bed
/// The sun comes in here, heading right.
const SUN: At = (1, 18);
/// Slabs of clear ice: where, and whether they lean like '/' on arrival.
const SLABS: [(At, bool); 8] = [
    ((4, 18), false),
    ((4, 12), true),
    ((12, 12), false),
    ((12, 6), false),
    ((15, 6), true),
    ((15, 8), true),
    ((9, 8), true),
    ((4, 8), false),
];

/// Blocks of old ice that shut the way, from the door inwards.
const BLOCKS: [At; 3] = [(4, 15), (12, 10), (9, 4)];
const THAW: i32 = 70;
#[derive(Clone, PartialEq, Debug)]
struct Ice {
    lean: [bool; 8],
    swing: [i32; 8],
    melt: [i32; 3],
}

impl Default for Ice {
    fn default() -> Ice {
        let lean = SLABS.map(|s| s.1);
        Ice { lean, swing: lean.map(|l| l as i32 * 8), melt: [0; 3] }
    }
}

impl Ice {
    fn stands(&self, i: usize) -> bool {
        self.melt[i] < THAW
    }

    fn solid(&self, p: At) -> bool {
        SLABS.iter().any(|s| s.0 == p) || BLOCKS.iter().position(|b| *b == p).is_some_and(|i| self.stands(i))
    }

    /// The corners of the sunbeam, and the block it ends on, if it does.
    fn beam(&self) -> (Vec<At>, Option<usize>) {
        let (mut way, mut p, mut d) = (vec![SUN], SUN, RIGHT);
        for _ in 0..200 {
            p = step(p, d);
            if let Some(i) = SLABS.iter().position(|s| s.0 == p) {
                way.push(p);
                d = if self.lean[i] { [RIGHT, LEFT, DOWN, UP] } else { [LEFT, RIGHT, UP, DOWN] }[d as usize];
            } else if let Some(i) = BLOCKS.iter().position(|b| *b == p).filter(|i| self.stands(*i)) {
                way.push(p);
                return (way, Some(i));
            } else if solid(WINTER_MAP.tile(p.0, p.1)) || matches!(WINTER_MAP.ent(p.0, p.1), Some(Entity::Thing(_))) {
                way.push(p);
                break;
            }
        }
        (way, None)
    }
}

// ---------------------------------------------------------------- the Walking Wood
/// From the door inwards: the top row of each glade, how many trees stand in it, and the gap in the wall beyond.
const GLADES: [(i32, usize); 3] = [(23, 4), (15, 6), (7, 8)];
const LANE: i32 = 8;
/// Where trees like to stand, from the glade's top left corner. Never in the lane, and never so that they'd wall
/// anything in.
const SPOTS: [At; 13] = [
    (1, 1),
    (4, 1),
    (9, 1),
    (12, 1),
    (1, 3),
    (4, 3),
    (8, 3),
    (10, 3),
    (12, 3),
    (1, 5),
    (4, 5),
    (10, 5),
    (12, 5),
];

/// Wrong guesses before the ground around the newcomer looks dug up.
const HELP: i32 = 3;
const NAP: i32 = 96;
const STROLL: i32 = 90;
#[derive(Clone, Default, PartialEq, Debug)]
struct Wood {
    /// Glades behind the player.
    open: usize,
    trees: [Vec<At>; 3],
    /// The one that wasn't there before.
    new: [Option<At>; 3],
    /// Frames until the player's eyes open again.
    nap: i32,
    wrong: i32,
    /// A tree on its way: from where, and for how many frames yet.
    walk: Option<(At, i32)>,
}

fn glade(p: At) -> Option<usize> {
    GLADES.iter().position(|g| within([2, g.0, 15, g.0 + 6], p))
}

fn gap(i: usize) -> At {
    (LANE, GLADES[i].0 - 1)
}

fn spot(i: usize, n: usize) -> At {
    (2 + SPOTS[n].0, GLADES[i].0 + SPOTS[n].1)
}

impl Wood {
    fn grow(rng: &mut Rng) -> Wood {
        let mut w = Wood::default();
        for i in 0..3 {
            while w.trees[i].len() < GLADES[i].1 {
                let p = spot(i, rng.below(SPOTS.len() as u32) as usize);
                if !w.trees[i].contains(&p) {
                    w.trees[i].push(p);
                }
            }
        }
        w
    }

    /// While nobody looks, one tree moves to where none stood.
    fn shuffle(&mut self, i: usize, rng: &mut Rng) {
        let free: Vec<At> = (0..SPOTS.len()).map(|n| spot(i, n)).filter(|p| !self.trees[i].contains(p)).collect();
        let to = free[rng.below(free.len() as u32) as usize];
        // Not the one that has just moved, or its old place would give it away for nothing.
        let from = loop {
            let n = rng.below(self.trees[i].len() as u32) as usize;
            if Some(self.trees[i][n]) != self.new[i] {
                break n;
            }
        };
        self.trees[i][from] = to;
        self.new[i] = Some(to);
    }

    /// Says good evening to a tree. True if it was the right one, which then leads the way.
    fn greet(&mut self, i: usize, p: At) -> bool {
        if self.new[i] != Some(p) {
            self.new[i] = None;
            self.wrong += 1;
            return false;
        }
        self.trees[i].retain(|t| *t != p);
        (self.open, self.new[i], self.walk, self.wrong) = (i + 1, None, Some((p, STROLL)), 0);
        true
    }

    fn solid(&self, p: At) -> bool {
        self.trees.iter().any(|t| t.contains(&p)) || (self.open..3).any(|i| gap(i) == p)
    }
}

// ---------------------------------------------------------------- how it all meets the game
fn arrive(g: &mut Game) {
    let s = &mut g.story.legends_a;
    (s.at, s.spent, s.aside) = (g.map, false, None);
    match g.map {
        FROSTLIGHT => s.shelf = Shelf::default(),
        LAMPBELOW => s.pools = Pools::default(),
        WINTER => s.ice = Ice::default(),
        WALKWOOD => s.wood = Wood::grow(&mut g.rng),
        _ => {}
    }
}

fn tread(g: &mut Game) -> bool {
    if g.map != FROSTLIGHT {
        return false;
    }
    let me = (g.x, g.y);
    if g.story.legends_a.spent || !within(SHELF, me) {
        return false;
    }
    g.story.legends_a.shelf.run(me, &mut g.rng);
    if let Some(s) = STONES.iter().find(|s| s.0 == me) {
        g.toast = (150, format!("Carved here: {}", s.1));
    }
    false
}

fn tick(g: &mut Game) {
    if let Some(s) = g.story.legends_a.aside.take() {
        if !s.is_empty() {
            g.say(s);
        }
        g.synth.sfx(Sfx::Chime);
        g.toast = (170, "The journal has a new clue".into());
    }
    match g.map {
        FROSTLIGHT => {
            let (me, idle, spent) = ((g.x, g.y), g.idle(), g.story.legends_a.spent);
            let s = &mut g.story.legends_a.shelf;
            s.hop = (s.hop - 1).max(0);
            if !idle || spent || s.near || !STONES.iter().any(|t| t.0 == me) {
                return;
            }
            s.still += 1;
            if me != STONES[0].0 {
                if s.still == PATIENCE * 2 {
                    g.toast = (150, "It watches you, and stays where it is.".into());
                }
                return;
            }
            if s.still < PATIENCE || (s.still - PATIENCE) % AMBLE != 0 {
                return;
            }
            s.come(me);
            if s.near {
                g.dir = (0..4).find(|d| step(me, *d) == s.at).unwrap_or(g.dir);
                g.synth.sfx(Sfx::Chime);
                g.events.push_back(Event::Wait(HOP + 4));
                g.say("Something warm breathes on the glass of your lantern.");
            } else {
                g.synth.sfx(Sfx::Ting);
            }
        }
        LAMPBELOW => {
            let s = &mut g.story.legends_a.pools;
            for i in 0..4 {
                let to = if s.full[i] { RISE } else { 0 };
                s.ease[i] += (to - s.ease[i]).signum();
            }
            for t in &mut s.turn {
                *t = (*t - 1).max(0);
            }
        }
        WINTER => {
            let s = &mut g.story.legends_a.ice;
            for i in 0..SLABS.len() {
                s.swing[i] += (s.lean[i] as i32 * 8 - s.swing[i]).signum();
            }
            let on = s.beam().1;
            for i in 0..3 {
                if s.stands(i) {
                    s.melt[i] = if on == Some(i) { s.melt[i] + 1 } else { (s.melt[i] - 1).max(0) };
                    if !s.stands(i) {
                        g.synth.sfx(Sfx::Solve);
                        g.toast = (150, "The ice lets go!".into());
                    }
                }
            }
        }
        WALKWOOD => {
            let i = glade((g.x, g.y));
            let s = &mut g.story.legends_a.wood;
            if let Some((p, n)) = s.walk {
                s.walk = (n > 1).then_some((p, n - 1));
            }
            if s.nap == 0 {
                return;
            }
            s.nap -= 1;
            if s.nap == NAP / 2 {
                if let Some(i) = i {
                    s.shuffle(i, &mut g.rng);
                    g.synth.sfx(Sfx::Puff);
                }
            }
        }
        _ => {}
    }
}

fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    ask_around(g, x, y);
    let Some(l) = lair(g.map) else { return false };
    let at = (x, y);
    if seat(g) == Some(at) {
        if g.map == FROSTLIGHT && !g.story.legends_a.shelf.near {
            bolt(g);
        } else {
            meet(g, l);
        }
        return true;
    }
    match g.map {
        FROSTLIGHT => {
            if let Some(s) = STONES.iter().find(|s| s.0 == at) {
                g.say(&format!("A flat stone, worn smooth by somebody's boots. Carved into it is {}.", s.1));
                return true;
            }
        }
        LAMPBELOW => {
            if let Some(i) = Pools::basin(at) {
                if g.story.legends_a.pools.full[i] {
                    g.say(
                        "Deep, dark water. It smells of old brass. No kin will swim where there's a pipe that might \
                        change its mind.",
                    );
                    return true;
                }
            }
        }
        WINTER => {
            if let Some(i) = SLABS.iter().position(|s| s.0 == at) {
                g.story.legends_a.ice.lean[i] ^= true;
                g.synth.sfx(Sfx::Turn);
                return true;
            }
            if let Some(i) = BLOCKS.iter().position(|b| *b == at) {
                if g.story.legends_a.ice.stands(i) {
                    g.say(
                        "Old blue ice, as thick as a door. It has been frozen so long that it has forgotten being \
                        anything else. A little sun might remind it.",
                    );
                    return true;
                }
            }
        }
        WALKWOOD => {
            let s = &mut g.story.legends_a.wood;
            if (s.open..3).any(|i| gap(i) == at) {
                g.say(
                    "A tree stands squarely in the gap. It isn't being rude. It just needs to be asked by somebody \
                    it knows.",
                );
                return true;
            }
            let Some(i) = glade(at).filter(|i| s.trees[*i].contains(&at)) else {
                return false;
            };
            if s.new[i].is_none() {
                g.say("Just a tree, as far as you can tell. It seems to be waiting for you to look away.");
                return true;
            }
            if s.greet(i, at) {
                g.synth.sfx(Sfx::Solve);
                g.say(
                    "\"Good evening,\" you say.\n\
                    The tree creaks. It picks up one root, then another, and ambles off up the path. The one in the \
                    gap steps aside to let it by.",
                );
            } else {
                g.synth.sfx(Sfx::Bump);
                g.say(
                    "\"Good evening,\" you say. It's just a tree, and it has stood here all along. It's very \
                    touched, though.\n\
                    Better take another good look round, and shut your eyes again.",
                );
            }
            return true;
        }
        _ => {}
    }
    false
}

/// Auroryx is off before anyone gets near.
fn bolt(g: &mut Game) {
    let me = (g.x, g.y);
    g.story.legends_a.shelf.run(me, &mut g.rng);
    g.synth.sfx(Sfx::Puff);
}

fn shove(g: &mut Game, x: i32, y: i32, _: u8) -> Option<bool> {
    if g.map != FROSTLIGHT || seat(g) != Some((x, y)) || g.story.legends_a.shelf.near {
        return None;
    }
    bolt(g);
    Some(false)
}

fn blocks(g: &Game, x: i32, y: i32) -> bool {
    let (s, at) = (&g.story.legends_a, (x, y));
    seat(g) == Some(at)
        || match g.map {
            LAMPBELOW => s.pools.shut(at),
            WINTER => s.ice.solid(at),
            WALKWOOD => s.wood.solid(at),
            _ => false,
        }
}

// ---------------------------------------------------------------- pictures
/// What is left on the spot where each of the four used to stand. It lies flat, and points to the way in.
pub static TRACE: Thing = Thing {
    solid: false,
    draw: |g, c, _, t| match g.map {
        FELL => {
            for (i, (x, y)) in [(4, 26), (18, 17), (8, 7), (17, -4)].into_iter().enumerate() {
                hoof(c, x, y, 0.55 + 0.35 * ((t - i as i32 * 14) as f32 * 0.07).sin());
            }
        }
        VAULT => {
            for (x, w) in [(1, 7), (12, 9), (25, 6)] {
                for y in -4..30 {
                    let o = (cloud(x * 9, y + 60, 9) * 5.0) as i32;
                    c.fine(x + o, y, w, 1, 0x5f5678);
                    c.fine(x + o, y, 1, 1, 0x4a4260);
                    c.fine(x + o + w, y, 1, 1, 0xa498bc);
                }
            }
        }
        RIME => {
            for (i, (x, y)) in [(24, 20), (12, 26), (13, 11), (0, 18), (-12, 12), (-10, 24)].into_iter().enumerate() {
                frost(c, x, y, 5 + i as i32 % 2);
            }
        }
        _ => {
            c.ellipse(8, 9, 7, 5, 0x4a3428, 1.0);
            c.ellipse(8, 8, 6, 4, 0x6a4c36, 1.0);
            c.ellipse(8, 9, 4, 3, 0x2f2020, 1.0);
            for (i, x) in [36, 47, 58].into_iter().enumerate() {
                let y = if i % 2 == 0 { 8 } else { 19 };
                for k in 0..3 {
                    c.rounded(x, y - 3 + k * 4, 9, 3, 1, 0x5a4030);
                }
            }
        }
    },
    act: |g, _| {
        g.say(match g.map {
            FELL => {
                "Small round hoofprints, glowing in the grass like coals. They go straight up to the cliff, and in."
            }
            VAULT => {
                "Three deep grooves in the stone. Something enormous has been backing carefully in and out of the wall."
            }
            RIME => {
                "Frost flowers, open in broad daylight. Every last one of them is facing west, towards an arch of \
                ice in the pines."
            }
            _ => {
                "A hole where a very old tree stood, and beside it, deep prints. Unless you're much mistaken, they \
                were made by roots.\n\
                They stroll off to the east, under an arch of trunks."
            }
        })
    },
};

/// A leaning stone with a hint on it, for the lairs. The words go by the map.
pub static STONE: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| {
        c.ellipse(8, 13, 8, 3, INK, 0.3);
        c.blit(&art().stone, -4, -10, false);
        c.ellipse(8, 3, 6, 7, 0x9ff0e0, 0.10 + 0.07 * (t as f32 * 0.05).sin());
    },
    act: |g, _| {
        g.say(match g.map {
            FROSTLIGHT => {
                "Old letters, with ice in them:\n\
                'IT RUNS BECAUSE YOU DO. EACH LAP IS QUICKER THAN THE LAST. BRACE YOURSELF AND STAND, AND IT HAS \
                NOBODY TO RACE.'"
            }
            LAMPBELOW => {
                "The letters have been polished by something large going past:\n\
                'IT CARRIES OUR FIRST LAMP IN THE DARK. SHOW IT A GLOW, AND THE LAMP WILL WAKE. THEN ASK IT \
                ANYTHING.'"
            }
            WINTER => {
                "Frost has filled the letters in, so they're easy to read:\n\
                'IN. IN. OUT. THE THIRD BREATH IS WINTER. A LITTLE EMBER ON THE SECOND, AND IT FORGETS.'"
            }
            WALKWOOD => {
                "Moss has grown into the shape of letters:\n\
                'IT DRINKS WITH EVERY BREATH AND IS NEVER TIRED. ONLY FLAME AND WIND MAKE IT LIFT ITS ROOTS, AND \
                THEN IT LISTENS.'"
            }
            _ => super::legends_b::stone(g.map),
        })
    },
};

static PLAQUE: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.ellipse(8, 13, 8, 3, INK, 0.3);
        c.blit(&art().stone, -4, -10, false);
    },
    act: |g, _| {
        g.say(if g.map == LAMPBELOW {
            "THE FIRST LAMP. PLEASE WIPE YOUR FEET.\n\
            Each wheel lets the water out of one basin and into another. The gems above it say which two.\n\
            An empty basin can be crossed by its steps. In a full one, the planks float up. Walk on those."
        } else {
            "A lamplighter left this here, a long time ago:\n\
            'The sun gets in at the west wall. The ice slabs turn, if you ask them with a good shove. Old ice melts \
            where the light lands. Mind the drips.'"
        })
    },
};

static WHEEL: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        let i = WHEELS.iter().position(|w| w.0 == at).unwrap_or(0);
        let s = &g.story.legends_a.pools;
        wheel(c, s.turn[i]);
        // The two basins its pipe joins, each gem bright while there is water at that end.
        for (k, b) in WHEELS[i].1.into_iter().enumerate() {
            gem(c, 3 + k as i32 * 18, -30, b, s.full[b], t);
        }
        c.fine(13, -25, 6, 3, INK);
        c.fine(13, -24, 6, 1, 0xc87f45);
    },
    act: |g, at| {
        let Some(i) = WHEELS.iter().position(|w| w.0 == at) else { return };
        let s = &mut g.story.legends_a.pools;
        s.turn[i] = 40;
        let full = s.full[WHEELS[i].1[0]];
        if s.turn(i) {
            g.synth.sfx(Sfx::Clunk);
            g.synth.sfx(Sfx::Splash);
        } else {
            g.synth.sfx(Sfx::Clunk);
            g.say(if full {
                "The wheel won't budge. Both ends of its pipe are full, and neither wants more."
            } else {
                "The wheel spins freely. There's no water at either end of its pipe."
            });
        }
    },
};

static STUMP: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.ellipse(8, 12, 9, 4, INK, 0.3);
        c.blit(&art().stump, -4, -8, false);
    },
    act: |g, _| {
        let Some(i) = glade((g.x, g.y)) else { return };
        if g.story.legends_a.wood.open > i {
            return g.say(
                "A mossy stump. It has seen a lot of people sit down and shut their eyes, and it has never said a \
                word about it.",
            );
        }
        g.events.push_back(Event::Ask(
            "A mossy stump, just the right height. Sit down and shut your eyes for a moment?".into(),
            vec![
                Event::Do(|g| {
                    g.story.legends_a.wood.nap = NAP;
                    g.synth.sfx(Sfx::Flicker);
                }),
                Event::Wait(NAP),
            ],
        ));
    },
};

/// A brass wheel on its post. It spins while `turn` counts down.
pub(super) fn wheel(c: &mut Canvas, turn: i32) {
    c.ellipse(8, 13, 8, 3, INK, 0.3);
    c.blit(&art().wheel[(turn / 4 % 2) as usize], -4, -8, false);
}

struct Art {
    stone: Sprite,
    wheel: [Sprite; 2],
    slab: [Sprite; 2],
    block: Sprite,
    stump: Sprite,
    trees: [Sprite; 2],
}

fn art() -> &'static Art {
    static A: LazyLock<Art> = LazyLock::new(|| {
        use S::*;
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        let brass = [0x7a5a40, 0xd89a48, 0xffe0a0, 0x5a6484];
        let ice = [0x9cd0ec, 0xe4f8ff, 0x6f9ccc, 0xb8c4d8, 0x8a9cba];
        // A pane on a stone foot, seen from a little above: its base runs across the tile the way it leans.
        let pane = |l: f32, r: f32| {
            [
                E(12., 20., 8.4, 3.6, 0., 4),
                E(12., 19., 8., 3.2, 0., 3),
                Q(
                    [(3.6, l), (20.4, r), (20.4, r - 11.), (12., (l + r) / 2. - 12.6), (3.6, l - 11.), (3.6, l - 11.)],
                    6,
                    0,
                ),
                M(8., l - 7., 1.6, 5., 20., 1),
                M(16., r - 5., 0.9, 4., 20., 1),
            ]
        };
        Art {
            stone: paint(
                24,
                &[0x8a8fa8, 0x6a6f8a, 0x9ff0e0, 0x5f8a6a],
                &[
                    E(12., 21.4, 8., 2.6, 0., 1),
                    P(&[(5., 22.), (4.6, 9.), (8., 2.6), (15., 1.8), (19.6, 7.), (19., 22.)], 0),
                    M(12., 7., 1., 3.2, 0., 2),
                    M(9.4, 11., 2.2, 0.8, 20., 2),
                    M(14., 12., 0.8, 2.6, 0., 2),
                    M(11.4, 16., 3.4, 0.8, 0., 2),
                    M(6.8, 20., 2.4, 1.6, 0., 3),
                ],
            ),
            wheel: [0.0f32, 22.5].map(|a| {
                let mut v = vec![E(12., 21.6, 6.4, 2.4, 0., 3), L(12., 21., 1.8, 12., 12., 1.8, 3)];
                for i in 0..4 {
                    let (s, k) = ((a + i as f32 * 45.).to_radians()).sin_cos();
                    v.push(L(12. - k * 8., 10. - s * 8., 0.9, 12. + k * 8., 10. + s * 8., 0.9, 0));
                }
                for i in 0..16 {
                    let (a, b) =
                        ((i as f32 * 22.5).to_radians().sin_cos(), ((i + 1) as f32 * 22.5).to_radians().sin_cos());
                    v.push(L(12. + a.1 * 7.4, 10. + a.0 * 7.4, 1.3, 12. + b.1 * 7.4, 10. + b.0 * 7.4, 1.3, 1));
                }
                v.push(E(12., 10., 2.4, 2.4, 0., 2));
                paint(24, &brass, &v)
            }),
            slab: [paint(24, &ice, &pane(15., 21.)), paint(24, &ice, &pane(21., 15.))],
            block: paint(
                26,
                &[0x8fc0e8, 0xd8f2ff, 0x6a98cc],
                &[
                    E(13., 22., 10., 3.4, 0., 2),
                    P(&[(3.4, 22.), (3., 9.), (6.4, 3.), (12., 5.), (16.4, 1.6), (22., 6.), (23., 22.)], 0),
                    M(8., 12., 1.6, 7., 6., 1),
                    M(17., 10., 1., 5., 0., 1),
                    M(13., 18., 5., 1., 0., 2),
                ],
            ),
            stump: paint(
                24,
                &[0x7a5a44, 0xd8b088, 0xa87a58, 0x6fae5a],
                &[
                    E(12., 20.6, 9., 3.2, 0., 0),
                    L(12., 19., 7., 12., 12., 6.6, 0),
                    E(12., 10.6, 6.6, 3.4, 0., 1),
                    M(12., 10.6, 4.4, 2.2, 0., 2),
                    M(12., 10.6, 3., 1.4, 0., 1),
                    M(12., 10.6, 1.2, 0.6, 0., 2),
                    M(6., 18., 2.6, 2., 0., 3),
                    M(17., 20., 3., 1.6, 0., 3),
                ],
            ),
            trees: [crate::world::trees::tree(0), crate::world::trees::tree(2)],
        }
    });
    &A
}

/// A glowing hoofprint, in real pixels: two crescents side by side.
fn hoof(c: &mut Canvas, x: i32, y: i32, k: f32) {
    place(c, x, y, |c| {
        c.ellipse(3, 3, 5, 4, 0x9ff0e0, k * 0.22);
        let a = (k * 256.0) as u32;
        for (ox, m) in [(0, 0), (7, 1)] {
            for j in 0..8 {
                for i in 0..5 {
                    let i2 = if m == 1 { 4 - i } else { i };
                    if j + i2 > 1 && !(j > 5 && i2 < 2) && !(i2 == 4 && j < 2) {
                        c.blend_dot(ox + i, j + 2, if j < 3 { 0xf4fff8 } else { 0x9ff0e0 }, a);
                    }
                }
            }
        }
    });
}

fn frost(c: &mut Canvas, x: i32, y: i32, r: i32) {
    c.fine(x, y, 2, 7, 0x8ab0d0);
    for (dx, dy) in [(-1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1)] {
        for k in 1..=r {
            let k = if dx != 0 && dy != 0 { k * 3 / 4 } else { k };
            c.fine(x + dx * k, y + dy * k, 2, 2, if k > r / 2 { 0xffffff } else { 0x8fd0f4 });
        }
    }
    c.fine(x, y, 2, 2, 0xffe08a);
}

/// A basin's gem, with a stud for each so that colour alone never matters. In real pixels, 11 across.
fn gem(c: &mut Canvas, x: i32, y: i32, i: usize, on: bool, t: i32) {
    let col = if on { GEMS[i] } else { mix(GEMS[i], INK, 0.6) };
    if on {
        let k = 0.25 + 0.1 * (t as f32 * 0.06).sin();
        place(c, x, y, |c| c.ellipse(3, 3, 6, 6, GEMS[i], k));
    }
    c.rounded(x - 1, y - 1, 14, 14, 5, INK);
    c.rounded(x, y, 12, 12, 4, col);
    c.fine(x + 3, y + 1, 5, 1, mix(col, 0xffffff, 0.6));
    for n in 0..=i as i32 {
        c.fine(x + 2 + n % 2 * 5, y + 3 + n / 2 * 5, 3, 3, INK);
    }
}

/// A great kin standing on its tile. Pale when it is only the light it left behind.
fn great(c: &mut Canvas, kin: u16, t: i32, up: i32, left: bool, pale: bool) {
    let bob = (t / 28) % 2;
    let k = 0.16 + 0.05 * (t as f32 * 0.06).sin();
    c.ellipse(8, 13, 26, 9, if pale { 0xbfe8ff } else { 0xffe9a0 }, if pale { k * 1.6 } else { k });
    c.ellipse(8, 13, 16, 4, INK, 0.35);
    c.blit_fx(
        &kin::art::sprite(kin as usize, 46),
        -15,
        -31 - bob - up,
        left,
        0xd8f4ff,
        if pale { 0.55 } else { 0.0 },
        46,
    );
}

/// Flat on the ground.
fn ground(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.legends_a;
    match g.map {
        FROSTLIGHT => {
            for (i, (p, _)) in STONES.iter().enumerate() {
                tile(c, *p, |c| {
                    let on = (g.x, g.y) == *p;
                    c.ellipse(8, 9, 8, 6, 0x8a9cba, 1.0);
                    c.ellipse(8, 8, 8, 6, 0xb4bcd0, 1.0);
                    c.ellipse(8, 8, 7, 5, 0x9aa4c0, 1.0);
                    let col = if on { 0xffe08a } else { 0x4a5272 };
                    let mut dots = |v: &[(i32, i32, i32, i32)]| {
                        for &(x, y, w, h) in v {
                            c.fine(x, y, w, h, col);
                        }
                    };
                    match i {
                        0 => dots(&[
                            (14, 5, 5, 2),
                            (12, 8, 9, 2),
                            (12, 10, 2, 8),
                            (19, 10, 2, 8),
                            (12, 18, 9, 2),
                            (15, 12, 3, 4),
                        ]),
                        1 => dots(&[
                            (17, 5, 4, 4),
                            (13, 10, 6, 2),
                            (14, 11, 4, 5),
                            (10, 12, 3, 2),
                            (19, 11, 4, 2),
                            (11, 16, 4, 2),
                            (9, 18, 3, 2),
                            (17, 15, 3, 4),
                            (19, 19, 3, 2),
                        ]),
                        _ => dots(&[
                            (9, 7, 14, 2),
                            (9, 11, 14, 1),
                            (10, 15, 12, 1),
                            (12, 19, 8, 1),
                            (9, 7, 2, 6),
                            (21, 7, 2, 6),
                            (13, 8, 1, 12),
                            (18, 8, 1, 12),
                        ]),
                    }
                });
            }
            if s.spent {
                return;
            }
            for (i, p) in s.shelf.prints.iter().enumerate() {
                hoof(c, p.0 * TILE + 5, p.1 * TILE + 8 + (i as i32 % 2) * 6, 0.3 + 0.06 * i as f32);
            }
        }
        LAMPBELOW => {
            for (i, b) in BASINS.iter().enumerate() {
                let e = s.pools.ease[i];
                let [x0, y0, x1, y1] = b.area;
                let every = (y0..=y1)
                    .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
                    .chain(b.steps.iter().copied())
                    .chain(b.planks.iter().copied().filter(|p| !b.steps.contains(p) && !within(b.area, *p)));
                for p in every {
                    tile(c, p, |c| {
                        let inside = within(b.area, p);
                        // The floor lies deeper than the ledges around it.
                        for y in (0..32).step_by(2) {
                            for x in 0..16 {
                                if (x + y / 2) % 2 == 0 {
                                    c.fine(x * 2, y, 2, 2, 0x4a4468);
                                }
                            }
                        }
                        if !inside {
                            // Steps down, or a drop with only a mooring post.
                            let side = p.0 < x0 || p.0 > x1;
                            if b.steps.contains(&p) {
                                for k in 0..4 {
                                    let q = if side == (p.0 < x0) || !side && p.1 < y0 { k } else { 3 - k };
                                    let col = mix(0xa89cc0, 0x5a5078, q as f32 / 3.5);
                                    if side {
                                        c.fine(k * 8, 0, 7, 32, col);
                                        c.fine(k * 8 + 7, 0, 1, 32, INK);
                                    } else {
                                        c.fine(0, k * 8, 32, 7, col);
                                        c.fine(0, k * 8 + 7, 32, 1, INK);
                                    }
                                }
                            } else {
                                c.fine(0, 0, 32, 32, 0x2a2444);
                                for y in [2, 26] {
                                    c.rounded(2, y, 5, 5, 2, 0xc87f45);
                                    c.rounded(25, y, 5, 5, 2, 0xc87f45);
                                }
                            }
                        }
                        if e > 0 {
                            let k = (e * 230 / RISE) as u32;
                            for y in 0..32 {
                                for x in 0..32 {
                                    let (gx, gy) = (p.0 * 32 + x, p.1 * 32 + y);
                                    let crest = (gy + (gx / 9 % 3)) % 14 == 0 && cloud(gx + t / 3, gy, 17) > 0.55;
                                    c.blend_dot(
                                        x,
                                        y,
                                        if crest {
                                            0x9ad6ec
                                        } else if cloud(gx, gy, 40) > 0.6 {
                                            0x2f6298
                                        } else {
                                            0x376ea6
                                        },
                                        k,
                                    );
                                }
                            }
                        }
                        if b.planks.contains(&p) {
                            // They lie on the floor until the water lifts them.
                            let bob = if e == RISE {
                                ((t + p.0 * 9 + p.1 * 13) as f32 * 0.05).sin().round() as i32
                            } else {
                                0
                            };
                            let up = e > RISE / 2;
                            if up || inside {
                                for k in 0..4 {
                                    let (wood, y) = (if up { 0xc89664 } else { 0x7a5f5a }, k * 8 + bob);
                                    c.fine(2, y + 1, 28, 7, INK);
                                    c.fine(3, y + 1, 26, 6, wood);
                                    c.fine(3, y + 1, 26, 1, mix(wood, 0xffffff, 0.35));
                                    c.fine(5, y + 3, 2, 2, INK);
                                    c.fine(25, y + 3, 2, 2, INK);
                                }
                            }
                        }
                    });
                }
                // Whose basin this is.
                gem(c, x1 * TILE + 14, y1 * TILE + 14, i, s.pools.full[i], t);
            }
        }
        WINTER => {
            let (way, on) = s.ice.beam();
            let mid = |p: At| (p.0 * TILE + 16, p.1 * TILE + 16);
            tile(c, SUN, |c| {
                c.ellipse(4, 8, 6, 6, 0xffe08a, 0.5);
                c.ellipse(3, 8, 3, 4, 0xfffbe0, 1.0);
            });
            for w in way.windows(2) {
                let (a, mut b) = (mid(w[0]), mid(w[1]));
                // Rock stops it at the edge.
                if !SLABS.iter().any(|s| s.0 == w[1]) {
                    b = (b.0 - (b.0 - a.0).signum() * 12, b.1 - (b.1 - a.1).signum() * 12);
                }
                let k = 8 + ((t as f32 * 0.05).sin() * 2.0) as i32;
                let (x, y, wd, h) = (a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs());
                for (r, col, f) in [(9, 0xffd060, 46), (5, 0xffe08a, 90), (2, 0xfffbe0, 220)] {
                    for j in y - r..=y + h + r {
                        for i in x - r..=x + wd + r {
                            c.blend_dot(i, j, col, (f + k) as u32);
                        }
                    }
                }
            }
            if let Some(i) = on {
                tile(c, BLOCKS[i], |c| c.ellipse(8, 12, 10, 5, 0x9ad6f4, 0.5));
            }
            for (i, b) in BLOCKS.iter().enumerate() {
                if !s.ice.stands(i) {
                    tile(c, *b, |c| {
                        c.ellipse(8, 9, 7, 4, 0x9cc8e8, 0.8);
                        c.ellipse(6, 8, 3, 1, 0xffffff, 0.7);
                    });
                }
            }
        }
        WALKWOOD if s.wood.wrong >= HELP => {
            for p in s.wood.new.iter().flatten() {
                tile(c, *p, |c| {
                    c.ellipse(8, 13, 13, 6, 0x5a4030, 0.9);
                    for i in 0..9 {
                        let a = i as f32 * 0.7;
                        c.ellipse(
                            8 + (a.cos() * 12.0) as i32,
                            13 + (a.sin() * 5.0) as i32,
                            2,
                            1,
                            if i % 2 == 0 { 0x8a6448 } else { 0x3f2c24 },
                            1.0,
                        );
                    }
                });
            }
        }
        _ => {}
    }
}

/// The arch there, standing among everything else on the map, so that the player walks in front of it.
pub(super) fn way_in((x, y): At, ice: bool) -> Figure {
    Figure::own(x, y, move |g, _| arch(&mut g.canvas, ice))
}

/// The way into a lair through trees: an arch of ice, or of two trunks grown together, dark inside.
fn arch(c: &mut Canvas, ice: bool) {
    let (edge, body, lit, dark) = if ice {
        (0x3a5f94, 0x8fc4ea, 0xeafaff, 0x1c2c58)
    } else {
        (0x3a2620, 0x7a5236, 0xb8875a, 0x1f2a24)
    };
    for y in -30..32 {
        for x in -9..41 {
            // Straight sides, and a round top.
            let (dx, dy) = ((x - 16) as f32, (y + 6).min(0) as f32);
            let d = dx.hypot(dy) + (cloud(x * 5, y * 3 + 90, 11) - 0.5) * 3.0;
            if d > 24.0 {
                continue;
            }
            let col = if d > 22.0 || (14.0..15.5).contains(&d) {
                edge
            } else if d < 14.0 {
                mix(dark, INK, (y + 30) as f32 / 90.0)
            } else if dx + dy * 0.6 < -12.0 && d > 18.0 {
                lit
            } else {
                body
            };
            c.fine(x, y, 1, 1, col);
        }
    }
    if ice {
        for (x, h) in [(8, 7), (13, 4), (17, 9), (22, 5)] {
            for k in 0..h {
                c.fine(x + k / 4, -17 + k, 3 - k * 2 / h, 1, 0xdff4ff);
            }
        }
    } else {
        for (x, y) in [(-6, -14), (2, -27), (13, -30), (25, -26), (34, -12)] {
            c.ellipse(x / 2, y / 2, 5, 3, 0x2f6a3a, 1.0);
            c.ellipse(x / 2, y / 2 - 1, 4, 2, 0x6fb85a, 1.0);
        }
    }
    // A light on the lintel, so that it reads as a door and not a hollow.
    c.ellipse(8, -10, 4, 4, 0xffd27a, 0.35);
    c.fine(14, -23, 5, 5, 0xffe9a0);
}

/// Everything that stands up: what is behind the player first, then, over the player, what is in front.
fn stand(g: &Game, c: &mut Canvas, t: i32, front: bool) {
    let Some(l) = lair(g.map) else { return };
    let (s, me) = (&g.story.legends_a, hero(g));
    let here = |y: i32| (y > me.1) == front;
    let pale = g.flags[l.flag];
    match g.map {
        FROSTLIGHT => {
            if !s.spent {
                let (h, k) = (&s.shelf, HOP - s.shelf.hop);
                let mix = |a: i32, b: i32| (a * TILE * (HOP - k) + b * TILE * k) / HOP;
                let (x, y) = (mix(h.from.0, h.at.0), mix(h.from.1, h.at.1));
                if here(y) {
                    place(c, x, y, |c| great(c, l.kin, t, k * (HOP - k) * 14 / (HOP * HOP / 4), h.left, pale));
                }
            }
        }
        _ => {
            if let Some(p) = seat(g).filter(|p| here(p.1 * TILE)) {
                tile(c, p, |c| {
                    if g.map == LAMPBELOW {
                        c.ellipse(8, 13, 24, 7, 0x1f3f70, 0.7);
                    }
                    great(c, l.kin, t, 0, false, pale);
                    if g.map == LAMPBELOW {
                        for i in 0..3 {
                            let r = (t / 2 + i * 22) % 66;
                            c.ellipse(8, 14, 10 + r / 4, 3 + r / 14, 0xb8e4f4, 0.16 * (1.0 - r as f32 / 66.0));
                        }
                    }
                    if g.map == WINTER {
                        c.ellipse(8, 17, 24, 5, 0xffffff, 1.0);
                        c.ellipse(-6, 15, 8, 4, 0xf0f6fc, 1.0);
                        c.ellipse(24, 15, 7, 3, 0xf0f6fc, 1.0);
                        let a = t % 120;
                        c.ellipse(22, -4 - a / 8, 2 + a / 24, 1 + a / 30, 0xffffff, 0.5 * (1.0 - a as f32 / 120.0));
                    }
                });
            }
        }
    }
    match g.map {
        WINTER => {
            for (i, (p, _)) in SLABS.iter().enumerate() {
                if here(p.1 * TILE) {
                    tile(c, *p, |c| {
                        c.ellipse(8, 13, 8, 3, 0x4a6a94, 0.4);
                        let k = s.ice.swing[i];
                        c.blit(&art().slab[(k > 4) as usize], -4, -7 - (k % 8).min(8 - k % 8) / 2, false);
                    });
                }
            }
            for (i, p) in BLOCKS.iter().enumerate() {
                if s.ice.stands(i) && here(p.1 * TILE) {
                    tile(c, *p, |c| {
                        let m = s.ice.melt[i];
                        c.blit_fx(
                            &art().block,
                            -5,
                            -10 + m / 8,
                            false,
                            0xffe8b0,
                            m as f32 / THAW as f32 * 0.5,
                            26 - m / 8,
                        );
                        if m > 0 {
                            for k in 0..4 {
                                let a = (t * 2 + k * 9) % 30;
                                c.fine(2 + k * 9, a, 2, 4, 0xe4f8ff);
                            }
                        }
                    });
                }
            }
        }
        WALKWOOD => {
            let w = &s.wood;
            let mut all: Vec<At> = w.trees.iter().flatten().copied().collect();
            all.extend((w.open..3).map(gap));
            all.sort_by_key(|p| p.1);
            let who = |c: &Canvas| (me.0 + 16 + c.org.0, me.1 + 6 + c.org.1);
            for p in all {
                if here(p.1 * TILE) {
                    tree(c, (p.0 * TILE, p.1 * TILE), front.then(|| who(c)), 0);
                }
            }
            if let Some((p, n)) = w.walk {
                // Up into the lane, and off through the gap.
                let to = (LANE, GLADES[(w.open.max(1)) - 1].0 - 4);
                let k = STROLL - n;
                let half = STROLL / 2;
                let at = if k < half {
                    ((p.0 * (half - k) + to.0 * k) * TILE / half, p.1 * TILE)
                } else {
                    (to.0 * TILE, (p.1 * (STROLL - k) + to.1 * (k - half)) * TILE / half)
                };
                if here(at.1) {
                    tree(c, at, front.then(|| who(c)), (k / 5 % 2) * 2);
                }
            }
        }
        _ => {}
    }
}

/// A tree that may well walk off, at a spot in real pixels. Thinned out around `who`, as the wood's other trees are.
fn tree(c: &mut Canvas, p: At, who: Option<At>, up: i32) {
    let a = &art().trees[crate::world::tiles::hash(p.0 / TILE * 3, 5).is_multiple_of(3) as usize];
    place(c, p.0, p.1, |c| {
        c.ellipse(8, 14, 11, 4, INK, 0.25);
        match who {
            Some(w) => c.blit_thin(a, -12, -30 - up, w),
            None => c.blit(a, -12, -30 - up, false),
        }
    });
}

/// Over everybody's heads: the light of the place.
fn above(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.legends_a;
    match g.map {
        FROSTLIGHT => {
            c.fade(0x141a4c, 0.52);
            aurora(c, t);
        }
        LAMPBELOW => {
            c.fade(0x141c48, 0.22);
            if let Some(p) = seat(g) {
                tile(c, p, |c| c.ellipse(8, 0, 34, 26, 0x9ff0d8, 0.10 + 0.03 * (t as f32 * 0.04).sin()));
            }
        }
        WINTER => c.fade(0x3a4a90, 0.12),
        WALKWOOD => {
            c.fade(0x3a2f68, 0.24);
            for i in 0..14 {
                let (x, y) = (cloud(i * 71 + t / 5, i * 13, 90), cloud(i * 37, i * 59 + t / 6, 90));
                let k = (t as f32 * 0.05 + i as f32 * 1.9).sin().max(0.0);
                place(
                    c,
                    (x * MAPS[WALKWOOD].w() as f32 * 32.0) as i32,
                    (y * MAPS[WALKWOOD].h() as f32 * 32.0) as i32,
                    |c| {
                        c.ellipse(0, 0, 4, 4, 0xfff0a0, 0.22 * k);
                        c.fine(-1, -1, 3, 3, mix(0x7a8a50, 0xfffbd0, k));
                    },
                );
            }
            if s.wood.nap > 0 {
                let k = (NAP / 2 - (s.wood.nap - NAP / 2).abs()) as f32 / 26.0;
                c.fade(0x0c0a1c, k.min(1.0));
            }
        }
        _ => {}
    }
}

/// Northern lights along the top of the screen.
fn aurora(c: &mut Canvas, t: i32) {
    let org = std::mem::take(&mut c.org);
    for (n, (col, base, tall)) in [(0x9f8cf0, 34, 74), (0x6ff0c0, 58, 92), (0x7fd8f0, 20, 60)].into_iter().enumerate() {
        let n = n as f32;
        for x in 0..PW / 2 {
            let f = x as f32 * 0.021;
            let y = base
                + ((f + t as f32 * 0.008 + n * 2.0).sin() * 15.0 + (f * 2.3 - t as f32 * 0.011 + n).sin() * 8.0) as i32;
            let ray = 0.55 + 0.45 * (f * 7.0 + t as f32 * 0.03 + n * 3.0).sin() * (f * 3.1 - t as f32 * 0.013).sin();
            for j in 0..tall / 2 {
                let k = (1.0 - j as f32 / (tall / 2) as f32) * ray * 105.0;
                let y = y - tall / 3 + j * 2;
                if y >= 0 {
                    for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        c.blend_dot(x * 2 + a, y + b, col, k as u32);
                    }
                }
            }
        }
    }
    c.org = org;
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::common::resume;
    use crate::story::DELUXE;
    use std::collections::HashSet;

    const BTN: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];
    /// Each lair: the map outside, where to stand there, and which way to walk in.
    const DOORS: [(usize, At, u8); 4] =
        [(FELL, (30, 7), UP), (VAULT, (25, 2), UP), (RIME, (8, 20), LEFT), (CIDER, (25, 4), RIGHT)];
    fn mine(i: usize) -> &'static Legend {
        &LEGENDS[i + 1]
    }

    /// A legend, its door outside, and how to get to it by button. The checks on whole visits take one, so legends_b.rs
    /// runs them too.
    pub struct Visit {
        pub l: &'static Legend,
        pub door: (usize, At, u8),
        pub solve: fn(&mut Game),
    }

    fn visits() -> [Visit; 4] {
        std::array::from_fn(|i| Visit {
            l: mine(i),
            door: DOORS[i],
            solve: ([|g| solve(g, 0), |g| solve(g, 1), |g| solve(g, 2), |g| solve(g, 3)] as [fn(&mut Game); 4])[i],
        })
    }

    pub fn at(map: usize, p: At, d: u8, flags: &[usize]) -> Game {
        let mut g = Game::new(9, None);
        g.party = vec![Kin::new(1, 46), Kin::new(3, 46), Kin::new(11, 46)];
        for f in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2].iter().chain(flags) {
            g.flags[*f] = true;
        }
        g.bag[BRIGHT] = 60;
        (g.map, g.x, g.y, g.dir) = (map, p.0, p.1, d);
        resume(&g.to_save(), 9, 200)
    }

    fn enter(i: usize, flags: &[usize]) -> Game {
        visits()[i].enter(flags)
    }
    impl Visit {
        pub fn enter(&self, flags: &[usize]) -> Game {
            let (m, p, d) = self.door;
            let mut g = at(m, p, d, flags);
            go(&mut g, d);
            for _ in 0..80 {
                g.tick(0);
            }
            assert_eq!(g.map, self.l.lair);
            g
        }
    }

    /// Reads on until nothing is waiting. True if a battle began instead.
    pub fn read(g: &mut Game) -> bool {
        for n in 0..6000 {
            if g.in_battle() {
                return true;
            }
            if g.idle() {
                return false;
            }
            g.tick(if n % 2 == 0 { Pad::A } else { 0 });
        }
        panic!("still busy: {}", g.debug())
    }

    /// Holds a direction until something comes of it.
    pub fn go(g: &mut Game, d: u8) {
        let was = (g.map, g.x, g.y);
        for _ in 0..60 {
            g.tick(BTN[d as usize]);
            if (g.map, g.x, g.y) != was {
                break;
            }
        }
        for _ in 0..200 {
            if g.idle() || g.in_battle() || g.debug().contains("dialog true") {
                break;
            }
            g.tick(0);
        }
        for _ in 0..3 {
            g.tick(0);
        }
    }

    pub fn way(g: &Game, to: At) -> Option<Vec<u8>> {
        let me = (g.x, g.y);
        let (mut from, mut q) = (HashMap::from([(me, (me, 9))]), VecDeque::from([me]));
        while let Some(p) = q.pop_front() {
            if p == to {
                let (mut v, mut p) = (vec![], p);
                while p != me {
                    let (a, d) = from[&p];
                    v.push(d);
                    p = a;
                }
                v.reverse();
                return Some(v);
            }
            for d in 0..4 {
                let n = step(p, d);
                if !g.blocked(g.map, n.0, n.1)
                    && (n == to || !matches!(g.here(g.map, n.0, n.1), Some(Entity::Warp(..))))
                    && !from.contains_key(&n)
                {
                    from.insert(n, (p, d));
                    q.push_back(n);
                }
            }
        }
        None
    }

    pub fn walk(g: &mut Game, to: At) {
        for _ in 0..90 {
            if (g.x, g.y) == to {
                return;
            }
            let d = way(g, to)
                .unwrap_or_else(|| panic!("no way from {:?} to {to:?} in {}", (g.x, g.y), g.this_map().name))[0];
            go(g, d);
        }
        panic!("never got to {to:?} in {}", g.this_map().name);
    }

    /// Faces this tile and presses A.
    pub fn press(g: &mut Game, p: At) {
        let d = (0..4)
            .filter_map(|d| way(g, step(p, d ^ 1)).map(|w| (w.len(), d)))
            .min()
            .map(|w| w.1)
            .unwrap_or_else(|| panic!("nowhere to stand by {p:?} in {}", g.this_map().name));
        walk(g, step(p, d ^ 1));
        while g.dir != d {
            g.tick(BTN[d as usize]);
            g.tick(0);
        }
        g.tick(0);
        g.tick(Pad::A);
        g.tick(0);
    }

    /// Fights by button until it's over: tires it out with the best move that won't end it, then holds out a lantern.
    /// With `win`, no lanterns.
    pub fn fight(g: &mut Game, win: bool) {
        assert!(g.in_battle(), "{}", g.debug());
        for n in 0..60_000 {
            if !g.in_battle() {
                return;
            }
            if n % 2 == 1 {
                g.tick(0);
                continue;
            }
            let Some(a) = g.arena() else { return };
            let tired = !win && a.battle.kin(1).hp * 2 < a.battle.kin(1).max_hp();
            let k = match a.screen() {
                // After a fall: on to who is next.
                (6, _) => Pad::B,
                (0, _) => Pad::A,
                (1, c) => {
                    let want = if a.battle.foe == Foe::Rare(AURORYX) && a.battle.notes[PACE] > 1 {
                        1
                    } else if tired {
                        2
                    } else {
                        0
                    };
                    if c == want {
                        Pad::A
                    } else if c > 2 {
                        Pad::UP
                    } else if c < want {
                        Pad::RIGHT
                    } else {
                        Pad::LEFT
                    }
                }
                (2, c) => {
                    let best = (0..a.battle.kin(0).moves.len())
                        .filter(|i| a.battle.affordable(0, *i))
                        .max_by_key(|i| {
                            let e = a.battle.estimate(0, &MOVES[a.battle.kin(0).moves[*i] as usize]) as i32;
                            if win || e * 3 < a.battle.kin(1).hp * 2 {
                                e
                            } else if e > 0 {
                                -e
                            } else {
                                -999
                            }
                        })
                        .unwrap_or(0);
                    if c == best {
                        Pad::A
                    } else if c / 2 != best / 2 {
                        if c > best {
                            Pad::UP
                        } else {
                            Pad::DOWN
                        }
                    } else if c > best {
                        Pad::LEFT
                    } else {
                        Pad::RIGHT
                    }
                }
                (3, c) => {
                    if a.battle.mine[c].alive() {
                        Pad::A
                    } else {
                        Pad::DOWN
                    }
                }
                (_, c) => {
                    if tired {
                        if c == BRIGHT {
                            Pad::A
                        } else {
                            Pad::DOWN
                        }
                    } else {
                        Pad::B
                    }
                }
            };
            g.tick(k);
        }
        panic!("the battle never ends: {}", g.debug());
    }

    // ------------------------------------------------------------ the rules, searched
    /// All that can be reached on foot in a lair, given what stands in the way.
    fn area(map: usize, from: At, wall: &dyn Fn(At) -> bool) -> HashSet<At> {
        let m = &MAPS[map];
        let floor = |p: At| {
            !solid(m.tile(p.0, p.1))
                && !matches!(
                    m.ent(p.0, p.1),
                    Some(
                        Entity::Thing(Thing { solid: true, .. })
                            | Entity::Warp(..)
                            | Entity::Sign(_)
                            | Entity::Nook(..)
                    )
                )
        };
        let (mut seen, mut q) = (HashSet::from([from]), vec![from]);
        while let Some(p) = q.pop() {
            for d in 0..4 {
                let n = step(p, d);
                if floor(n) && !wall(n) && seen.insert(n) {
                    q.push(n);
                }
            }
        }
        seen
    }

    fn beside(r: &HashSet<At>, p: At) -> bool {
        (0..4).any(|d| r.contains(&step(p, d)))
    }

    /// Every state of the basins, and the shortest list of wheels to the far side.
    fn pools_answer() -> Vec<usize> {
        let start = Pools::default();
        let key = |s: &Pools, r: &HashSet<At>| (s.full, *r.iter().min().unwrap());
        let r = area(LAMPBELOW, mine(1).door, &|p| start.shut(p));
        let mut q = VecDeque::from([(start.clone(), r.clone(), vec![])]);
        let mut seen = HashSet::from([key(&start, &r)]);
        let mut answer = None;
        while let Some((s, r, way)) = q.pop_front() {
            if beside(&r, (9, 2)) && answer.is_none() {
                answer = Some(way.clone());
            }
            for (i, w) in WHEELS.iter().enumerate() {
                if !beside(&r, w.0) {
                    continue;
                }
                let mut n = s.clone();
                if !n.turn(i) {
                    continue;
                }
                let me = *r.iter().find(|p| far(**p, w.0) == 1).unwrap();
                assert!(!n.shut(me), "a wheel must never flood whoever turns it");
                // Turning it again undoes it, so nobody can ever be cut off.
                let mut back = n.clone();
                back.turn(i);
                assert_eq!(back.full, s.full);
                let nr = area(LAMPBELOW, me, &|p| n.shut(p));
                if seen.insert(key(&n, &nr)) {
                    let mut v = way.clone();
                    v.push(i);
                    q.push_back((n, nr, v));
                }
            }
        }
        answer.expect("a way across")
    }

    /// Which slabs to turn, one press each, until the bed is open.
    fn ice_answer() -> Vec<usize> {
        let mut s = Ice::default();
        let mut way = vec![];
        for block in 0..3 {
            let r = area(WINTER, mine(2).door, &|p| s.solid(p));
            let can: Vec<usize> = (0..SLABS.len()).filter(|i| beside(&r, SLABS[*i].0)).collect();
            let best = (0..1usize << can.len())
                .filter(|m| {
                    let mut n = s.clone();
                    for (k, i) in can.iter().enumerate() {
                        n.lean[*i] ^= m >> k & 1 == 1;
                    }
                    n.beam().1 == Some(block)
                })
                .min_by_key(|m| m.count_ones())
                .expect("a way to light it");
            for (k, i) in can.iter().enumerate() {
                if best >> k & 1 == 1 {
                    s.lean[*i] ^= true;
                    way.push(*i);
                }
            }
            assert!(best > 0, "block {block} thaws by itself");
            s.melt[block] = THAW;
        }
        assert!(beside(&area(WINTER, mine(2).door, &|p| s.solid(p)), (9, 2)));
        way
    }

    #[test]
    fn every_puzzle_has_an_answer_and_none_can_trap() {
        assert_eq!(pools_answer(), [0, 1, 2, 0, 1]);
        let n = ice_answer().len();
        assert!((5..=8).contains(&n), "{n}");
        // Nothing gives way to the wrong things: at the start each bed is out of reach.
        assert!(!beside(&area(WINTER, mine(2).door, &|p| Ice::default().solid(p)), (9, 2)));
        // The wood, however it has grown and whatever has moved: every tree and the stump can be walked up to.
        let mut r = Rng(3);
        for _ in 0..300 {
            let mut w = Wood::grow(&mut r);
            assert!(!beside(&area(WALKWOOD, mine(3).door, &|p| w.solid(p)), (8, 3)));
            for i in 0..3 {
                for _ in 0..3 {
                    let was = w.trees[i].clone();
                    w.shuffle(i, &mut r);
                    let new = w.new[i].unwrap();
                    assert!(
                        !was.contains(&new)
                            && w.trees[i].contains(&new)
                            && w.trees[i].iter().collect::<HashSet<_>>().len() == GLADES[i].1
                    );
                    let a = area(WALKWOOD, mine(3).door, &|p| w.solid(p));
                    for t in &w.trees[i] {
                        assert!(beside(&a, *t), "{t:?} can't be reached");
                    }
                    assert!(beside(&a, (10, GLADES[i].0 + 5)));
                }
                let new = w.new[i].unwrap();
                assert!(!w.clone().greet(i, was_there(&w, i)) && w.greet(i, new) && w.open == i + 1);
            }
            assert!(beside(&area(WALKWOOD, mine(3).door, &|p| w.solid(p)), (8, 3)));
        }
    }

    fn was_there(wood: &Wood, i: usize) -> At {
        *wood.trees[i].iter().find(|t| Some(**t) != wood.new[i]).unwrap()
    }

    /// Chasing never works, it never gets off its shelf, and waiting on the right stone always does.
    #[test]
    fn auroryx_only_comes_to_someone_who_waits() {
        let mut r = Rng(8);
        let (mut s, mut me) = (Shelf::default(), (9, 11));
        for n in 0..20_000 {
            let d = if far(me, s.at) > 2 || n % 3 > 0 {
                (0..4).min_by_key(|d| far(step(me, *d), s.at) * 8 + r.below(9) as i32).unwrap()
            } else {
                r.below(4) as u8
            };
            let to = step(me, d);
            if to == s.at {
                s.run(me, &mut r);
                assert_ne!(to, s.at, "cornered at {to:?} by {me:?}");
            }
            if !snow(to) {
                continue;
            }
            me = to;
            s.run(me, &mut r);
            assert!(snow(s.at) && s.at != me && !s.near);
            // From wherever it is, it finds its way to the lantern stone.
            if n % 50 == 0 && s.at != STONES[0].0 {
                let mut w = s.clone();
                for _ in 0..40 {
                    if !w.near {
                        w.come(STONES[0].0);
                    }
                }
                assert!(w.near && far(w.at, STONES[0].0) == 1);
            }
        }
        for (p, _) in STONES {
            assert!(snow(p));
        }
    }

    // ------------------------------------------------------------ in the game itself
    fn solve(g: &mut Game, i: usize) {
        match i {
            0 => {
                // The wrong stone first. It looks, and that's all.
                walk(g, STONES[1].0);
                for _ in 0..400 {
                    g.tick(0);
                }
                assert!(!g.story.legends_a.shelf.near);
                walk(g, STONES[0].0);
                for _ in 0..1500 {
                    g.tick(0);
                    if g.story.legends_a.shelf.near {
                        break;
                    }
                }
                assert!(g.story.legends_a.shelf.near);
                read(g);
            }
            1 => {
                for w in pools_answer() {
                    press(g, WHEELS[w].0);
                    read(g);
                    for _ in 0..60 {
                        g.tick(0);
                    }
                }
            }
            2 => {
                for s in ice_answer() {
                    press(g, SLABS[s].0);
                    read(g);
                    for _ in 0..90 {
                        g.tick(0);
                    }
                }
            }
            _ => {
                for i in 0..3 {
                    press(g, (10, GLADES[i].0 + 5));
                    read(g);
                    for _ in 0..NAP {
                        g.tick(0);
                    }
                    let p = g.story.legends_a.wood.new[i].expect("one has moved");
                    press(g, p);
                    read(g);
                    assert_eq!(g.story.legends_a.wood.open, i + 1);
                }
            }
        }
    }

    #[test]
    fn every_legend_is_reached_solved_battled_and_befriended_by_button() {
        for v in visits() {
            v.befriend();
        }
    }

    #[test]
    fn old_friends_leave_a_light_for_a_bout() {
        for v in visits() {
            v.bout();
        }
    }

    #[test]
    fn no_save_is_ever_shut_in() {
        for v in visits() {
            v.wake_anywhere();
        }
    }
    impl Visit {
        pub fn befriend(&self) {
            let (l, solve) = (self.l, self.solve);
            let mut g = self.enter(&[]);
            let gate = seat(&g).unwrap();
            if l.id > 1 {
                assert!((0..4).all(|d| way(&g, step(gate, d)).is_none()), "{} can be walked up to", l.lair);
            }
            solve(&mut g);
            // Beaten, not befriended: it is still there, and can be asked again.
            let p = seat(&g).unwrap();
            press(&mut g, p);
            assert!(read(&mut g));
            let foe = &g.arena().unwrap().battle;
            assert_eq!((foe.foe, foe.kin(1).kind, foe.kin(1).level), (Foe::Rare(l.flag), l.kin, l.level));
            fight(&mut g, true);
            for _ in 0..80 {
                g.tick(0);
            }
            read(&mut g);
            for n in 0..12 {
                if g.flags[l.flag] {
                    break;
                }
                // Losing only means walking back in.
                if g.map != l.lair {
                    let (m, p, d) = self.door;
                    (g.map, g.x, g.y, g.dir) = (m, p.0, p.1, d);
                    g = resume(&g.to_save(), 9, 200);
                    go(&mut g, d);
                    for _ in 0..80 {
                        g.tick(0);
                    }
                    assert_eq!(g.map, l.lair);
                    solve(&mut g);
                }
                g.rng = Rng(100 + n); // a loaded game would play the same battle again
                                      // Kin nearer its own strength, or one blow would end it.
                g.party = [1, 3, 11, 50, 65].iter().map(|s| Kin::new(*s, l.level + 14)).collect();
                let p = seat(&g).expect("it waits for another try");
                press(&mut g, p);
                assert!(read(&mut g), "{} {} {:?} {:?}", l.id, g.debug(), (g.x, g.y, g.dir), p);
                fight(&mut g, false);
                for _ in 0..80 {
                    g.tick(0);
                }
                if !g.flags[l.flag] {
                    read(&mut g);
                }
            }
            assert!(g.flags[l.flag] && g.friend[l.kin as usize], "{} never joined", SPECIES[l.kin as usize].name);
            // Word of the light it leaves, a page for the name, and then the place is quiet.
            let mut told = false;
            for n in 0..2000 {
                if g.idle() {
                    break;
                }
                told |= g.dialog.as_ref().is_some_and(|d| d.says("its light behind"));
                g.tick(if n % 4 == 0 {
                    if n % 8 == 0 {
                        Pad::START
                    } else {
                        Pad::B
                    }
                } else {
                    0
                });
            }
            assert!(g.idle(), "{}", g.debug());
            assert!(told, "nothing was said of the light");
            assert!(g.party.iter().any(|k| k.kind == l.kin) && seat(&g).is_none());
            // Out by the door, and nobody stands where it used to.
            let h = resume(&g.to_save(), 9, 200);
            assert!(h.flags[l.flag] && h.map == l.lair && !h.blocked(h.map, h.x, h.y));
        }

        /// Someone who befriended all of them long ago can still play it all, for a bout that costs nothing.
        pub fn bout(&self) {
            let (l, solve) = (self.l, self.solve);
            let mut g = self.enter(&[
                AURORYX,
                FATHOMAW,
                BOREALISK,
                ELDERGROVE,
                crate::flags::legends_b::THUNDRAUGHT,
                crate::flags::legends_b::CALDERON,
                crate::flags::legends_b::CHRONOCOG,
                crate::flags::legends_b::STARWARDEN,
            ]);
            solve(&mut g);
            let p = seat(&g).expect("its light is here");
            // Lose first: everyone is mended and still here, and no lantern is spent.
            press(&mut g, p);
            assert!(read(&mut g));
            let b = &g.arena().unwrap().battle;
            assert_eq!((b.kin(1).level, b.bond_chance(BRIGHT)), (44.max(l.level), 0));
            let (coins, bright) = (g.coins, g.bag[BRIGHT]);
            g.bag[BRIGHT] -= 2;
            g.finish(Outcome::Lost);
            read(&mut g);
            assert_eq!((g.map, g.coins, g.bag[BRIGHT]), (l.lair, coins, bright));
            assert!(g.party.iter().all(|k| k.hp == k.max_hp()));
            press(&mut g, p);
            assert!(read(&mut g));
            let mats: i32 = g.mats.iter().sum();
            g.finish(Outcome::Won);
            read(&mut g);
            assert!(g.mats.iter().sum::<i32>() >= mats + 4 && seat(&g).is_none());
            // Out and in again, and it's back.
            let (m, q, d) = self.door;
            let door = MAPS[l.lair].find('1').unwrap();
            walk(&mut g, step(door, d));
            go(&mut g, d ^ 1);
            for _ in 0..80 {
                g.tick(0);
            }
            assert_eq!((g.map, g.x, g.y), (m, q.0, q.1));
            go(&mut g, d);
            for _ in 0..80 {
                g.tick(0);
            }
            assert!(g.map == l.lair && seat(&g).is_some());
        }

        /// A save made anywhere in a lair, or on an old guardian's doorstep, wakes up somewhere with a way out.
        pub fn wake_anywhere(&self) {
            let l = self.l;
            let m = &MAPS[l.lair];
            let door = step(m.find('1').unwrap(), self.door.2);
            // Pockets behind a hedge or a rock aren't places to wake up in.
            let open = area(l.lair, door, &|_| false);
            for y in 0..m.h() {
                for x in 0..m.w() {
                    if solid(m.tile(x, y))
                        || (x * 5 + y * 3) % 4 > 0
                        || matches!(m.ent(x, y), Some(Entity::Nook(..) | Entity::Warp(..)))
                        || !open.contains(&(x, y))
                    {
                        continue;
                    }
                    let g = at(l.lair, (x, y), DOWN, &[l.flag]);
                    assert!(
                        g.map == l.lair && way(&g, door).is_some(),
                        "shut in at {x},{y} in {}, now {},{}",
                        m.name,
                        g.x,
                        g.y
                    );
                }
            }
            let (map, p, _) = self.door;
            for f in [&[][..], &[l.flag]] {
                let g = at(map, p, UP, f);
                assert_eq!((g.map, g.x, g.y), (map, p.0, p.1));
            }
        }
    }

    /// Mashing buttons in each lair never ends inside anything, and the way out is always there.
    #[test]
    fn a_restless_player_is_never_shut_in() {
        for v in visits() {
            v.mash();
        }
    }
    impl Visit {
        pub fn mash(&self) {
            let (l, mut r) = (self.l, Rng(5));
            let mut g = self.enter(&[l.flag]);
            walk(&mut g, l.door);
            let door = step(MAPS[l.lair].find('1').unwrap(), self.door.2);
            let mut key = 0;
            for n in 0..30_000 {
                if n % 13 == 0 {
                    key = if r.pct(15) { Pad::A } else { BTN[r.below(4) as usize] };
                }
                g.tick(if key == Pad::A && n % 2 == 0 { 0 } else { key });
                if g.map != l.lair || g.in_battle() {
                    break;
                }
                assert!(!g.blocked(g.map, g.x, g.y), "inside something at {},{} in {}", g.x, g.y, g.this_map().name);
                if g.idle() && n % 50 == 0 {
                    assert!(way(&g, door).is_some(), "shut in at {},{} in {}", g.x, g.y, g.this_map().name);
                }
            }
        }
    }

    #[test]
    fn people_tell_what_they_know_and_the_journal_keeps_it() {
        for l in legends() {
            for (i, c) in l.clues.iter().enumerate() {
                let p = MAPS[c.map].find(c.mark).unwrap();
                let who = MAPS[c.map].ent(p.0, p.1);
                let k = match who {
                    Some(Entity::Npc(..)) => None,
                    Some(Entity::Keeper(k, _)) => Some(*k),
                    _ => panic!("nobody at {} {}", MAPS[c.map].name, c.mark),
                };
                let near = (0..4)
                    .map(|d| step(p, d))
                    .find(|q| !solid(MAPS[c.map].tile(q.0, q.1)) && MAPS[c.map].ent(q.0, q.1).is_none())
                    .unwrap();
                let d = (0..4).find(|d| step(near, *d) == p).unwrap();
                let mut g = at(c.map, near, d, &k.into_iter().chain([l.after]).collect::<Vec<_>>());
                assert!(!heard(&g, l, i));
                // Some of them have a keepsake or a lesson to hand over first.
                for _ in 0..4 {
                    g.tick(Pad::A);
                    g.tick(0);
                    read(&mut g);
                }
                assert!(heard(&g, l, i), "{} said nothing about {}", c.note, SPECIES[l.kin as usize].name);
                let h = resume(&g.to_save(), 9, 200);
                assert_eq!(h.story.legends_a.clues, g.story.legends_a.clues);
                // A keeper who hasn't been beaten yet has only one thing on their mind.
                if let Some(k) = k {
                    let mut g = at(c.map, near, d, &[l.after]);
                    g.flags[k] = false;
                    ask_around(&mut g, p.0, p.1);
                    assert!(!heard(&g, l, i));
                }
            }
        }
        // Silly lines in a save do no harm.
        let mut s = State::default();
        let mut st = Game::new(1, None);
        (FEATURE.load)(&mut st, "legends", &[-1, 900, 3]);
        s.clues[..3].copy_from_slice(&[7, 4, 3]);
        assert_eq!(st.story.legends_a, s);
        assert_eq!((FEATURE.save)(&Game::new(1, None)), "");
    }

    #[test]
    fn every_line_can_be_printed_and_fits() {
        let ok = |s: &str| assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "{s}");
        let mut ids = HashSet::new();
        for l in legends() {
            assert!(l.id < ROWS && ids.insert(l.id));
            ok(l.meets);
            ok(l.tale);
            let mut lines = wrap(l.tale, 184).len();
            for c in &l.clues {
                ok(c.say);
                ok(c.note);
                lines += wrap(c.note, 176).len();
            }
            assert!(lines <= 10, "{}: {lines} lines are too many for the page", SPECIES[l.kin as usize].name);
            // Dawnhart and Stillwick have no lair.
            if (1..9).contains(&l.id) {
                let waiting = MAPS[l.lair].all().find(|e| matches!(e, Entity::Guardian(..)));
                assert!(
                    matches!(waiting, Some(Entity::Guardian(k, v, f)) if (*k, *v, *f) == (l.kin, l.level, l.flag)),
                    "{}: somebody else waits in the lair",
                    SPECIES[l.kin as usize].name
                );
            }
        }
        for m in FEATURE.maps {
            let mut g = Game::new(1, None);
            g.map = MAPS.iter().position(|n| n.name == m.name).unwrap();
            for t in [&STONE, &PLAQUE, &TRACE] {
                (t.act)(&mut g, (0, 0));
            }
            while let Some(Event::Say(s)) = g.events.pop_front() {
                ok(&s);
            }
        }
    }

    // ------------------------------------------------------------ tricks
    fn bout(f: usize, mine: &[u16], level: u8) -> (Battle, Rng) {
        let l = legends().find(|l| l.flag == f).unwrap();
        let mut k = Kin::new(l.kin, level);
        k.train = [20; 4]; // so that nothing ends too soon
        k.hp = k.max_hp();
        (
            Battle::under(
                &DELUXE,
                Weather::Clear,
                Foe::Rare(f),
                mine.iter().map(|m| Kin::new(*m, 50)).collect(),
                vec![k],
            ),
            Rng(4),
        )
    }

    fn using(battle: &mut Battle, m: u8) -> Action {
        let k = battle.sides[0].at;
        battle.mine[k].moves[0] = m;
        battle.sides[0].focus = 6;
        Action::Move(0)
    }

    #[test]
    fn auroryx_slows_down_for_someone_who_braces() {
        let (mut b, mut r) = bout(AURORYX, &[1, 3], 50);
        let still = b.bond_chance(BRIGHT);
        for n in 1..=3 {
            b.mine[0].heal_full();
            // Quick moves are not quick enough.
            let a = using(&mut b, 1);
            b.steps.clear();
            b.turn(a, &mut r);
            let first = b.steps.iter().find_map(|s| {
                if let Step::Say(s) = s {
                    s.contains(" used ").then(|| s.clone())
                } else {
                    None
                }
            });
            if let Some(s) = first {
                assert!(s.starts_with("Auroryx"), "{s}");
            }
            assert_eq!(b.notes[PACE], n);
        }
        b.theirs[0].hp = b.theirs[0].max_hp();
        assert!(b.bond_chance(BRIGHT) < still);
        b.mine[0].heal_full();
        b.turn(Action::Brace, &mut r);
        assert_eq!((b.notes[PACE], b.sides[1].stage[2]), (0, 0));
    }

    #[test]
    fn a_glow_wakes_the_lamp_in_fathomaw() {
        let (mut b, mut r) = bout(FATHOMAW, &[1, 3], 50);
        assert_eq!(b.sky, Weather::Fog);
        b.theirs[0].hp /= 2;
        let asleep = b.bond_chance(LANTERN);
        for _ in 0..20 {
            if b.notes[LIT] == 1 || b.over.is_some() {
                break;
            }
            b.mine[0].heal_full();
            let a = using(&mut b, 34);
            b.turn(a, &mut r);
        }
        b.theirs[0].hp = b.theirs[0].max_hp() / 2;
        b.theirs[0].status = Status::Fine;
        assert!(
            b.notes[LIT] == 1 && b.sky != Weather::Fog && b.bond_chance(LANTERN) >= asleep * 4,
            "{asleep} then {}",
            b.bond_chance(LANTERN)
        );
    }

    #[test]
    fn an_ember_warms_the_breath_of_borealisk() {
        for warm in [false, true] {
            let (mut b, mut r) = bout(BOREALISK, &[1, 3, 5], 40);
            b.theirs[0].moves = vec![2];
            for n in 0..3 {
                let a = using(&mut b, if warm && n == 1 { 11 } else { 2 });
                b.turn(a, &mut r);
            }
            assert_eq!(b.mine[1].hp == b.mine[1].max_hp(), warm);
            assert_eq!((b.mine[0].hp == b.mine[0].max_hp(), b.mine[0].status == Status::Fine), (warm, warm));
        }
    }

    #[test]
    fn eldergrove_cannot_drink_through_fire_or_wind() {
        for (mv, mends) in [(0, true), (11, false), (20, false)] {
            let (mut b, mut r) = bout(ELDERGROVE, &[1, 3], 50);
            b.theirs[0].moves = vec![2];
            b.theirs[0].hp /= 2;
            for _ in 0..6 {
                let a = using(&mut b, mv);
                let hp = b.theirs[0].hp;
                b.turn(a, &mut r);
                if b.took[1] > 0 && b.over.is_none() {
                    assert_eq!((b.theirs[0].hp > hp - b.took[1], b.notes[LIFTED] == 0), (mends, mends));
                }
            }
        }
    }

    /// `LEGEND_SHOTS=1 cargo test --lib legend_pictures` draws every map, puzzle state and scene into shots/la_*.ppm.
    #[test]
    fn legend_pictures() {
        if std::env::var("LEGEND_SHOTS").is_err() {
            return;
        }
        let shot = |g: &mut Game, n: &str| {
            let was = std::mem::replace(&mut g.drawing, true);
            g.tick(0);
            save_ppm(&g.canvas, &format!("shots/la_{n}.ppm"));
            g.drawing = was;
        };
        let wait = |g: &mut Game, n: i32| {
            for _ in 0..n {
                g.tick(0);
            }
        };
        for (i, (m, p, d)) in DOORS.into_iter().enumerate() {
            let q = step(p, if i == 0 || i == 1 { DOWN } else { d ^ 1 });
            let mut g = at(m, q, d, &[]);
            shot(&mut g, &format!("{i}_out"));
            let mut g = enter(i, &[]);
            wait(&mut g, 140);
            shot(&mut g, &format!("{i}_in"));
            match i {
                0 => {
                    walk(&mut g, (9, 11));
                    shot(&mut g, "0_shelf");
                    walk(&mut g, STONES[0].0);
                    wait(&mut g, 170);
                    shot(&mut g, "0_come");
                    for _ in 0..1500 {
                        g.tick(0);
                        if g.story.legends_a.shelf.near {
                            break;
                        }
                    }
                    read(&mut g);
                    shot(&mut g, "0_near");
                }
                1 => {
                    for (n, w) in pools_answer().into_iter().enumerate() {
                        press(&mut g, WHEELS[w].0);
                        read(&mut g);
                        if n == 1 {
                            wait(&mut g, 14);
                            shot(&mut g, "1_mid");
                        }
                        wait(&mut g, 60);
                        shot(&mut g, &format!("1_w{n}"));
                    }
                }
                2 => {
                    walk(&mut g, (6, 17));
                    shot(&mut g, "2_a");
                    for (n, s) in ice_answer().into_iter().enumerate() {
                        press(&mut g, SLABS[s].0);
                        wait(&mut g, 36);
                        shot(&mut g, &format!("2_s{n}"));
                        wait(&mut g, 60);
                    }
                    shot(&mut g, "2_z");
                }
                _ => {
                    for k in 0..3 {
                        let st = (10, GLADES[k].0 + 5);
                        press(&mut g, st);
                        if k == 0 {
                            wait(&mut g, 160);
                            shot(&mut g, "3_ask");
                        }
                        shot(&mut g, &format!("3_g{k}a"));
                        read(&mut g);
                        wait(&mut g, NAP);
                        if k == 2 {
                            g.story.legends_a.wood.wrong = HELP;
                        }
                        shot(&mut g, &format!("3_g{k}b"));
                        let p = g.story.legends_a.wood.new[k].unwrap();
                        press(&mut g, p);
                        read(&mut g);
                        if k == 0 {
                            shot(&mut g, "3_go");
                            wait(&mut g, 40);
                            shot(&mut g, "3_go2");
                        }
                        wait(&mut g, STROLL);
                    }
                }
            }
            let p = seat(&g).unwrap();
            let near = [DOWN, LEFT, RIGHT, UP].into_iter().map(|d| step(p, d)).find(|q| way(&g, *q).is_some()).unwrap();
            if i > 0 {
                walk(&mut g, near);
            }
            wait(&mut g, 60);
            shot(&mut g, &format!("{i}_seat"));
            press(&mut g, p);
            wait(&mut g, 200);
            shot(&mut g, &format!("{i}_meets"));
            assert!(read(&mut g));
            for _ in 0..500 {
                if g.arena().is_some_and(|a| a.screen().0 == 1) {
                    break;
                }
                g.tick(Pad::A);
                g.tick(0);
            }
            shot(&mut g, &format!("{i}_fight"));
            let mut g = enter(i, &[mine(i).flag]);
            if i == 0 {
                solve(&mut g, 0);
                shot(&mut g, "0_pale");
            }
        }
        // The journal.
        let mut g = at(LODGE, (7, 6), UP, &[FATHOMAW]);
        g.story.legends_a.clues = [1, 2, 0, 7, 3, 7, 7, 7, 7, 0, 7, 0];
        g.been[FROSTLIGHT] = true;
        for i in 0..legends().count() {
            g.story.legends_a.cur = i;
            g.canvas.clear(0x2a2148);
            let mut c = std::mem::take(&mut g.canvas);
            draw_page(&g, &mut c, 0);
            save_ppm(&c, &format!("shots/la_j{i}.ppm"));
            g.canvas = c;
        }
    }
}
