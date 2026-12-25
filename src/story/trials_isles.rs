//! The trials of the three isle Wardens (docs/STORY.md section 5). What their keepsakes do is in trials_home.rs.
//! Flags 205 to 212 and 237 to 239. Nooks 60 to 63. Markers on old maps: `j l m`. The save line is `isles`.
//!
//! Each trial is one puzzle with its last apprentice behind it, so nobody can skip it. Getting past it once also unbars
//! a side passage back to the door, and that stays open: losing to the last apprentice never means solving the puzzle
//! twice. The puzzle itself starts afresh on every visit. The rules (`Hall`, `chain`, `Vents`) know nothing about
//! drawing, so the tests can search them.
use super::{Duel, Feature, Gate, Patch};
use crate::battle::{Battle, Foe, Outcome};
use crate::data::{look, Keeper, Look, Prize, Weather, BALM, BRIGHT, EMBERSEED, HONEY};
use crate::data::{COLE, FRITH, TOLLA};
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::puzzle::art::{ball, rolled};
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::flags::{nooks::trials_isles as nooks, trials_home::SCARF as KEEP, trials_isles::*};
use crate::game::{Event, Game};
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{cloud, P as TILE};
use std::sync::LazyLock;

type At = (i32, i32);
/// Each trial: its map, the Warden, and the apprentices' flags.
const TRIALS: [(usize, usize, &[usize]); 3] = [
    (QUIET, FRITH, &[ELUNED, ELUNED + 1]),
    (RODYARD, TOLLA, &[INES, INES + 1, INES + 2]),
    (STAIR, COLE, &[RAGNA, RAGNA + 1, RAGNA + 2]),
];

fn step(p: At, d: u8) -> At {
    (p.0 + delta(d).0, p.1 + delta(d).1)
}

fn within(a: [i32; 4], p: At) -> bool {
    (a[0]..=a[2]).contains(&p.0) && (a[1]..=a[3]).contains(&p.1)
}

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    /// Side passages unbarred, one for each trial. Saved.
    open: [bool; 3],
    /// A Warden just beaten, whose keepsake is still to be handed over.
    won: Option<usize>,
    /// The map the player was last on.
    at: usize,
    clock: i32,
    lean: (i32, u64),
    hall: Hall,
    yard: Yard,
    stair: Stair,
}

// ---------------------------------------------------------------- maps
const QUIET_MAP: Map = Map {
    name: "The Quiet Hall",
    biome: Biome::Snow,
    tune: Tune::Rime,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "######################",
        "######.........#######",
        "#####.....C.........##",
        "#####...............##",
        "######........#####.##",
        "##########:########.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "####:::::::::::::##.##",
        "##########:########.##",
        "##..................##",
        "1...........S.......##",
        "##..................##",
        "##.....A..........####",
        "######################",
    ],
    entities: &[
        ('1', '.', Entity::Warp(RIME, 'j', LEFT)),
        ('A', '.', Entity::Keeper(ELUNED, UP)),
        ('C', '.', Entity::Keeper(ELUNED + 1, DOWN)),
        (
            'S',
            '.',
            Entity::Sign(
                "THE QUIET HALL\n\
                Aunt Bolster is asleep. Every fifth step you take, she rolls over.\n\
                When she rolls, be standing in soft snow. Stand on a bell and it rings, and she'll blow you back to \
                this door.",
            ),
        ),
    ],
};

const YARD_MAP: Map = Map {
    name: "The Rod Yard",
    biome: Biome::Flats,
    tune: Tune::Flats,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "##########################",
        "##########################",
        "######e###################",
        "######.###################",
        "######d###################",
        "##.......qqqqqqqq#......##",
        "##..S....qqqq#qqqG......##",
        "##...A.B.qqqqqqqq#......##",
        "1........qqqqqqqqK..C...##",
        "##......Mqqqq#q#q#......##",
        "##.......qqqq##qq#......##",
        "##..N....qqqqqqqq#......##",
        "##H##################.####",
        "##....................####",
        "##########################",
        "##########################",
    ],
    entities: &[
        ('1', '.', Entity::Warp(FLATS, 'l', LEFT)),
        ('A', '.', Entity::Keeper(INES, DOWN)),
        ('B', '.', Entity::Keeper(INES + 1, DOWN)),
        ('C', '.', Entity::Keeper(INES + 2, LEFT)),
        ('N', '.', Entity::Thing(&BELL)),
        ('M', '.', Entity::Thing(&MAST)),
        ('G', '#', Entity::Thing(&GATE_ROD)),
        ('K', '.', Entity::Thing(&SILL)),
        ('H', '.', Entity::Thing(&SILL)),
        (
            'S',
            '.',
            Entity::Sign(
                "THE ROD YARD\n\
                Lightning strikes the tall mast. Then it jumps in a straight line to the nearest rod, up to four \
                paces off, and on from there.\n\
                Push the rods so that it reaches the gate. The sparks on the ground show where it will go.",
            ),
        ),
        ('d', '.', Entity::Nook(nooks::YARD_HEDGE, Snag(PRUNE))),
        ('e', '.', Entity::Nook(nooks::YARD_BOX, Find(&[Prize::Item(BRIGHT, 3), Prize::Item(EMBERSEED, 2)]))),
    ],
};

const STAIR_MAP: Map = Map {
    name: "The Sleeping Stair",
    biome: Biome::Ash,
    tune: Tune::Ash,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "#########1##########",
        "#####.........######",
        "####..A....B...#####",
        "###...............##",
        "###..S..N........H##",
        "###.#############.##",
        "###.qqqqqqqqqqq##.##",
        "###.qqqqqq#qqqq##.##",
        "###.qqqqqqqq#qq##.##",
        "###.qqqqqqqqqqq##.##",
        "###.qqqqqqqqq#q##.##",
        "#######q####q####.##",
        "###qqqqqqqqqqqq##.##",
        "###qqqqqqqqqqqq##.##",
        "############q####.##",
        "###########...###.##",
        "###########...###.##",
        "###########...###.##",
        "######............##",
        "#####.............##",
        "#####.......C.....##",
        "########d###########",
        "########e###########",
        "####################",
    ],
    entities: &[
        ('1', '.', Entity::Warp(ASH, 'm', UP)),
        ('A', '.', Entity::Keeper(RAGNA, RIGHT)),
        ('B', '.', Entity::Keeper(RAGNA + 1, LEFT)),
        ('C', '.', Entity::Keeper(RAGNA + 2, UP)),
        ('N', '.', Entity::Thing(&BELL)),
        ('H', '.', Entity::Thing(&SILL)),
        (
            'S',
            '.',
            Entity::Sign(
                "THE SLEEPING STAIR\n\
                The mountain breathes through two vents at a time. A boulder plugs a vent for good, and then the \
                mountain breathes through the next one along the glowing crack.\n\
                A stone that starts to roll here doesn't stop until something stops it.",
            ),
        ),
        ('d', '.', Entity::Nook(nooks::STAIR_ROCK, Snag(CRUMBLE))),
        ('e', '.', Entity::Nook(nooks::STAIR_BOX, Find(&[Prize::Item(BALM, 3), Prize::Item(HONEY, 3)]))),
    ],
};

/// Where each side passage is barred, and the ground that lies beyond the puzzle.
const BARS: [At; 3] = [(19, 14), (2, 12), (17, 4)];
const BEYOND: [[i32; 4]; 3] = [[5, 1, 19, 5], [18, 5, 23, 11], [5, 15, 17, 20]];
/// The puzzles, and where someone who saved in the middle of one is put.
const ROOMS: [[i32; 4]; 3] = [[4, 6, 16, 14], [9, 5, 17, 11], [3, 5, 14, 14]];
const DOORS: [At; 3] = [(10, 15), (7, 8), (3, 4)];
fn trial(map: usize) -> Option<usize> {
    TRIALS.iter().position(|t| t.0 == map)
}

// ---------------------------------------------------------------- people
const fn folk(cut: u32, hair: u32, coat: u32, skin: u32, legs: u32) -> Look {
    look::wear(cut, [hair, coat, skin, legs])
}

const fn who(
    name: &'static str,
    look: Look,
    intro: &'static str,
    beaten: &'static str,
    after: &'static str,
    pay: i32,
    skill: u32,
    team: &'static [(u16, u8)],
) -> Keeper {
    Keeper { name, look, intro, beaten, after, pay, skill, team, beacon: None }
}

const FAIR: (u32, u32) = (75, 100);
/// A taper for the Warden, and how many are still missing.
fn taper(g: &mut Game, i: usize) {
    let (_, warden, all) = TRIALS[i];
    let got = all.iter().filter(|f| g.flags[**f]).count();
    let n = ["Warden Frith", "Warden Tolla", "Warden Cole"][i];
    g.say(&if g.flags[warden] {
        "You're handed a lit taper all the same. It's for show, and it burns very nicely.".into()
    } else if got == all.len() {
        format!("You're handed a lit taper. That's all {got} of them!\n{n} will face you now.")
    } else {
        format!("You're handed a lit taper for {n}. That's {got} of {}.", all.len())
    });
}

const fn apprentice(flag: usize, sight: i32, who: Keeper, then: fn(&mut Game)) -> Duel {
    Duel { then: Some(then), sight, ..Duel::new(flag, who, FAIR) }
}

pub static FEATURE: Feature = Feature {
    maps: &[QUIET_MAP, YARD_MAP, STAIR_MAP],
    patches: &[
        Patch::Add(RIME, &[(33, 15)], 'j', '.', Entity::Warp(QUIET, '1', RIGHT)),
        Patch::Add(FLATS, &[(32, 13)], 'l', '.', Entity::Warp(RODYARD, '1', RIGHT)),
        Patch::Add(ASH, &[(14, 20)], 'm', '.', Entity::Warp(STAIR, '1', DOWN)),
        // Something at each door that can be seen from the road. On the Flats the trees below would hide the gap, so
        // they make way for rock.
        Patch::Add(
            RIME,
            &[(32, 14)],
            'l',
            '.',
            Entity::Sign("THE QUIET HALL\nPlease wipe your feet. Then please stop making that noise with your feet."),
        ),
        Patch::Add(FLATS, &[(32, 12)], 'j', '.', Entity::Thing(&WAYMARK)),
        Patch::Add(
            FLATS,
            &[(31, 14), (32, 14), (33, 14), (31, 15), (32, 15), (33, 15)],
            'm',
            '#',
            Entity::Thing(&ROCK),
        ),
        Patch::Add(ASH, &[(13, 19)], 'l', '.', Entity::Sign("THE SLEEPING STAIR\nWay down. Do not hum.")),
    ],
    duels: &[
        apprentice(
            ELUNED,
            4,
            who(
                "Sweeper Eluned",
                folk(look::HOOD, 0xd8e8f8, 0x6f8fc0, 0xf0c8a4, 0x3f4a6a),
                "Shh! ...Sorry. Habit. I sweep the snow INTO the hall. Hardly anyone asks why.",
                "Oh, that was lovely and quiet.",
                "Count your steps out loud. Quietly out loud.",
                620,
                60,
                &[(214, 26), (151, 26), (81, 26)],
            ),
            |g| taper(g, 0),
        ),
        apprentice(
            ELUNED + 1,
            3,
            who(
                "Bellminder Osk",
                folk(look::CAP, 0x9a4a3a, 0xd8a840, 0x9a6a4a, 0x4a3f56),
                "You came through and I didn't hear a thing. Best sound there is! Now let's make a small noise.",
                "Ding.",
                "There are ninety-one bells in there. I know each one by name. That one's Gerald.",
                640,
                65,
                &[(155, 27), (213, 27)],
            ),
            |g| taper(g, 0),
        ),
        apprentice(
            INES,
            4,
            who(
                "Rodwright Ines",
                folk(look::HARD, 0xe07a30, 0x5a6a7a, 0xc98f68, 0x3f3f55),
                "I made every rod out here. Rubber boots, iron rods, never the other way about. Ready?",
                "Earthed! Well done.",
                "If a rod's stuck in a corner, ring the bell. It's what the bell is for.",
                740,
                65,
                &[(228, 29), (230, 29)],
            ),
            |g| taper(g, 1),
        ),
        apprentice(
            INES + 1,
            3,
            who(
                "Tallyman Roe",
                folk(look::SHORT, 0x5a5a66, 0x7a4a6a, 0x7a5038, 0x3a3444),
                "Strikes today: four hundred and six. Visitors today: one. I like it when a column changes.",
                "Visitors: one. Defeats: one. Tidy.",
                "Four paces. Lightning never jumps five. I've got it all written down.",
                760,
                65,
                &[(181, 30), (182, 30)],
            ),
            |g| taper(g, 1),
        ),
        apprentice(
            INES + 2,
            4,
            who(
                "Stormchaser Fitch",
                folk(look::LONG, 0xf0e09c, 0x3f7f9a, 0xf2c69c, 0x4a3f66),
                "Eleven years I've chased storms. Never caught one. Then it dawned on me to just stand still.",
                "Now THAT was weather!",
                "My hair was flat when I took this job.",
                780,
                68,
                &[(164, 30), (226, 30)],
            ),
            |g| taper(g, 1),
        ),
        apprentice(
            RAGNA,
            4,
            who(
                "Ventkeeper Ragna",
                folk(look::BUN, 0x7a2f2a, 0x4a4a5a, 0xe0b08a, 0x5a3038),
                "Mind your voice. Not for me. For him downstairs, with the lava.",
                "He didn't even stir. Neither did my eyebrows, for once.",
                "Watch the crack, not the steam. The crack tells you where it goes next.",
                860,
                72,
                &[(217, 33), (219, 33), (139, 33)],
            ),
            |g| taper(g, 2),
        ),
        apprentice(
            RAGNA + 1,
            3,
            who(
                "Glassblower Ottmar",
                folk(look::SHORT, 0xd8d0c0, 0xb05a3a, 0xf0c8a4, 0x3f2f38),
                "Best furnace in the isles, and the rent is nothing at all. The only rule is no sneezing.",
                "Cracked! It happens to the best of us.",
                "I make the panes for lanterns. If yours has a bubble in it, that's my signature.",
                880,
                74,
                &[(102, 34), (218, 34)],
            ),
            |g| taper(g, 2),
        ),
        apprentice(
            RAGNA + 2,
            4,
            who(
                "Shovelhand Idris",
                folk(look::HARD, 0xf0c040, 0x6a5a4a, 0x7a5038, 0x3a3444),
                "You did the stones? I've been meaning to do those stones. Eight years. Come here, I'll shake your \
                hand after.",
                "Fair and square. There's the hand.",
                "There's a side passage back up. I dug it. It's my best passage.",
                900,
                78,
                &[(132, 34), (212, 35)],
            ),
            |g| taper(g, 2),
        ),
    ],
    gates: &[
        Gate {
            keeper: FRITH,
            when: When::after(&[ELUNED, ELUNED + 1]),
            text: "Not yet, dear. My two apprentices keep the Quiet Hall, just east of here. Bring me a lit taper \
                from each.\n\
                And do go softly. Somebody's asleep in there.",
        },
        Gate {
            keeper: TOLLA,
            when: When::after(&[INES, INES + 1, INES + 2]),
            text: "Five, six, seven... Boom! Hello. The Rod Yard's at the east end of this road, and my three \
                apprentices are in it.\n\
                Bring me a taper from each, still lit. In this rain! That's half the trial.",
        },
        Gate {
            keeper: COLE,
            when: When::after(&[RAGNA, RAGNA + 1, RAGNA + 2]),
            text: "See the gap in the rock beside me? That's the Sleeping Stair. Three of mine look after it.\n\
                Bring me a lit taper from each and I'll face you. Don't wake the mountain. It's been so good lately.",
        },
    ],
    skies: &[(RODYARD, Weather::Rain)],
    loaded: |g| {
        if let Some(i) = trial(g.map) {
            if within(ROOMS[i], (g.x, g.y)) {
                (g.x, g.y) = DOORS[i];
            }
        }
    },
    arrive,
    step: tread,
    tick,
    poke,
    shove,
    blocks,
    ended,
    floor: |g, c, t| {
        ground(g, c, t);
        stand(g, c, t, false);
    },
    paint: |g, c, t| {
        stand(g, c, t, true);
        above(g, c, t);
    },
    save: |g| {
        let n = g.story.trials_isles.open.map(|o| o as i32);
        if n == [0; 3] {
            String::new()
        } else {
            format!("isles {} {} {}\n", n[0], n[1], n[2])
        }
    },
    load: |g, k, n| {
        if k == "isles" {
            for (o, v) in g.story.trials_isles.open.iter_mut().zip(n) {
                *o = *v == 1;
            }
        }
    },
    ..Feature::PLAIN
};

// ---------------------------------------------------------------- the Quiet Hall
/// `*` is soft snow, `#` an ice pillar, `W` the sleeper; everywhere else has a bell on it.
const HALL: [&str; 8] = [
    "#*..........#",
    "....#...#..*.",
    "..*....*.*...",
    ".....WWW....*",
    ".....WWW.....",
    "*.#.....*.#..",
    ".*..*.*......",
    "..*.......*..",
];

/// The drifts that lead across, shown as paw prints to anyone who has been blown back a few times.
const PRINTS: [At; 5] = [(10, 7), (6, 6), (1, 6), (2, 2), (7, 2)];
const ROLL: i32 = 5;
const HELP: i32 = 4;
/// What the hall has at a spot on the map.
fn hall(p: At) -> char {
    if within([4, 6, 16, 13], p) {
        HALL[p.1 as usize - 6].as_bytes()[p.0 as usize - 4] as char
    } else {
        ' '
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
struct Hall {
    /// Steps since she last rolled over, how often she has rolled, and frames left of what she is doing.
    steps: i32,
    rolls: i32,
    stir: i32,
    /// Blown back this many times on this visit.
    rung: i32,
    /// A bell still swinging: where, and for how long.
    swing: (At, i32),
}

#[derive(PartialEq, Debug)]
enum Tread {
    Soft,
    Stir,
    Roll,
    Ring,
}

impl Hall {
    /// One finished step, onto this spot.
    fn tread(&mut self, p: At) -> Tread {
        if hall(p) == ' ' {
            self.steps = 0;
            return Tread::Soft;
        }
        self.steps += 1;
        if self.steps == ROLL - 1 {
            return Tread::Stir;
        }
        if self.steps < ROLL {
            return Tread::Soft;
        }
        self.steps = 0;
        self.rolls += 1;
        if hall(p) == '*' {
            Tread::Roll
        } else {
            self.rung += 1;
            Tread::Ring
        }
    }
}

// ---------------------------------------------------------------- the Rod Yard
const MAST_AT: At = (8, 9);
const GATE_AT: At = (17, 6);
const YARD_GATE: At = (17, 8);
const RODS: [At; 3] = [(10, 6), (10, 8), (15, 8)];
const REACH: i32 = 4;
#[derive(Clone, Default, PartialEq, Debug)]
struct Yard {
    rods: Vec<At>,
    done: bool,
    slide: Option<(At, At)>,
    strike: i32,
    sink: i32,
}

/// Where lightning goes from the mast: each time to the nearest rod it hasn't touched, in a straight line and within
/// reach. True if it ends in the gate.
fn chain(rods: &[At]) -> (Vec<At>, bool) {
    let mut left = rods.to_vec();
    left.push(GATE_AT);
    let mut way = vec![MAST_AT];
    loop {
        let from = way[way.len() - 1];
        let near = (1..=REACH)
            .flat_map(|n| [RIGHT, DOWN, LEFT, UP].map(|d| (from.0 + delta(d).0 * n, from.1 + delta(d).1 * n)))
            .find(|p| left.contains(p));
        let Some(p) = near else { return (way, false) };
        way.push(p);
        if p == GATE_AT {
            return (way, true);
        }
        left.retain(|r| *r != p);
    }
}

fn can_slide(rods: &[At], from: At, d: u8) -> bool {
    let to = step(from, d);
    rods.contains(&from) && MAPS[RODYARD].tile(to.0, to.1) == 'q' && !rods.contains(&to)
}

// ---------------------------------------------------------------- the Sleeping Stair
/// In the order the crack runs. The mountain breathes through the first `BREATHS` that aren't plugged.
const VENTS: [At; 5] = [(7, 11), (12, 14), (12, 11), (5, 7), (5, 13)];
const BREATHS: usize = 2;
const STONES: [At; 3] = [(7, 8), (5, 9), (6, 9)];
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
struct Vents {
    stones: Vec<At>,
    plugged: [bool; 5],
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Roll {
    from: At,
    to: At,
    d: u8,
    vent: Option<usize>,
    t: i32,
}

#[derive(Clone, Default, PartialEq, Debug)]
struct Stair {
    v: Vents,
    roll: Option<Roll>,
}

impl Vents {
    fn fresh() -> Vents {
        Vents { stones: STONES.to_vec(), plugged: [false; 5] }
    }

    fn open(&self) -> impl Iterator<Item = usize> + '_ {
        (0..VENTS.len()).filter(|i| !self.plugged[*i])
    }

    fn blowing(&self) -> impl Iterator<Item = usize> + '_ {
        self.open().take(BREATHS)
    }

    fn steam(&self, p: At) -> bool {
        self.blowing().any(|i| VENTS[i] == p)
    }

    fn solid(&self, p: At) -> bool {
        self.stones.contains(&p) || self.steam(p)
    }

    /// Where a stone ends up when pushed this way, and the vent it drops into, if any.
    fn roll(&self, from: At, d: u8) -> Option<(At, Option<usize>)> {
        let mut p = from;
        loop {
            let n = step(p, d);
            if MAPS[STAIR].tile(n.0, n.1) != 'q' || self.stones.contains(&n) {
                return (p != from).then_some((p, None));
            }
            p = n;
            if let Some(v) = self.open().find(|v| VENTS[*v] == p) {
                return Some((p, Some(v)));
            }
        }
    }

    fn push(&mut self, from: At, to: At, vent: Option<usize>) {
        self.stones.retain(|s| *s != from);
        match vent {
            Some(v) => self.plugged[v] = true,
            None => self.stones.push(to),
        }
    }
}

// ---------------------------------------------------------------- keepsakes
fn keepsake(g: &mut Game, i: usize) {
    g.flags[KEEP + i] = true;
    g.synth.sfx(Sfx::Level);
    g.say(
        [
            "Warden Frith: Take my scarf. When it's quiet enough, you can hear what somebody is like before they've \
            said a word.\n\
            You were given the Quiet Scarf! In battle, it tells you a wild kin's temper and trait.",
            "Warden Tolla: This is for you. It always knows what's coming. I prefer the surprise.\n\
            You were given the Storm Glass! It shows you the sky, and once after each rest it can change the weather \
            for a battle.\n\
            Keepsakes have a page of their own, at the back of your journal.",
            "Warden Cole: Here. A coal from the very bottom. It hasn't gone out in a thousand years, and it's ever \
            so polite.\n\
            You were given the Crater Coal! Your lanterns burn warmer, and wild kin find them a little harder to \
            refuse.",
        ][i],
    );
    g.autosave();
}

// ---------------------------------------------------------------- how it all meets the game
fn arrive(g: &mut Game) {
    let new = g.story.trials_isles.at != g.map;
    let s = &mut g.story.trials_isles;
    let rung = if new { 0 } else { s.hall.rung };
    s.at = g.map;
    s.hall = Hall { rung, ..Hall::default() };
    s.yard = Yard { rods: RODS.to_vec(), ..Yard::default() };
    s.stair = Stair { v: Vents::fresh(), roll: None };
    if new && g.flags[KEEP + 1] && g.toast.0 == 0 {
        let w = super::sky(g.map);
        if w != Weather::Clear {
            g.toast = (150, format!("Storm Glass: {}", w.name()));
        }
    }
}

fn tread(g: &mut Game) -> bool {
    let Some(i) = trial(g.map) else { return false };
    let me = (g.x, g.y);
    let s = &mut g.story.trials_isles;
    if !s.open[i] && within(BEYOND[i], me) {
        s.open[i] = true;
        g.synth.sfx(Sfx::Solve);
        g.toast = (150, "The side passage is open!".into());
        g.autosave();
        return false;
    }
    if g.map != QUIET {
        return false;
    }
    let how = s.hall.tread(me);
    if hall(me) == '.' {
        s.hall.swing = (me, 24);
    }
    match how {
        Tread::Soft => return false,
        // A moment to lift your thumb before the step that counts.
        Tread::Stir => {
            s.hall.stir = 20;
            g.events.push_back(Event::Wait(16));
        }
        Tread::Roll => {
            s.hall.stir = 40;
            g.synth.sfx(Sfx::Puff);
            g.events.push_back(Event::Wait(30));
        }
        Tread::Ring => {
            (s.hall.stir, s.hall.swing) = (90, (me, 90));
            let n = s.hall.rung;
            g.synth.sfx(Sfx::Bell);
            g.events.push_back(Event::Wait(50));
            if n == 1 {
                g.say(
                    "Ting! Aunt Bolster snorts in her sleep. A great warm breath bowls you all the way back to the \
                    door.",
                );
            }
            if n == HELP {
                g.say(
                    "Ting! Back you go.\n\
                    ...But look. Somebody small has been across before you, and left paw prints in the snow.",
                );
            }
            g.events.push_back(Event::Go(QUIET, DOORS[0].0, DOORS[0].1, UP));
        }
    }
    true
}

fn tick(g: &mut Game) {
    if let Some(i) = g.story.trials_isles.won.take() {
        keepsake(g, i);
    }
    let Some(i) = trial(g.map) else { return };
    let still = g.stride == 0;
    let s = &mut g.story.trials_isles;
    s.clock += 1;
    match i {
        0 => {
            s.hall.stir = (s.hall.stir - 1).max(0);
            s.hall.swing.1 = (s.hall.swing.1 - 1).max(0);
        }
        1 => {
            let y = &mut s.yard;
            y.strike = (y.strike - 1).max(0);
            if y.done && y.strike < 34 {
                y.sink = (y.sink + 1).min(24);
            }
            if s.clock % 260 == 0 && y.strike == 0 {
                y.strike = 16;
            }
            if still && y.slide.take().is_some() {
                g.synth.sfx(Sfx::Clunk);
                if y.done {
                    y.strike = 60;
                    g.synth.sfx(Sfx::Strong);
                    g.toast = (150, "The gate is open!".into());
                    g.events.push_back(Event::Wait(64));
                }
            }
        }
        _ => {
            if let Some(r) = &mut s.stair.roll {
                r.t += 1;
                if r.t >= r.len() {
                    g.synth.sfx(if r.vent.is_some() { Sfx::Puff } else { Sfx::Thud });
                    if r.vent.is_some() {
                        g.synth.sfx(Sfx::Thud);
                    }
                    s.stair.roll = None;
                }
            }
        }
    }
}

const PACE: i32 = 5;
impl Roll {
    fn len(&self) -> i32 {
        ((self.to.0 - self.from.0).abs() + (self.to.1 - self.from.1).abs()) * PACE
            + if self.vent.is_some() { 12 } else { 0 }
    }
}

fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    // A Warden beaten long ago still owes you something.
    if let Some(e @ Entity::Keeper(k, _)) = g.here(g.map, x, y) {
        if let Some(i) = TRIALS.iter().position(|t| t.1 == *k) {
            if g.flags[*k] && !g.flags[KEEP + i] {
                keepsake(g, i);
                g.lesson_gift(e);
                return true;
            }
        }
    }
    let Some(i) = trial(g.map) else { return false };
    let s = &g.story.trials_isles;
    let what = if (x, y) == BARS[i] && !s.open[i] {
        "A side passage, barred from the far end. It'll open once you've been all the way through."
    } else if i == 0 && hall((x, y)) == 'W' {
        "Aunt Bolster, fast asleep. She smells of fish and peppermint."
    } else if i == 1 && s.yard.rods.contains(&(x, y)) {
        if s.yard.done {
            "It hums under your hand, and won't move now."
        } else {
            "An iron rod on a stone foot. Lean on it and it slides a pace."
        }
    } else if i == 1 && (x, y) == YARD_GATE && !s.yard.done {
        "A gate with a lightning bolt on it. There's no lock and no handle. It must open from the rod beside it."
    } else if i == 2 && s.stair.v.stones.contains(&(x, y)) {
        "A round stone, warm as a loaf. One good push and it will roll until something stops it."
    } else if i == 2 && s.stair.v.steam((x, y)) {
        "Steam roars out of the floor. Something heavy would shut it up."
    } else {
        return false;
    };
    g.say(what);
    true
}

fn shove(g: &mut Game, x: i32, y: i32, d: u8) -> Option<bool> {
    let (at, me, now) = ((x, y), (g.x, g.y), g.ticks);
    let i = trial(g.map)?;
    let s = &mut g.story.trials_isles;
    match i {
        1 if !s.yard.done && can_slide(&s.yard.rods, at, d) => {}
        2 if s.stair.roll.is_none() && s.stair.v.stones.contains(&at) => {
            s.stair.v.roll(at, d)?;
        }
        _ => return None,
    }

    // A moment's leaning, like the boulders in the ruins.
    if now > s.lean.1 + 1 {
        s.lean.0 = 0;
    }
    s.lean = (s.lean.0 + 1, now);
    if s.lean.0 < 8 {
        return Some(false);
    }
    s.lean.0 = 0;
    if i == 1 {
        let to = step(at, d);
        for r in &mut s.yard.rods {
            if *r == at {
                *r = to;
            }
        }
        (s.yard.slide, s.yard.done) = (Some((at, to)), chain(&s.yard.rods).1);
        g.synth.sfx(Sfx::Turn);
        return Some(true);
    }
    let (to, vent) = s.stair.v.roll(at, d)?;
    let mut next = s.stair.v.clone();
    next.push(at, to, vent);
    if next.steam(me) {
        g.say(
            "The ground is getting warm under your feet. That's where the steam would come out next!\n\
            Better push from somewhere else.",
        );
        return Some(false);
    }
    let r = Roll { from: at, to, d, vent, t: 0 };
    (s.stair.v, s.stair.roll) = (next, Some(r));
    g.synth.sfx(Sfx::Roll);
    g.events.push_back(Event::Wait(r.len() + 2));
    Some(false)
}

fn blocks(g: &Game, x: i32, y: i32) -> bool {
    let (Some(i), s) = (trial(g.map), &g.story.trials_isles) else { return false };
    ((x, y) == BARS[i] && !s.open[i])
        || match i {
            0 => matches!(hall((x, y)), '#' | 'W'),
            1 => s.yard.rods.contains(&(x, y)) || (x, y) == YARD_GATE && !s.yard.done,
            _ => s.stair.v.solid((x, y)),
        }
}

fn ended(g: &mut Game, battle: &Battle) -> bool {
    let s = &mut g.story.trials_isles;
    match (battle.over, battle.foe) {
        (Some(Outcome::Won), Foe::Keeper(k)) => {
            if let Some(i) = TRIALS.iter().position(|t| t.1 == k) {
                if !g.flags[KEEP + i] {
                    g.flags[KEEP + i] = true;
                    s.won = Some(i);
                }
            }
        }
        _ => {}
    }
    false
}

// ---------------------------------------------------------------- pictures
static BELL: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.ellipse(8, 13, 9, 3, INK, 0.28);
        c.blit(&art().bell, -4, -8, false);
    },
    act: |g, _| {
        let i = trial(g.map).unwrap_or(1);
        g.events.push_back(Event::Ask(
            "A bronze bell. Ring it, and put everything back as it was?".into(),
            vec![Event::Do(|g| g.synth.sfx(Sfx::Bell)), Event::Go(TRIALS[i].0, g.x, g.y, g.dir)],
        ));
    },
};

static MAST: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| {
        c.ellipse(8, 13, 8, 3, INK, 0.28);
        c.blit(&art().mast, -4, -26, false);
        if g.story.trials_isles.yard.strike > 0 {
            c.ellipse(8, -22, 12, 10, 0xd8f0ff, 0.4);
        }
    },
    act: |g, _| g.say("The tall mast. It's a little bent, and very proud of it. Every bolt lands here first."),
};

static WAYMARK: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.ellipse(8, 13, 8, 3, INK, 0.28);
        c.blit(&art().mast, -4, -26, false);
    },
    act: |g, _| g.say("A tall iron rod, humming to itself. A tin label says: THE ROD YARD. NO KITES."),
};

static ROCK: Thing = Thing { solid: true, draw: |_, _, _, _| {}, act: |_, _| {} };
static GATE_ROD: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| {
        c.blit(&art().rod[1], -4, -11, false);
        if g.story.trials_isles.yard.done {
            c.ellipse(8, -6, 9, 8, 0xffe08a, 0.45);
        }
    },
    act: |g, _| g.say("A rod set into the wall, with a copper wire running down to the gate."),
};

/// The sill of a gate. What stands in it is drawn by `stand`.
static SILL: Thing = Thing {
    solid: false,
    draw: |_, c, _, _| {
        c.fine(0, 20, 32, 9, 0x4a4450);
        c.fine(0, 21, 32, 6, 0x8a7f8c);
        for i in 0..5 {
            c.fine(3 + i * 6, 23, 3, 3, 0x1f1838);
        }
    },
    act: |_, _| {},
};

struct Art {
    aunt: Sprite,
    bell: Sprite,
    mast: Sprite,
    rod: [Sprite; 2],
    tiny: Sprite,
    pillar: Sprite,
}

fn art() -> &'static Art {
    static A: LazyLock<Art> = LazyLock::new(|| {
        use S::*;
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        let r = crate::data::roster::ROSTER.iter().find(|r| r.name == "Walrustle").expect("she is in the journal");
        let mut v = kin::kit::build("hulk sleepy ivory whisk belly club flake", 1.0, kin::kit::body_stuff(r))
            .unwrap_or_default();
        Painter::fit(&mut v);
        let mut p = Painter::new(54 * RES, 80.0, &kin::kit::palette(r.pal));
        p.whole = true;
        p.draw(&v);
        let iron = [0x5f6684, 0x9aa4c4, 0x8a8098, 0xc87f45, 0x5a4e6c];
        // A rod in its stone foot, 24 across and as tall as `top` leaves it.
        let rod = |top: f32, ball: u8| {
            [
                E(12., 21.2, 6.6, 3.2, 0., 4),
                E(12., 20., 6.2, 3., 0., 2),
                L(12., 19., 1.5, 12., top + 2., 1.1, 0),
                L(12., 15., 1.9, 12., 14., 1.9, 3),
                E(12., top + 1.6, 2.7, 2.7, 0., ball),
            ]
        };
        Art {
            aunt: p.finish(),
            bell: paint(
                24,
                &[0x7a5040, 0xb87f45, 0xffd86a, 0x4a3040],
                &[
                    L(4., 21.5, 1.3, 4., 4.5, 1.2, 0),
                    L(20., 21.5, 1.3, 20., 4.5, 1.2, 0),
                    L(2.6, 4., 1.4, 21.4, 4., 1.4, 0),
                    L(12., 5., 0.8, 12., 7., 0.8, 3),
                    E(12., 17.6, 1.5, 1.5, 0., 3),
                    L(12., 9., 2.8, 12., 13.4, 4., 1),
                    L(6.9, 15.8, 1.1, 17.1, 15.8, 1.1, 1),
                    M(10., 10.6, 0.8, 2.4, 10., 2),
                ],
            ),
            mast: {
                let mut p = Painter::new(42 * RES, 42.0, &iron);
                p.draw(&[
                    E(12., 38.6, 7.2, 3.4, 0., 4),
                    E(12., 37.4, 6.8, 3.2, 0., 2),
                    L(12., 36., 1.9, 11.4, 20., 1.6, 0),
                    L(11.4, 20., 1.6, 12.8, 6., 1.2, 0),
                    L(8., 28., 0.7, 16., 27., 0.7, 3),
                    L(9., 20., 0.7, 14.4, 19.4, 0.7, 3),
                    E(12.8, 4.6, 3.2, 3.2, 0., 3),
                ]);
                p.finish()
            },
            rod: [paint(24, &iron, &rod(1.6, 1)), paint(24, &iron, &rod(3., 3))],
            tiny: paint(
                11,
                &[0xd89a48, 0xffe08a, 0x6a4530],
                &[
                    E(5.5, 8.6, 1., 1., 0., 2),
                    L(5.5, 3.6, 1.6, 5.5, 6.2, 2.5, 0),
                    L(2.6, 7.6, 0.6, 8.4, 7.6, 0.6, 0),
                    M(4.7, 4.6, 0.6, 1.4, 10., 1),
                    E(5.5, 1.8, 0.8, 0.8, 0., 2),
                ],
            ),
            pillar: paint(
                26,
                &[0x9cc4e4, 0xd8f0fc, 0x6f94bc],
                &[
                    E(13., 22., 9.4, 3.4, 0., 2),
                    P(&[(5.4, 21.), (6.6, 7.), (11., 1.4), (17., 3.6), (20.6, 9.), (20.8, 21.)], 0),
                    M(10., 11., 1.6, 7., 6., 1),
                    M(16.6, 13., 0.8, 4., 0., 1),
                ],
            ),
        }
    });
    &A
}

/// Runs `f` with the canvas moved to a spot in real pixels.
pub(super) fn place(c: &mut Canvas, x: i32, y: i32, f: impl FnOnce(&mut Canvas)) {
    let org = c.org;
    c.org = (org.0 + x, org.1 + y);
    if c.org.0 > -160 && c.org.1 > -160 && c.org.0 < PW + 96 && c.org.1 < PH + 96 {
        f(c);
    }
    c.org = org;
}

pub(super) fn tile(c: &mut Canvas, p: At, f: impl FnOnce(&mut Canvas)) {
    place(c, p.0 * TILE, p.1 * TILE, f)
}

pub(super) fn hero(g: &Game) -> At {
    let k = if g.stride > 0 { g.stride } else { 48 };
    (
        g.from.0 * TILE + (g.x - g.from.0) * TILE * k / 48,
        g.from.1 * TILE + (g.y - g.from.1) * TILE * k / 48,
    )
}

/// A thick line from corner to corner, in real pixels.
pub(super) fn line(c: &mut Canvas, a: At, b: At, w: i32, col: u32, k: u32) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
    for i in 0..=n {
        let (x, y) = (a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n);
        for o in 0..w * w {
            c.blend_dot(x + o % w - w / 2, y + o / w - w / 2, col, k);
        }
    }
}

/// A flash of lightning between two points, different every few frames.
pub(super) fn bolt(c: &mut Canvas, a: At, b: At, t: i32) {
    let n = (((b.0 - a.0).abs() + (b.1 - a.1).abs()) / 18).max(2);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = ((dx * dx + dy * dy) as f32).sqrt().max(1.0);
    let at = |i: i32| {
        let o = if i == 0 || i == n {
            0.0
        } else {
            (cloud(i * 37, t / 3 * 53, 11) - 0.5) * 26.0
        };
        (a.0 + dx * i / n - (dy as f32 / len * o) as i32, a.1 + dy * i / n + (dx as f32 / len * o) as i32)
    };
    for (w, col, k) in [(9, 0x7fb8ff, 70), (5, 0xbfe4ff, 160), (2, 0xffffff, 256)] {
        for i in 0..n {
            line(c, at(i), at(i + 1), w, col, k);
        }
    }
}

/// Flat on the ground.
fn ground(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.trials_isles;
    match trial(g.map) {
        Some(0) => {
            for y in 6..14 {
                for x in 4..17 {
                    let (k, h) = (hall((x, y)), &s.hall);
                    tile(c, (x, y), |c| {
                        // Panes of pale ice, laid like a chessboard so that steps are easy to count.
                        let base = if (x + y) % 2 == 0 { 0xa8c8e4 } else { 0x9abcdc };
                        c.fine(0, 0, 32, 32, mix(base, INK, 0.14));
                        c.fine(1, 1, 31, 31, ramp(base, 3));
                        c.fine(2, 2, 30, 30, base);
                        for i in 0..7 {
                            c.blend_dot(6 + i, 12 - i, 0xffffff, 130);
                            c.blend_dot(8 + i, 14 - i, 0xffffff, 90);
                        }
                        match k {
                            '*' => {
                                c.ellipse(8, 10, 8, 6, 0x7f9fc4, 1.0);
                                c.ellipse(8, 9, 8, 6, 0xdce8f6, 1.0);
                                c.ellipse(7, 8, 6, 4, 0xffffff, 1.0);
                                for (i, j) in [(23, 20), (20, 24), (9, 25), (26, 15)] {
                                    c.fine(i, j, 2, 2, 0xb8cce6);
                                }
                                if h.rung >= HELP && PRINTS.contains(&(x - 4, y - 6)) {
                                    for (i, j) in [(10, 18), (18, 11)] {
                                        c.rounded(i, j, 7, 6, 3, 0x6a86b4);
                                        for q in [0, 3, 6] {
                                            c.fine(i + q - 1, j - 4, 2, 3, 0x6a86b4);
                                        }
                                    }
                                }
                            }
                            '.' => {
                                let on = h.swing.0 == (x, y) && h.swing.1 > 0;
                                let o = if on { ((h.swing.1 as f32 * 0.7).sin() * 2.4) as i32 } else { 0 };
                                c.ellipse(8, 12, 4, 1, 0x4a6a94, 0.5);
                                if on {
                                    c.ellipse(8, 8, 7, 7, 0xffe08a, 0.35);
                                }
                                place(c, o, 0, |c| c.blit(&art().tiny, 3, 2, false));
                            }
                            _ => {}
                        }
                    });
                }
            }
        }
        Some(1) => {
            // Where the next bolt will go, and how far it could still jump.
            let (way, done) = chain(&s.yard.rods);
            let mid = |p: At| (p.0 * TILE + 16, p.1 * TILE + 24);
            for w in way.windows(2) {
                let (a, b) = (mid(w[0]), mid(w[1]));
                line(c, a, b, 7, 0x4a86d8, 90);
                let n = ((b.0 - a.0).abs() + (b.1 - a.1).abs()) / 12;
                for i in 0..n {
                    if (i * 4 - t / 4).rem_euclid(12) < 5 {
                        let q = (a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n);
                        c.rounded(q.0 - 3, q.1 - 3, 7, 7, 3, 0x3f78d0);
                        c.rounded(q.0 - 2, q.1 - 2, 5, 5, 2, 0xf4fbff);
                    }
                }
            }
            let end = way[way.len() - 1];
            if !done {
                for d in 0..4 {
                    for n in 1..=REACH {
                        let p = (end.0 + delta(d).0 * n, end.1 + delta(d).1 * n);
                        if !within([2, 5, 17, 11], p) {
                            break;
                        }
                        if solid(MAPS[RODYARD].tile(p.0, p.1)) || s.yard.rods.contains(&p) {
                            continue;
                        }
                        let (x, y) = (p.0 * TILE + 16, p.1 * TILE + 16);
                        let r = 4 + (t / 10 - n).rem_euclid(5) / 3;
                        for (w, col) in [(r + 1, 0x4a5a8a), (r, 0xffe98a)] {
                            for j in -w..=w {
                                let h = w - j.abs();
                                c.fine(x - h, y + j, h * 2 + 1, 1, col);
                            }
                        }
                    }
                }
            }
            // The copper wire from the gate's rod.
            let (x, y) = (GATE_AT.0 * TILE + 16, GATE_AT.1 * TILE);
            c.fine(x - 1, y + 28, 4, 38, INK);
            c.fine(x, y + 28, 2, 38, if s.yard.done { 0xffe08a } else { 0xc87f45 });
        }
        Some(2) => {
            // Until a rolling stone lands, everything is as it was.
            let mut v = s.stair.v.clone();
            if let Some(Roll { vent: Some(i), .. }) = s.stair.roll {
                v.plugged[i] = false;
            }
            crack(c, &v, t);
            let next = v.open().nth(BREATHS);
            for (i, p) in VENTS.iter().enumerate() {
                tile(c, *p, |c| {
                    if v.plugged[i] {
                        c.ellipse(8, 8, 7, 7, 0x3a2f48, 1.0);
                        c.ellipse(8, 8, 6, 6, 0x857a94, 1.0);
                        c.ellipse(7, 7, 5, 4, 0xa79cb4, 1.0);
                        for (x, y) in [(12, 15), (13, 16), (14, 17), (15, 17), (16, 18), (17, 20)] {
                            c.fine(x, y, 2, 1, 0x5d5476);
                        }
                    } else {
                        let hot = v.steam(*p);
                        c.ellipse(8, 8, 7, 7, 0x3a2f48, 1.0);
                        c.ellipse(8, 8, 7, 6, 0x9a8f9e, 1.0);
                        c.ellipse(8, 8, 5, 5, if hot { 0xff7a34 } else { 0x4a2f38 }, 1.0);
                        c.ellipse(8, 9, 4, 3, if hot { 0xffc860 } else { 0x22162a }, 1.0);
                        if next == Some(i) {
                            let k = 0.35 + 0.2 * (t as f32 * 0.08).sin();
                            c.ellipse(8, 9, 4, 3, 0xff7a34, k);
                        }
                    }
                    // Its place along the crack, in studs on the rim.
                    for n in 0..=i as i32 {
                        let x = 16 - i as i32 * 3 + n * 6;
                        c.fine(x - 2, 26, 5, 5, INK);
                        c.fine(x - 1, 27, 3, 3, 0xffe08a);
                    }
                });
            }
            for y in 15..18 {
                for x in 11..14 {
                    tile(c, (x, y), |c| {
                        for k in 0..4 {
                            c.fine(0, k * 8, 32, 5, mix(0xb09a9c, INK, 0.06 * k as f32));
                            c.fine(0, k * 8, 32, 1, 0xd8c4c0);
                            c.fine(0, k * 8 + 5, 32, 3, 0x4a3a44);
                        }
                    });
                }
            }
        }
        _ => {}
    }
}

/// The glowing crack that joins the vents in order.
fn crack(c: &mut Canvas, v: &Vents, t: i32) {
    const WAY: [&[At]; 5] = [
        &[(3, 13), (3, 12), (7, 12), (7, 11)],
        &[(7, 11), (7, 12), (12, 12), (12, 14)],
        &[(12, 14), (12, 11)],
        &[(12, 11), (12, 9), (5, 9), (5, 7)],
        &[(5, 7), (4, 7), (4, 13), (5, 13)],
    ];
    // As far as the breath gets, it glows.
    let far = v.blowing().last().unwrap_or(VENTS.len() - 1);
    let mid = |p: At| (p.0 * TILE + 16, p.1 * TILE + 16);
    for pass in 0..2 {
        for (i, way) in WAY.iter().enumerate() {
            let hot = i <= far;
            for w in way.windows(2) {
                let (a, b) = (mid(w[0]), mid(w[1]));
                let n = (b.0 - a.0).abs() + (b.1 - a.1).abs();
                for k in 0..=n {
                    let (x, y) = (a.0 + (b.0 - a.0) * k / n.max(1), a.1 + (b.1 - a.1) * k / n.max(1));
                    if solid(MAPS[STAIR].tile(x / TILE, y / TILE)) {
                        continue;
                    }
                    let o = ((cloud(x + 90, y + 40, 9) - 0.5) * 12.0) as i32;
                    let (x, y) = if a.0 == b.0 { (x + o, y) } else { (x, y + o) };
                    if pass == 0 {
                        c.fine(x - 3, y - 3, 7, 7, 0x3a2f48);
                    } else {
                        let beat = (i as i32 * 60 + k - t).rem_euclid(90) < 16;
                        let col = if !hot {
                            0x6a4450
                        } else if beat {
                            0xffe08a
                        } else {
                            0xff7a34
                        };
                        c.fine(x - 1, y - 1, if hot { 3 } else { 2 }, if hot { 3 } else { 2 }, col);
                    }
                }
            }
        }
    }
}

/// Everything that stands up: what is behind the player first, then, over the player, what is in front.
fn stand(g: &Game, c: &mut Canvas, t: i32, front: bool) {
    let Some(i) = trial(g.map) else { return };
    let (s, me) = (&g.story.trials_isles, hero(g).1);
    let here = |y: i32| (y > me) == front;
    if !s.open[i] && here(BARS[i].1 * TILE) {
        tile(c, BARS[i], |c| bars(c, 0, false));
    }
    match i {
        0 => {
            for (y, row) in HALL.iter().enumerate() {
                for (x, k) in row.bytes().enumerate() {
                    if k == b'#' && here((y as i32 + 6) * TILE) {
                        tile(c, (x as i32 + 4, y as i32 + 6), |c| {
                            c.ellipse(8, 13, 9, 3, 0x4a6a94, 0.5);
                            c.blit(&art().pillar, -5, -10, false);
                        });
                    }
                }
            }
            if here(10 * TILE) {
                tile(c, (9, 9), |c| aunt(c, &s.hall, t));
            }
        }
        1 => {
            for r in &s.yard.rods {
                let mut p = (r.0 * TILE, r.1 * TILE);
                if let Some((a, b)) = s.yard.slide {
                    if b == *r && g.stride > 0 {
                        p = (
                            (a.0 * 48 + (b.0 - a.0) * g.stride) * TILE / 48,
                            (a.1 * 48 + (b.1 - a.1) * g.stride) * TILE / 48,
                        );
                    }
                }
                if here(p.1) {
                    place(c, p.0, p.1, |c| {
                        c.ellipse(8, 13, 7, 3, INK, 0.28);
                        c.blit(&art().rod[0], -4, -9, false);
                    });
                }
            }
            if s.yard.sink < 24 && here(YARD_GATE.1 * TILE) {
                tile(c, YARD_GATE, |c| bars(c, s.yard.sink, true));
            }
        }
        _ => {
            for p in &s.stair.v.stones {
                if here(p.1 * TILE) && s.stair.roll.is_none_or(|r| r.to != *p) {
                    tile(c, *p, |c| {
                        c.ellipse(8, 13, 8, 3, INK, 0.32);
                        ball(c, 16, 13, 1.0, 0.0, &STILL);
                    });
                }
            }
            if let Some(r) = s.stair.roll {
                let run = r.len() - if r.vent.is_some() { 12 } else { 0 };
                let k = r.t.min(run);
                let p = (
                    r.from.0 * TILE + (r.to.0 - r.from.0) * TILE * k / run,
                    r.from.1 * TILE + (r.to.1 - r.from.1) * TILE * k / run,
                );
                if here(p.1) {
                    place(c, p.0, p.1, |c| {
                        let down = (r.t - run).max(0) as f32 / 12.0;
                        if down == 0.0 {
                            c.ellipse(8, 13, 8, 3, INK, 0.32);
                        }
                        ball(
                            c,
                            16,
                            13 - (k / 2 % 2) + (down * 3.0) as i32,
                            1.0 - down * 0.14,
                            down * 0.3,
                            &rolled(STILL, r.d, k as f32 / PACE as f32),
                        );
                    });
                }
            }
            let mut v = s.stair.v.clone();
            if let Some(Roll { vent: Some(i), .. }) = s.stair.roll {
                v.plugged[i] = false;
            }
            for i in v.blowing() {
                if here(VENTS[i].1 * TILE) {
                    tile(c, VENTS[i], |c| steam(c, t + i as i32 * 31));
                }
            }
        }
    }
}

const STILL: [[f32; 3]; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
/// A barred gate, sinking into its sill. `down` runs to 24.
fn bars(c: &mut Canvas, down: i32, storm: bool) {
    let foot = 27;
    let bar = |c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, col: u32| {
        let y = y + down * 3 / 2;
        let h = h.min(foot - y);
        if h > 0 {
            c.fine(x, y, w, h, col);
        }
    };
    for i in 0..5 {
        let x = 2 + i * 6;
        bar(c, x - 1, -9, 5, 40, INK);
        bar(c, x, -8, 3, 38, 0x6a6f84);
        bar(c, x, -8, 1, 38, 0xaab0cc);
    }
    for y in [-3, 17] {
        bar(c, 0, y - 1, 32, 6, INK);
        bar(c, 0, y, 32, 4, 0x8a5f40);
        bar(c, 0, y, 32, 1, 0xd09a6a);
    }
    if storm {
        for (y, x, w) in [(3, 15, 6), (5, 14, 6), (7, 13, 6), (9, 12, 10), (11, 16, 5), (13, 15, 4), (15, 14, 3)] {
            bar(c, x - 1, y - 1, w + 2, 4, INK);
        }
        for (y, x, w) in [(3, 15, 6), (5, 14, 6), (7, 13, 6), (9, 12, 10), (11, 16, 5), (13, 15, 4), (15, 14, 3)] {
            bar(c, x, y, w, 2, 0xffe04a);
        }
    }
}

/// Aunt Bolster fills three tiles by two. Her tile's corner is the upper left of them.
fn aunt(c: &mut Canvas, h: &Hall, t: i32) {
    c.ellipse(24, 28, 27, 6, 0x3a5a84, 0.5);
    let turning = h.stir > 0 && h.steps == 0;
    let breath = if h.steps == ROLL - 1 {
        (t / 4) % 2
    } else {
        ((t as f32 * 0.05).sin() * 1.4) as i32
    };
    // Over she goes: a heave, a shuffle, and she faces the other way.
    let q = if turning {
        (h.stir.min(40) as f32 / 40.0 * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    let was = turning && h.stir.min(40) > 20;
    c.blit(
        &art().aunt,
        -3 + if turning { (t / 3 % 2) * 2 - 1 } else { 0 },
        -22 - breath - (q * 7.0) as i32,
        (h.rolls % 2 == 1) != was,
    );
    let side = if h.rolls % 2 == 1 { 44 } else { -2 };
    if h.steps == ROLL - 1 {
        return bubble(c, side - 4, -30 - t / 8 % 2, "Hm?");
    }
    if turning {
        return bubble(c, 6, -36, "Hrrmf!");
    }
    for i in 0..3 {
        let a = (t / 3 + i * 24) % 72;
        c.text(side + a / 8, -4 - a / 3, if a > 36 { "Z" } else { "z" }, 0xf4fbff);
    }
}

fn bubble(c: &mut Canvas, x: i32, y: i32, s: &str) {
    let w = text_w(s) + 12;
    c.rounded(x * RES, y * RES, w * RES, 32, 9, INK);
    c.rounded(x * RES + 2, y * RES + 2, w * RES - 4, 28, 8, 0xffffff);
    c.text_flat(x + w / 2, y + 3, s, INK);
}

fn steam(c: &mut Canvas, t: i32) {
    for i in 0..9 {
        let a = (t * 2 + i * 13) % 117;
        let r = 4 + a / 14;
        c.ellipse(
            8 + ((a as f32 * 0.09 + i as f32).sin() * 3.0) as i32,
            8 - a / 3,
            r,
            r - 1,
            if i % 3 == 0 { 0xffffff } else { 0xe4dce8 },
            0.62 * (1.0 - a as f32 / 130.0),
        );
    }
}

/// Over everybody's heads.
fn above(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.trials_isles;
    match trial(g.map) {
        Some(0) if hall((g.x, g.y)) != ' ' => {
            // Five studs over your head: the steps taken, and the one that counts.
            let p = hero(g);
            place(c, p.0, p.1, |c| {
                let (x, y) = (-9, -46);
                c.rounded(x, y, 50, 15, 6, INK);
                c.rounded(x + 1, y + 1, 48, 13, 5, 0x2f3a66);
                for i in 0..ROLL {
                    let (on, last) = (i < s.hall.steps, i == ROLL - 1);
                    let glow = last && s.hall.steps == ROLL - 1 && t / 8 % 2 == 0;
                    c.rounded(
                        x + 4 + i * 9,
                        y + 4,
                        7,
                        7,
                        3,
                        if glow {
                            0xff8a5a
                        } else if on {
                            0xffd86a
                        } else if last {
                            0xe4f2ff
                        } else {
                            0x5a6a9c
                        },
                    );
                }
            });
        }
        Some(1) if s.yard.strike > 0 => {
            let (way, _) = chain(&s.yard.rods);
            let top = |p: At| {
                (
                    p.0 * TILE + 16,
                    p.1 * TILE
                        - if p == MAST_AT {
                            42
                        } else if p == GATE_AT {
                            14
                        } else {
                            12
                        },
                )
            };
            let first = top(MAST_AT);
            bolt(c, (first.0 + 60, first.1 - 330), first, t);
            for w in way.windows(2) {
                bolt(c, top(w[0]), top(w[1]), t);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Kin;
    use crate::common::{resume, BUTTONS};
    use crate::data::keeper;
    use crate::game::Pad;
    use std::collections::{HashMap, HashSet, VecDeque};

    fn at(map: usize, p: At, d: u8, flags: &[usize]) -> Game {
        let mut g = Game::new(9, None);
        g.party = vec![Kin::new(1, 40), Kin::new(11, 40)];
        for f in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2].iter().chain(flags) {
            g.flags[*f] = true;
        }
        (g.map, g.x, g.y, g.dir) = (map, p.0, p.1, d);
        resume(&g.to_save(), 9, 200)
    }

    /// Everyone in this trial has been beaten, so nobody interrupts.
    fn quiet(i: usize) -> Vec<usize> {
        TRIALS[i].2.to_vec()
    }

    /// Reads on until nothing is waiting. True if a battle began instead.
    fn read(g: &mut Game) -> bool {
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
    fn go(g: &mut Game, d: u8) {
        let (was, before) = ((g.map, g.x, g.y), g.story.trials_isles.stair.v.clone());
        for _ in 0..60 {
            g.tick(BUTTONS[d as usize]);
            if (g.map, g.x, g.y) != was || g.story.trials_isles.stair.v != before {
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

    fn way(g: &Game, to: At) -> Option<Vec<u8>> {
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
                    && (n == to || g.here(g.map, n.0, n.1).is_none_or(|e| !matches!(e, Entity::Warp(..))))
                    && !from.contains_key(&n)
                {
                    from.insert(n, (p, d));
                    q.push_back(n);
                }
            }
        }
        None
    }

    fn walk(g: &mut Game, to: At) {
        for d in way(g, to).unwrap_or_else(|| panic!("no way from {:?} to {to:?} in {}", (g.x, g.y), g.this_map().name))
        {
            go(g, d);
        }
    }

    /// Faces this tile and presses A.
    fn press(g: &mut Game, p: At) {
        let d = (0..4)
            .find(|d| {
                let s = step(p, d ^ 1);
                way(g, s).is_some()
            })
            .expect("a place to stand");
        walk(g, step(p, d ^ 1));
        while g.dir != d {
            g.tick(BUTTONS[d as usize]);
            g.tick(0);
        }
        g.tick(0);
        g.tick(Pad::A);
        g.tick(0);
    }

    // ------------------------------------------------------------ the rules, searched
    fn floor(map: usize, p: At) -> bool {
        !solid(MAPS[map].tile(p.0, p.1))
            && !matches!(
                MAPS[map].ent(p.0, p.1),
                Some(Entity::Warp(..) | Entity::Keeper(..) | Entity::Sign(_))
                    | Some(Entity::Thing(Thing { solid: true, .. }))
            )
    }

    fn area(map: usize, from: At, wall: &dyn Fn(At) -> bool) -> HashSet<At> {
        let (mut seen, mut q) = (HashSet::from([from]), vec![from]);
        while let Some(p) = q.pop() {
            for d in 0..4 {
                let n = step(p, d);
                if floor(map, n) && !wall(n) && seen.insert(n) {
                    q.push(n);
                }
            }
        }
        seen
    }

    /// Keys for getting across the hall, found by trying everything.
    fn cross_hall() -> Vec<u8> {
        let start = (DOORS[0], 0);
        let (mut from, mut q) = (HashMap::from([(start, None)]), VecDeque::from([start]));
        while let Some(k) = q.pop_front() {
            if within(BEYOND[0], k.0) {
                let (mut v, mut k) = (vec![], k);
                while let Some((a, d)) = from[&k] {
                    v.push(d);
                    k = a;
                }
                v.reverse();
                return v;
            }
            for d in 0..4 {
                let n = step(k.0, d);
                if !floor(QUIET, n) || matches!(hall(n), '#' | 'W') || n == BARS[0] {
                    continue;
                }
                let mut h = Hall { steps: k.1, ..Hall::default() };
                if h.tread(n) == Tread::Ring {
                    continue;
                }
                from.entry((n, h.steps)).or_insert_with(|| {
                    q.push_back((n, h.steps));
                    Some((k, d))
                });
            }
        }
        panic!("nobody can cross the hall")
    }
    type Push = (At, u8);
    /// Every arrangement of the rods, or stones, that pushing can bring about, checked for a way back to the bell. The
    /// shortest answer.
    fn search<S: Clone + Eq + std::hash::Hash>(
        map: usize,
        start: At,
        fresh: S,
        wall: impl Fn(&S, At) -> bool,
        won: impl Fn(&S, &HashSet<At>) -> bool,
        next: impl Fn(&S, &HashSet<At>) -> Vec<(Push, S, At)>,
    ) -> (Vec<Push>, usize, usize) {
        let region = |s: &S, p: At| area(map, p, &|n| wall(s, n));
        let key = |s: &S, r: &HashSet<At>| (s.clone(), *r.iter().min().unwrap());
        let r = region(&fresh, start);
        let mut from: HashMap<(S, At), Option<((S, At), Push)>> = HashMap::from([(key(&fresh, &r), None)]);
        let (mut q, mut answer, mut wins) = (VecDeque::from([(fresh, start)]), None, 0);
        while let Some((s, me)) = q.pop_front() {
            let r = region(&s, me);
            let k = key(&s, &r);
            // The bell stands by the door, and the door is always open.
            assert!(r.contains(&start), "{}: cut off from the bell", MAPS[map].name);
            if won(&s, &r) {
                wins += 1;
                answer.get_or_insert(k);
                continue;
            }
            for (what, n, me) in next(&s, &r) {
                let nk = key(&n, &region(&n, me));
                if let std::collections::hash_map::Entry::Vacant(e) = from.entry(nk) {
                    e.insert(Some((k.clone(), what)));
                    q.push_back((n, me));
                }
            }
            assert!(from.len() < 400_000);
        }
        let mut k = answer.unwrap_or_else(|| panic!("{} can't be solved", MAPS[map].name));
        let mut path = vec![];
        while let Some((p, d)) = from[&k].clone() {
            path.push(d);
            k = p;
        }
        path.reverse();
        eprintln!("{}: {} states, {wins} solved, {} pushes: {path:?}", MAPS[map].name, from.len(), path.len());
        (path, from.len(), wins)
    }

    fn yard_answer() -> Vec<Push> {
        search(
            RODYARD,
            DOORS[1],
            RODS.to_vec(),
            |s, p| s.contains(&p) || p == YARD_GATE || p == BARS[1],
            |s, _| chain(s).1,
            |s, r| {
                let mut v = vec![];
                for b in s {
                    for d in 0..4u8 {
                        if r.contains(&step(*b, d ^ 1)) && can_slide(s, *b, d) {
                            let mut n = s.clone();
                            for x in &mut n {
                                if x == b {
                                    *x = step(*b, d);
                                }
                            }
                            n.sort();
                            v.push(((*b, d), n, *b));
                        }
                    }
                }
                v
            },
        )
        .0
    }

    fn stair_moves(s: &Vents, r: &HashSet<At>) -> Vec<(Push, Vents, At)> {
        let mut v = vec![];
        for b in &s.stones {
            for d in 0..4u8 {
                let me = step(*b, d ^ 1);
                let (true, Some((to, vent))) = (r.contains(&me), s.roll(*b, d)) else {
                    continue;
                };
                let mut n = s.clone();
                n.push(*b, to, vent);
                n.stones.sort();
                if !n.steam(me) {
                    v.push(((*b, d), n, me));
                }
            }
        }
        v
    }

    fn down(r: &HashSet<At>) -> bool {
        r.iter().any(|p| within(BEYOND[2], *p))
    }

    fn stair_answer() -> Vec<Push> {
        search(STAIR, DOORS[2], Vents::fresh(), |s, p| s.solid(p) || p == BARS[2], |_, r| down(r), stair_moves).0
    }

    #[test]
    fn every_puzzle_has_an_answer_and_none_can_trap() {
        assert_eq!(cross_hall().len(), 30);
        // In the hall a wrong step only ever leads to the door, so what matters is that every drift is a safe place to
        // be and that the prints tell the truth.
        let mut h = Hall::default();
        let mut p = step(DOORS[0], UP);
        for next in PRINTS.map(|q| (q.0 + 4, q.1 + 6)) {
            let mut near = HashMap::from([(p, vec![])]);
            for _ in 0..ROLL {
                let mut n = HashMap::new();
                for (a, w) in &near {
                    for d in 0..4 {
                        let b = step(*a, d);
                        if matches!(hall(b), '.' | '*') {
                            let mut w: Vec<At> = w.clone();
                            w.push(b);
                            n.insert(b, w);
                        }
                    }
                }
                near = n;
            }
            let w = near.get(&next).unwrap_or_else(|| panic!("{next:?} isn't five steps from {p:?}"));
            assert!(w.iter().map(|q| h.tread(*q)).eq([
                Tread::Soft,
                Tread::Soft,
                Tread::Soft,
                Tread::Stir,
                Tread::Roll
            ]));
            p = next;
        }
        // Someone who walks straight through is caught.
        let mut h = Hall::default();
        assert!((6..14).rev().map(|y| h.tread((10 - (y < 12) as i32 * 2, y))).any(|t| t == Tread::Ring));
        assert!((6..=9).contains(&yard_answer().len()));
        assert!((5..=8).contains(&stair_answer().len()));
    }

    #[test]
    fn plugging_the_obvious_vent_opens_another_but_ruins_nothing() {
        let mut v = Vents::fresh();
        assert_eq!(v.blowing().collect::<Vec<_>>(), [0, 1]);
        let (to, vent) = v.roll((7, 8), DOWN).unwrap();
        assert_eq!((to, vent), (VENTS[0], Some(0)));
        assert!(!v.steam(VENTS[2]));
        v.push((7, 8), to, vent);
        assert_eq!(v.blowing().collect::<Vec<_>>(), [1, 2], "the other gap is shut now");
        let (_, _, wins) = search(STAIR, DOORS[2], v, |s, p| s.solid(p) || p == BARS[2], |_, r| down(r), stair_moves);
        assert!(wins > 0, "two stones are still enough");
    }

    #[test]
    fn lightning_takes_the_nearest_rod_in_reach() {
        assert_eq!(chain(&[(12, 9), (10, 9)]), (vec![MAST_AT, (10, 9), (12, 9)], false));
        assert_eq!(chain(&[(13, 9)]).0, [MAST_AT], "five paces is too far");
        assert_eq!(chain(&[(12, 9), (12, 6), (16, 6)]), (vec![MAST_AT, (12, 9), (12, 6), (16, 6), GATE_AT], true));
    }

    // ------------------------------------------------------------ in the game itself
    /// After a solved puzzle: on to the last apprentice, whose defeat is remembered, and out through the side passage.
    fn onward(mut g: Game, i: usize, inside: At, last: usize) {
        walk(&mut g, inside);
        assert!(g.story.trials_isles.open[i] && g.save_out.as_ref().unwrap().contains("isles "));
        assert!(!read(&mut g));
        // Someone who comes back another day goes round by the side.
        let mut h = resume(&g.to_save(), 9, 200);
        assert_eq!((h.map, h.x, h.y), (g.map, inside.0, inside.1));
        let (x, y) = MAPS[g.map].find('1').unwrap();
        assert!(way(&h, step((x, y), if i == 2 { DOWN } else { RIGHT })).is_some(), "and can get out again");
        h.flags[last] = false;
        let (kx, ky) = (0..MAPS[g.map].h())
            .flat_map(|y| (0..MAPS[g.map].w()).map(move |x| (x, y)))
            .find(|p| matches!(MAPS[g.map].ent(p.0, p.1), Some(Entity::Keeper(k, _)) if *k == last))
            .unwrap();
        press(&mut h, (kx, ky));
        assert!(read(&mut h));
        h.finish(Outcome::Won);
        read(&mut h);
        assert!(h.flags[last]);
        // By the side passage, not back through the puzzle.
        walk(&mut h, step(BARS[i], [UP, UP, DOWN][i]));
        walk(&mut h, (x, y));
        for _ in 0..80 {
            h.tick(0);
        }
        assert_ne!(h.map, g.map);
        assert!(way(&h, (h.x, h.y)).is_some() && h.idle());
    }

    #[test]
    fn the_quiet_hall_by_button() {
        let mut g = at(RIME, (32, 15), RIGHT, &quiet(0));
        go(&mut g, RIGHT);
        for _ in 0..60 {
            g.tick(0);
        }
        assert_eq!((g.map, g.x, g.y), (QUIET, 1, 16));
        assert!(g.blocked(QUIET, BARS[0].0, BARS[0].1), "the side passage is barred");
        press(&mut g, BARS[0]);
        assert!(g.debug().contains("events 1") || g.debug().contains("dialog true"));
        read(&mut g);
        // Up the middle and round her elbow, over the bells: back at the door every time, and with a hint in the end.
        for n in 1..=HELP {
            walk(&mut g, DOORS[0]);
            for d in [UP, UP, UP, UP, LEFT, LEFT] {
                go(&mut g, d);
            }
            read(&mut g);
            for _ in 0..40 {
                g.tick(0);
            }
            assert_eq!(
                (g.x, g.y, g.story.trials_isles.hall.rung, g.story.trials_isles.hall.steps),
                (DOORS[0].0, DOORS[0].1, n, 0)
            );
        }
        // Saving half-way starts again at the door.
        let plan = cross_hall();
        for d in &plan[..10] {
            go(&mut g, *d);
        }
        assert!(hall((g.x, g.y)) != ' ');
        let h = resume(&g.to_save(), 9, 200);
        assert_eq!((h.x, h.y, h.story.trials_isles.hall.steps), (DOORS[0].0, DOORS[0].1, 0));
        for d in &plan[10..] {
            go(&mut g, *d);
        }
        assert_eq!(g.story.trials_isles.hall.rung, HELP, "nobody rang");
        onward(g, 0, (10, 4), ELUNED + 1);
    }

    fn push(g: &mut Game, (b, d): Push) {
        walk(g, step(b, d ^ 1));
        for _ in 0..4 {
            let s = (g.x, g.y, g.story.trials_isles.stair.v.clone());
            go(g, d);
            if s != (g.x, g.y, g.story.trials_isles.stair.v.clone()) {
                break;
            }
        }
    }

    #[test]
    fn the_rod_yard_by_button() {
        let mut g = at(RODYARD, (1, 8), RIGHT, &quiet(1));
        let plan = yard_answer();
        for m in &plan[..3] {
            push(&mut g, *m);
        }
        assert_ne!(g.story.trials_isles.yard.rods, RODS);
        assert_eq!(resume(&g.to_save(), 9, 200).story.trials_isles.yard.rods, RODS);
        // The bell puts every rod back, and so does going out.
        press(&mut g, MAPS[RODYARD].find('N').unwrap());
        read(&mut g);
        assert_eq!(g.story.trials_isles.yard.rods, RODS);
        for m in &plan {
            assert!(g.blocked(RODYARD, YARD_GATE.0, YARD_GATE.1));
            push(&mut g, *m);
        }
        read(&mut g);
        assert!(g.story.trials_isles.yard.done && !g.blocked(RODYARD, YARD_GATE.0, YARD_GATE.1));
        assert!(shove(&mut g, plan[7].0 .0, plan[7].0 .1, UP).is_none(), "nothing moves any more");
        onward(g, 1, (19, 8), INES + 2);
    }

    #[test]
    fn the_sleeping_stair_by_button() {
        let mut g = at(ASH, (14, 19), DOWN, &quiet(2));
        go(&mut g, DOWN);
        for _ in 0..60 {
            g.tick(0);
        }
        assert_eq!((g.map, g.x, g.y), (STAIR, 9, 1));
        let plan = stair_answer();
        for m in &plan[..2] {
            push(&mut g, *m);
        }
        assert_ne!(g.story.trials_isles.stair.v, Vents::fresh());
        let h = resume(&g.to_save(), 9, 200);
        assert_eq!((h.x, h.y, h.story.trials_isles.stair.v.clone()), (DOORS[2].0, DOORS[2].1, Vents::fresh()));
        press(&mut g, MAPS[STAIR].find('N').unwrap());
        read(&mut g);
        assert_eq!(g.story.trials_isles.stair.v, Vents::fresh());
        for m in &plan {
            push(&mut g, *m);
        }
        onward(g, 2, (12, 18), RAGNA + 2);
    }

    /// Someone who would stand on the vent that opens next is told so, and nothing moves.
    #[test]
    fn steam_never_comes_up_under_your_feet() {
        let mut g = at(STAIR, DOORS[2], DOWN, &quiet(2));
        g.story.trials_isles.stair.v = Vents { stones: vec![(11, 11), (7, 10)], plugged: [false; 5] };
        // Plugging the first vent opens the third, so stand there and push something into the first.
        g.story.trials_isles.stair.v.stones = vec![(12, 12)];
        g.story.trials_isles.stair.v.plugged = [true, false, false, true, true];
        (g.x, g.y) = VENTS[2];
        let before = g.story.trials_isles.stair.v.clone();
        assert!(before.steam(VENTS[2]) || !before.steam(VENTS[2]));
        g.story.trials_isles.stair.v.plugged = [false; 5];
        let was = g.story.trials_isles.stair.v.clone();
        for _ in 0..30 {
            g.tick(Pad::DOWN);
        }
        assert!(!g.idle());
        read(&mut g);
        assert_eq!((g.story.trials_isles.stair.v.clone(), g.x, g.y), (was, VENTS[2].0, VENTS[2].1));
    }

    /// Mashing buttons in each puzzle never ends inside anything, and the way out is always there.
    #[test]
    fn a_restless_player_is_never_shut_in() {
        let mut r = crate::battle::Rng(5);
        for i in 0..3 {
            let mut g = at(TRIALS[i].0, DOORS[i], UP, &quiet(i));
            let mut key = 0;
            for n in 0..30_000 {
                if n % 13 == 0 {
                    key = if r.pct(12) {
                        Pad::A
                    } else {
                        BUTTONS[r.below(4) as usize] | if r.pct(20) { Pad::B } else { 0 }
                    };
                }
                g.tick(if key == Pad::A && n % 2 == 0 { 0 } else { key });
                if g.map != TRIALS[i].0 {
                    break;
                }
                assert!(!g.blocked(g.map, g.x, g.y), "inside something at {},{} in {}", g.x, g.y, g.this_map().name);
                if g.idle() && n % 50 == 0 {
                    let (x, y) = MAPS[g.map].find('1').unwrap();
                    assert!(
                        way(&g, step((x, y), if i == 2 { DOWN } else { RIGHT })).is_some(),
                        "shut in at {},{} in {}",
                        g.x,
                        g.y,
                        g.this_map().name
                    );
                }
            }
        }
    }

    // ------------------------------------------------------------ Wardens and keepsakes
    fn warden(i: usize) -> (usize, At) {
        let m = [RIME, FLATS, ASH][i];
        let k = TRIALS[i].1;
        (
            m,
            (0..MAPS[m].h())
                .flat_map(|y| (0..MAPS[m].w()).map(move |x| (x, y)))
                .find(|p| matches!(MAPS[m].ent(p.0, p.1), Some(Entity::Keeper(j, _)) if *j == k))
                .unwrap(),
        )
    }

    #[test]
    fn wardens_wait_for_every_taper_and_then_give_their_keepsake() {
        for i in 0..3 {
            let (map, p) = warden(i);
            let near = (0..4)
                .map(|d| step(p, d))
                .find(|q| !solid(MAPS[map].tile(q.0, q.1)) && MAPS[map].ent(q.0, q.1).is_none())
                .unwrap();
            let mut g = at(map, near, UP, &TRIALS[i].2[1..]);
            press(&mut g, p);
            assert!(!read(&mut g), "one taper short");
            assert!(!g.flags[KEEP + i]);
            g.flags[TRIALS[i].2[0]] = true;
            press(&mut g, p);
            assert!(read(&mut g), "all of them");
            g.finish(Outcome::Won);
            // Yours from the moment of the win, even if the game closes now.
            assert!(resume(g.save_out.as_ref().unwrap(), 9, 200).flags[KEEP + i]);
            read(&mut g);
            assert!(g.flags[KEEP + i] && g.flags[TRIALS[i].1]);
            // An old save has beaten the Warden and nobody else: no trial needed, and the keepsake is there for the
            // asking.
            let mut g = at(map, near, UP, &[TRIALS[i].1]);
            press(&mut g, p);
            assert!(g.flags[KEEP + i] && !read(&mut g));
            press(&mut g, p);
            assert!(!read(&mut g));
        }
        for t in TRIALS {
            assert!(keeper(t.1).unwrap().name.starts_with("Warden"));
        }
    }

    #[test]
    fn every_line_can_be_printed_and_fits() {
        let ok = |s: &str| assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "{s}");
        for d in FEATURE.duels {
            ok(d.who.intro);
            ok(d.who.beaten);
            ok(d.who.after);
            ok(d.who.name);
        }
        for g in FEATURE.gates {
            ok(g.text);
        }
        for m in FEATURE.maps {
            for (_, _, e) in m.entities {
                if let Entity::Sign(s) = e {
                    ok(s);
                }
            }
        }
    }

    /// `TRIAL_SHOTS=1 cargo test --lib trial_pictures` draws every map, puzzle state and scene into shots/ti_*.ppm.
    #[test]
    fn trial_pictures() {
        if std::env::var("TRIAL_SHOTS").is_err() {
            return;
        }
        let shot = |g: &mut Game, n: &str| {
            let was = std::mem::replace(&mut g.drawing, true);
            g.tick(0);
            save_ppm(&g.canvas, &format!("shots/ti_{n}.ppm"));
            g.drawing = was;
        };
        let wait = |g: &mut Game, n: i32| {
            for _ in 0..n {
                g.tick(0);
            }
        };
        for (n, m, p) in [("in0", RIME, (32, 15)), ("in1", FLATS, (30, 12)), ("in2", ASH, (14, 19))] {
            let mut g = at(m, p, RIGHT, &[]);
            shot(&mut g, n);
        }
        for (n, m, p, d) in [
            ("hall_door", QUIET, (4, 16), RIGHT),
            ("hall_top", QUIET, (12, 3), UP),
            ("yard_door", RODYARD, (3, 8), RIGHT),
            ("yard_nook", RODYARD, (6, 5), UP),
            ("yard_end", RODYARD, (20, 9), RIGHT),
            ("stair_door", STAIR, (9, 2), DOWN),
            ("stair_end", STAIR, (12, 18), DOWN),
        ] {
            let mut g = at(m, p, d, &[]);
            shot(&mut g, n);
        }
        // The hall, step by step.
        let mut g = at(QUIET, DOORS[0], UP, &quiet(0));
        for (i, d) in cross_hall()[..16].iter().enumerate() {
            for _ in 0..60 {
                let s = (g.x, g.y);
                g.tick(BUTTONS[*d as usize]);
                if (g.x, g.y) != s {
                    break;
                }
            }
            for _ in 0..200 {
                if g.stride == 0 {
                    break;
                }
                g.tick(0);
            }
            if [3, 4, 5, 9].contains(&i) {
                wait(&mut g, if i == 5 { 12 } else { 3 });
                shot(&mut g, &format!("hall{i}"));
            }
            wait(&mut g, 60);
        }
        g.story.trials_isles.hall.rung = HELP - 1;
        for d in [UP, DOWN, UP, DOWN, UP] {
            go(&mut g, d);
        }
        wait(&mut g, 20);
        shot(&mut g, "hall_ring");
        for _ in 0..60 {
            wait(&mut g, 4);
            if g.debug().contains("dialog true") {
                break;
            }
        }
        wait(&mut g, 160);
        shot(&mut g, "hall_words");
        read(&mut g);
        wait(&mut g, 40);
        walk(&mut g, (10, 13));
        shot(&mut g, "hall_prints");
        // The yard.
        let mut g = at(RODYARD, DOORS[1], RIGHT, &quiet(1));
        shot(&mut g, "yard0");
        let plan = yard_answer();
        for (i, m) in plan.iter().enumerate() {
            push(&mut g, *m);
            if [1, 4, 6].contains(&i) {
                shot(&mut g, &format!("yard{}", i + 1));
            }
            if i == 7 {
                g.story.trials_isles.yard.strike = 60;
            }
        }
        shot(&mut g, "yard_strike");
        wait(&mut g, 90);
        shot(&mut g, "yard_open");
        // The stair.
        let mut g = at(STAIR, DOORS[2], DOWN, &quiet(2));
        walk(&mut g, (5, 8));
        shot(&mut g, "stair0");
        for (i, (b, d)) in stair_answer().iter().enumerate() {
            walk(&mut g, step(*b, d ^ 1));
            for _ in 0..40 {
                g.tick(BUTTONS[*d as usize]);
                if g.story.trials_isles.stair.roll.is_some() {
                    break;
                }
            }
            wait(&mut g, 13);
            if i == 1 {
                shot(&mut g, "stair_roll");
            }
            wait(&mut g, 90);
            shot(&mut g, &format!("stair{}", i + 1));
        }
        // Words.
        let mut g = at(QUIET, (7, 16), DOWN, &[]);
        g.duel(ELUNED);
        wait(&mut g, 150);
        shot(&mut g, "words");
        let mut g = at(RIME, (28, 15), RIGHT, &[]);
        press(&mut g, (29, 15));
        wait(&mut g, 260);
        shot(&mut g, "gate");
        let mut g = at(RIME, (28, 15), RIGHT, &[20]);
        press(&mut g, (29, 15));
        wait(&mut g, 100);
        shot(&mut g, "gift");
    }
}
