//! The last four legends, and Stillwick (docs/STORY.md section 6).
//! Flags 96 to 99, already in use, and 241. Nooks 76 to 79. Markers on old maps: `+ -`. Nothing here is saved but the
//! flags.
//!
//! How a legend fits together, and everything they share, is in legends_a.rs. Here are the lairs, their puzzles and the
//! tricks. Each puzzle has rules without any drawing (`Rods`, `Vents`, `Clock`, `Thread`), so that the tests can search
//! them. Stillwick has no lair: it is one of the lamp posts in Wickhollow (`POSTS`), and hides there until the Long
//! Watch is won.
use super::legends_a::{arch, step, waits, wheel, within, At, Clue, Legend, HOME, STONE};
use super::trials_isles::{bolt, hero, line, place, tile};
use super::{Feature, Patch, Trick};
use crate::battle::{Action, Battle, Foe, Kin, Outcome, Rng, Step};
use crate::data::*;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::flags::{legends_b::*, nooks::legends_b as nooks, watch::WON as WATCH};
use crate::game::{Event, Game};
use crate::world::maps::*;
use crate::world::tiles::{cloud, P as TILE};
use std::collections::HashSet;
use std::sync::LazyLock;

/// What this chunk remembers between frames. None of it is saved: every puzzle starts afresh.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    rods: Rods,
    vents: Vents,
    clock: Clock,
    thread: Thread,
    hum: Hum,
    /// Stillwick has been struck at, and is a lamp post until the player has left the village.
    shy: bool,
    /// Frames since the way in this lair was opened.
    open: i32,
}

// ---------------------------------------------------------------- legends
/// Their journal pages: see the top of legends_a.rs.
pub static LEGENDS: &[Legend] = &[
    Legend {
        id: 5,
        after: F_BEACON,
        kin: 252,
        level: 35,
        flag: THUNDRAUGHT,
        lair: BREATHROCK,
        room: [4, 1, 16, 13],
        door: (2, 11),
        seat: HOME,
        meets:
            "It looks down at you along its beak. All around, the wind stops, as if somebody had asked it a question.",
        tale: "Every storm there ever was is one breath of this bird, drawn in and let slowly out. Fine days are \
            when it's thinking.",
        clues: [
            Clue {
                map: FLATS,
                mark: 'B',
                say: "There's one storm I can't count. It breathes in, and that's quiet. Then it breathes out. If \
                    you're not holding on to something by then, you're in the next field.",
                note: "Tolla: it breathes in, then out. Hold on for the second.",
            },
            Clue {
                map: FLATS,
                mark: 'A',
                say: "Follow the big feathers east, down at the south end. There are rods up there that take turns. \
                    Blue ones stand up when it breathes in, gold ones when it breathes out.",
                note: "Cass: feathers lead east, and the rods up there take turns.",
            },
            Clue {
                map: LOW,
                mark: '8',
                say: "The one on the Flats is loveliest just after it has breathed out. It's got no puff left to be \
                    proud with.",
                note: "Low Harbour: ask it just after it has breathed out.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 6,
        after: F_BEACON,
        kin: 251,
        level: 37,
        flag: CALDERON,
        lair: TEMPER,
        room: [2, 1, 17, 16],
        door: (9, 18),
        seat: HOME,
        meets: "It breathes smoke through its nose, slowly, the way you do when you're counting to ten. It has got \
            as far as six.",
        tale: "The mountain has a dreadful temper. Long ago this bull offered to hold it for a moment. Nobody has \
            come to take it back.",
        clues: [
            Clue {
                map: ASH,
                mark: 'B',
                say: "The agreement? Something in the north-west corner holds the mountain's temper, so that the \
                    mountain needn't. I only do the paperwork. Don't rile it.",
                note: "Cole: it holds the mountain's temper, up in the north-west.",
            },
            Clue {
                map: ASH,
                mark: 'A',
                say: "I tried stopping up a vent once. It came out of my boots. You don't stop a mountain, you ease \
                    it. Ten sparks' worth, my gran said, and not one more.",
                note: "Dov: ease the mountain by ten sparks, and not one more.",
            },
            Clue {
                map: DOWNS,
                mark: 'F',
                say: "The worst temper on the isles is only ever lent to its owner. Great blows stir it up. Little \
                    ones calm it down, like patting a horse.",
                note: "An old hand: great blows stir it. Little ones calm it.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 7,
        after: F_BEACON,
        kin: 254,
        level: 38,
        flag: CHRONOCOG,
        lair: ELEVEN,
        room: [2, 1, 17, 16],
        door: (9, 18),
        seat: HOME,
        meets: "Something inside it goes tick. It hasn't said that to anybody in a hundred years, and it looks a \
            little shy about it.",
        tale: "Somebody wound it up once, at the very beginning, and said, 'Back in a minute.' It has been keeping \
            that minute safe.",
        clues: [
            Clue {
                map: FOUNDRY,
                mark: 'B',
                say: "",
                note: "Hetta: the great clock is only waiting to be asked the time.",
            },
            Clue {
                map: FOUNDRY,
                mark: 'A',
                say: "That clock has a verse on it, one line for every hand. My uncle stood there guessing for a \
                    week. He never thought to count the lamps.",
                note: "Jory: one line of verse for every hand. Count the lamps.",
            },
            Clue {
                map: LOW,
                mark: '6',
                say: "I raced a big brass fellow round the harbour once. I was winning, too. On the fifth lap he \
                    wound himself back to the second. So get your lead in early.",
                note: "A sailor: on the fifth it winds back to the second. Lead early.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 8,
        after: F_BEACON,
        kin: 255,
        level: 45,
        flag: STARWARDEN,
        lair: FIRSTSTAR,
        room: [3, 1, 15, 17],
        door: (9, 19),
        seat: HOME,
        meets: "It has been watching your lantern come up the hill for some time. It turns down its own light a \
            little, to be polite.",
        tale: "The dark was here first, and it had nobody to talk to. So this one lit a star, and sat down beside \
            it, and said hello.",
        clues: [
            Clue {
                map: STAR,
                mark: 'A',
                say: "",
                note: "Wyn: something keeps watch at the top of the crater.",
            },
            Clue {
                map: STAR,
                mark: 'B',
                say: "I walk the old star pictures in my sleep. One star after the next, along the lines, and never \
                    over my own thread. It snaps, you see. And then I wake up in the pond.",
                note: "Ilex: walk star to star, and never cross your own thread.",
            },
            Clue {
                map: STAR,
                mark: 'C',
                say: "It'll put your lights out, one at a time, and very kindly. But there's a small sort of light \
                    that doesn't cost anything. It never puts out those.",
                note: "Maren: it never puts out a light that costs nothing.",
            },
        ],
        target: (60, 90),
    },
    Legend {
        id: 10,
        after: WATCH,
        kin: STILLWICK,
        level: 50,
        flag: STILL,
        lair: WICK,
        room: [0; 4],
        door: (0, 0),
        seat: |_| None,
        meets: "The glass turns, ever so slowly, until it's looking at you. There's an eye in it. It has been found, \
            and it doesn't know what to do with its feet.",
        tale: "Why did Wickhollow never go dark? Because one of its lamp posts never was a lamp post, and it \
            wouldn't have dreamed of leaving.",
        clues: [
            Clue {
                map: LODGE,
                mark: '2',
                say: "Do you know, love, I was there when they paid for the lamp posts. Two, the village bought. \
                    Two. I've been looking out of that window all my life, and there are three.",
                note: "Nana Tallow: the village paid for two lamps. There are three.",
            },
            Clue {
                map: WICK,
                mark: '6',
                say: "You know how the lamp posts hum? I hum back, at bedtime. Two of them don't listen. One always \
                    gets it right.",
                note: "In Wickhollow: hum to the lamp posts. One gets it right.",
            },
            Clue {
                map: LOFT,
                mark: '3',
                say: "I threw a snowball at a lamp post, and it took a step back! Nettie won't write it down. Then I \
                    gave it a paper lantern and it was friends again.",
                note: "In the Record Loft: don't throw things. Offer a paper lantern.",
            },
        ],
        target: (0, 100),
    },
];

/// What the hint stone (`legends_a::STONE`) says in each of these lairs.
pub fn stone(map: usize) -> &'static str {
    match map {
        BREATHROCK => {
            "The wind has worn the letters, but not very much:\n\
            'FIRST IT BREATHES IN. THEN IT BREATHES OUT. BRACE FOR THE SECOND. WHEN ITS BREATH IS SPENT, HOLD UP \
            YOUR LIGHT.'"
        }
        TEMPER => {
            "The letters are warm to the touch:\n\
            'COSTLY BLOWS STIR ITS TEMPER. LIGHT ONES COOL IT. LET IT BOIL OVER, AND SO WILL THE MOUNTAIN. KEEP IT \
            CALM, AND IT WILL HEAR YOU OUT.'"
        }
        ELEVEN => {
            "Small, neat letters, all exactly the same size:\n\
            'ON THE FIFTH TURN IT WINDS ITSELF BACK TO THE SECOND. IT CAN ONLY DO SO ONCE. AFTER THAT, IT HAS ALL \
            THE TIME IN THE WORLD FOR YOU.'"
        }
        FIRSTSTAR => {
            "The letters shine a little:\n\
            'EACH TURN IT PUTS OUT ONE OF YOUR LIGHTS, AND SHOWS YOU THE NEXT. THE LIGHT THAT COSTS NOTHING NEVER \
            GOES OUT. IT LIKES THAT ONE BEST.'"
        }
        _ => "The letters have worn away.",
    }
}

// ---------------------------------------------------------------- maps
const ROCK_MAP: Map = Map {
    name: "Breath Rock",
    biome: Biome::Flats,
    tune: Tune::Flats,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "####################",
        "######......########",
        "#####........#######",
        "####.....G....######",
        "####.......S..######",
        "#####........#######",
        "######.#############",
        "##......qqqqqqqqR###",
        "##..Q...qqqqqqqq####",
        "##......qqqq#qqq####",
        "##.....M##qqqqqq####",
        "1.......##qqqqqq####",
        "##......qqqqqqqq####",
        "##......qq#qq#qq####",
        "##.....#############",
        "####d###############",
        "####f###############",
        "####################",
    ],
    entities: &[
        ('1', '.', Entity::Warp(FLATS, '-', LEFT)),
        ('G', '.', waits(&Entity::Guardian(252, 35, THUNDRAUGHT))),
        ('S', '.', Entity::Thing(&STONE)),
        ('M', '.', Entity::Thing(&MAST)),
        ('R', '#', Entity::Thing(&GATE_ROD)),
        (
            'Q',
            '.',
            Entity::Sign(
                "BREATH ROCK\n\
                The rock breathes in, and the blue rods stand up. It breathes out, and the gold ones do. Lightning \
                jumps once with every breath, to the nearest rod that's standing, up to four paces off in a straight \
                line.\n\
                Push the rods until it gets to the wire. If you make a muddle, walk out and come in again.",
            ),
        ),
        ('d', '.', Entity::Nook(nooks::BREATH_HEDGE, Snag(PRUNE))),
        (
            'f',
            '.',
            Entity::Nook(nooks::BREATH_BOX, Find(&[Prize::Item(BOLTHEART, 1), Prize::Item(BRIGHT, 2)])),
        ),
    ],
};

const TEMPER_MAP: Map = Map {
    name: "The Mountain's Temper",
    biome: Biome::Ash,
    tune: Tune::Ash,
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
        "##......A.........##",
        "##...........A....##",
        "#######..####..#####",
        "##...............A##",
        "##................##",
        "##..A.............##",
        "####..#####..#######",
        "##.......A........##",
        "##..............A.##",
        "##................##",
        "#########.##########",
        "####,........d.f####",
        "#####...Q...,#######",
        "#########1##########",
    ],
    entities: &[
        ('1', '.', Entity::Warp(ASH, '-', DOWN)),
        ('G', '.', waits(&Entity::Guardian(251, 37, CALDERON))),
        ('S', '.', Entity::Thing(&STONE)),
        ('A', '.', Entity::Thing(&VENT)),
        (
            'Q',
            '.',
            Entity::Sign(
                "THE MOUNTAIN'S TEMPER\n\
                Ten sparks too many. That's all that's wrong with it today.\n\
                Ease a vent, and it lets out as many sparks as it has notches, and a jet of steam that nobody can \
                walk through. Close it, and they go back in.\n\
                Ease out ten exactly. Fewer, and it's still cross. More, and it sulks.",
            ),
        ),
        ('d', '.', Entity::Nook(nooks::TEMPER_ROCK, Snag(CRUMBLE))),
        ('f', '.', Entity::Nook(nooks::TEMPER_BOX, Find(&[Prize::Item(COALHEART, 1), Prize::Item(HONEY, 3)]))),
    ],
};

const ELEVEN_MAP: Map = Map {
    name: "Eleven Minutes Past",
    biome: Biome::Foundry,
    tune: Tune::Foundry,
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
        "##..L..L..BL..L...##",
        "##................##",
        "##................##",
        "##................##",
        "##................##",
        "##................##",
        "##................##",
        "##................##",
        "##................##",
        "##................##",
        "##.........W.W.W..##",
        "#########.##########",
        "######.......#######",
        "######..Q...,#######",
        "#########1##########",
    ],
    entities: &[
        ('1', '.', Entity::Warp(FOUNDRY, '-', DOWN)),
        ('G', '.', waits(&Entity::Guardian(254, 38, CHRONOCOG))),
        ('S', '.', Entity::Thing(&STONE)),
        ('W', '.', Entity::Thing(&CRANK)),
        ('B', '.', Entity::Thing(&CORD)),
        (
            'Q',
            '.',
            Entity::Sign(
                "It stopped at eleven minutes past. Below that, a verse:\n\
                'THE SHORT HAND COUNTS THE LAMPS ALONG THE WALL.\n\
                THE LONG HAND FACES RIGHT AWAY FROM IT.\n\
                THE THIN HAND STANDS HALF-WAY BETWEEN THE TWO, ON THE SIDE THAT'S NEARER NOON.'\n\
                Each wheel turns one hand. When they're set, pull the cord by the door, and ask.",
            ),
        ),
    ],
};

const STAR_LAIR: Map = Map {
    name: "The First Star",
    biome: Biome::Star,
    tune: Tune::Star,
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
        "###...........######",
        "###.#...........####",
        "###.............####",
        "###.............####",
        "###.....#.......####",
        "###.............####",
        "###...........#.####",
        "#########.##########",
        "####...........#####",
        "####...........#####",
        "####...........#####",
        "####..#........#####",
        "####..#.......######",
        "#########.##########",
        "#####.........######",
        "#####,..Q....,######",
        "#########1##########",
    ],
    entities: &[
        ('1', '.', Entity::Warp(STAR, '-', DOWN)),
        ('G', '.', waits(&Entity::Guardian(255, 45, STARWARDEN))),
        ('S', '.', Entity::Thing(&STONE)),
        (
            'Q',
            '.',
            Entity::Sign(
                "THE FIRST STAR\n\
                Walk the old pictures, from the bright star along the lines to the last. Your lantern leaves a \
                thread behind you.\n\
                Don't walk over your thread, and don't take the stars out of turn, or it snaps. You may go back the \
                way you came, and wind it up again.",
            ),
        ),
    ],
};

pub static FEATURE: Feature = Feature {
    maps: &[ROCK_MAP, TEMPER_MAP, ELEVEN_MAP, STAR_LAIR],
    patches: &[
        // Where each of them used to stand there is a trace, and the way in is beside it.
        Patch::Drop(FLATS, 'G'),
        Patch::Add(FLATS, &[(20, 20)], '+', '.', Entity::Thing(&TRACE)),
        Patch::Add(FLATS, &[(25, 20)], '-', '.', Entity::Warp(BREATHROCK, '1', RIGHT)),
        Patch::Drop(ASH, 'G'),
        Patch::Add(ASH, &[(4, 4)], '+', '.', Entity::Thing(&TRACE)),
        Patch::Add(ASH, &[(4, 3)], '-', 'V', Entity::Warp(TEMPER, '1', UP)),
        Patch::Drop(FOUNDRY, 'G'),
        Patch::Add(FOUNDRY, &[(26, 20)], '+', '.', Entity::Thing(&TRACE)),
        Patch::Add(FOUNDRY, &[(26, 18)], '-', 'V', Entity::Warp(ELEVEN, '1', UP)),
        Patch::Drop(STAR, 'H'),
        Patch::Add(STAR, &[(5, 9)], '+', '.', Entity::Thing(&TRACE)),
        Patch::Add(STAR, &[(5, 8)], '-', '.', Entity::Warp(FIRSTSTAR, '1', UP)),
        // The third lamp post, until it comes along.
        Patch::Add(WICK, &[POSTS[REAL]], '+', '.', Entity::If(When::after(&[STILL]), 'L', &Entity::Thing(&TRACE))),
    ],
    skies: &[(BREATHROCK, Weather::Rain), (TEMPER, Weather::Sun)],
    tricks: &[
        Trick {
            flag: THUNDRAUGHT,
            start: |b| great(b, [1, 1]),
            choose: inhale,
            before: gather,
            after: exhale,
            bond: |b, _, c| if b.notes[SPENT] == 1 { (c * 2).min(95) } else { c },
            gauge: |b| {
                Some((
                    if b.notes[SPENT] == 1 {
                        "Out of breath"
                    } else if b.turns % 2 == 0 {
                        "Breathing in"
                    } else {
                        "About to breathe out!"
                    }
                    .into(),
                    -1.0,
                ))
            },
            ..Trick::PLAIN
        },
        Trick {
            flag: CALDERON,
            start: |b| {
                great(b, [3, 3]);
                b.notes[HEAT] = 4;
            },
            after: simmer,
            bond: |b, _, c| {
                if b.notes[HEAT] <= CALM {
                    (c * 2).min(95)
                } else if b.notes[HEAT] >= CROSS {
                    c / 2
                } else {
                    c
                }
            },
            gauge: |b| {
                Some((
                    match b.notes[HEAT] {
                        0..=CALM => "Temper: calm",
                        h if h < CROSS => "Temper: warm",
                        _ => "Temper: furious!",
                    }
                    .into(),
                    b.notes[HEAT] as f32 / BOIL as f32,
                ))
            },
            ..Trick::PLAIN
        },
        Trick {
            flag: CHRONOCOG,
            start: |b| great(b, [2, 1]),
            after: rewind,
            bond: |b, _, c| if b.notes[WOUND] == 1 { (c * 2).min(95) } else { c },
            gauge: |b| {
                Some(if b.notes[WOUND] == 1 {
                    ("Wound down".into(), -1.0)
                } else {
                    (format!("Turn {} of 5", (b.turns + 1).min(5)), (b.turns + 1).min(5) as f32 / 5.0)
                })
            },
            ..Trick::PLAIN
        },
        Trick {
            flag: STARWARDEN,
            start: |b| {
                great(b, [1, 1]);
                b.notes[DARK] = -1;
                b.notes[NEXT] = lights(b).first().map_or(-1, |s| *s as i32);
            },
            after: dim,
            allowed: |b, s, slot| s == 1 || b.notes[DARK] != slot as i32 || costs(b, slot) == Some(0),
            bond: |b, _, c| if b.notes[SMALL] == 1 { (c * 2).min(95) } else { c },
            gauge: |b| {
                costs(b, b.notes[NEXT].max(0) as usize).filter(|c| *c > 0).map(|_| {
                    (format!("Next dark: {}", MOVES[b.kin(0).moves[b.notes[NEXT].max(0) as usize] as usize].name), -1.0)
                })
            },
            ..Trick::PLAIN
        },
        Trick {
            flag: STILL,
            start: |b| {
                b.say("It doesn't move. It doesn't do anything at all. It just stands there, very straight, and hopes.")
            },
            choose: |_, _| Some(Action::Flee),
            before: stand_still,
            bond: |_, i, _| if i == LANTERN { 100 } else { 0 },
            gauge: |_| Some(("Standing very still".into(), -1.0)),
            ..Trick::PLAIN
        },
    ],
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
    ..Feature::PLAIN
};

// ---------------------------------------------------------------- tricks
// Places in `Battle::notes`.
const SPENT: usize = 0;
const HEAT: usize = 0;
const PUSH: usize = 1;
const THEN: usize = 0;
const WOUND: usize = 1;
const DARK: usize = 0;
const NEXT: usize = 1;
const SMALL: usize = 2;
const STRUCK: usize = 0;
/// Calderon's temper: calm up to here, furious from there, and over the edge.
const CALM: i32 = 2;
const CROSS: i32 = 7;
const BOIL: i32 = 10;
const GUST: i32 = 3;

/// These four meet a whole party alone, and are as strong as that takes: steps of attack and guard, from the start.
fn great(battle: &mut Battle, [attack, guard]: [i32; 2]) {
    battle.sides[1].stage = [attack, guard, 0];
}

/// One turn in, and one turn out with all it has.
fn inhale(battle: &Battle, _: &mut Rng) -> Option<Action> {
    if battle.turns % 2 == 0 {
        return Some(Action::Flee);
    } // it does nothing else
    let k = battle.kin(1);
    (0..k.moves.len())
        .filter(|i| battle.affordable(1, *i))
        .max_by_key(|i| battle.estimate(1, &MOVES[k.moves[*i] as usize]) as i32)
        .map(Action::Move)
}

fn gather(battle: &mut Battle, _: Action, _: &mut Rng) -> bool {
    if battle.turns % 2 == 0 {
        battle.steps.push(Step::Aura(1, 0xa8ffff));
        battle.say("Thundraught breathes in. Every cloud on the Flats leans closer.");
    } else {
        battle.sides[1].stage[0] += GUST;
        battle.say("Thundraught breathes out!");
    }
    true
}

fn exhale(battle: &mut Battle, _: &mut Rng) {
    if battle.turns % 2 == 1 {
        battle.notes[SPENT] = 0;
        return;
    }
    battle.sides[1].stage[0] -= GUST;
    if matches!(battle.acts[0], Some(Action::Brace)) && battle.kin(0).alive() && battle.kin(1).alive() {
        battle.notes[SPENT] = 1;
        battle.say(
            "The storm breaks around you, and you're still there. Thundraught is quite out of breath, and rather \
            impressed.",
        );
    }
}

/// Costly moves stir Calderon up, light ones cool it, and so does a moment's peace.
fn simmer(battle: &mut Battle, _: &mut Rng) {
    if !battle.kin(1).alive() {
        return;
    }
    let was = battle.notes[HEAT];
    let add = match battle.used[0].map(|m| MOVES[m as usize].cost) {
        None | Some(1) => -1,
        Some(0) => -2,
        Some(2) => 2,
        Some(3) => 3,
        _ => 4,
    };
    battle.notes[HEAT] = (was + add).clamp(0, BOIL);
    if battle.notes[HEAT] == BOIL {
        battle.notes[HEAT] = 5;
        battle.say("Calderon's temper boils over. The whole mountain goes up with it!");
        battle.steps.push(Step::Strike(1, 0, Ty::Ember));
        if battle.kin(0).alive() {
            let d = battle.kin(0).max_hp() / 2;
            battle.hurt(0, d);
            battle.afflict(0, Status::Scorch, false);
        }
        if battle.kin(1).alive() {
            battle.say("It looks sorry about it at once.");
        }
    } else if was < CROSS && battle.notes[HEAT] >= CROSS {
        battle.steps.push(Step::Aura(1, 0xff6a3a));
        battle.say("Calderon paws the ground. Smoke pours out of its ears.");
    } else if was > CALM && battle.notes[HEAT] <= CALM {
        battle.steps.push(Step::Aura(1, 0x9fd0ff));
        battle.say("Calderon lets out a long breath. It looks quite gentle now.");
    }

    // Calm it pulls its blows, and furious it doesn't.
    let push = match battle.notes[HEAT] {
        0..=CALM => -1,
        h if h < CROSS => 0,
        _ => 2,
    };
    battle.sides[1].stage[0] += push - battle.notes[PUSH];
    battle.notes[PUSH] = push;
}

/// On the fifth turn, once, Chronocog is as well as it was on the second.
fn rewind(battle: &mut Battle, _: &mut Rng) {
    if !battle.kin(1).alive() {
        return;
    }
    match battle.turns {
        2 => {
            battle.notes[THEN] = battle.kin(1).hp;
            battle.say("Something in Chronocog goes click. It has made a note of this moment.");
        }
        4 => {
            battle.steps.push(Step::Aura(1, 0xa0ffff));
            battle.say("Chronocog's hands begin to tremble. They would like to go backwards.");
        }
        5 => {
            battle.notes[WOUND] = 1;
            let back = battle.notes[THEN] - battle.kin(1).hp;
            battle.steps.push(Step::Aura(1, 0xffe08a));
            if back > 0 {
                battle.mend(1, back);
                battle.say(
                    "The hands spin back. For Chronocog, it's the second turn again!\n\
                    Then the spring runs down with a sigh.",
                );
            } else {
                battle.say(
                    "The hands spin back, and nothing has changed. Chronocog looks at them, puzzled, and its spring \
                    runs down.",
                );
            }
        }
        _ => {}
    }
}

fn costs(battle: &Battle, slot: usize) -> Option<i32> {
    battle.kin(0).moves.get(slot).map(|m| MOVES[*m as usize].cost)
}

/// The moves of the player's kin that can be put out.
fn lights(b: &Battle) -> Vec<usize> {
    (0..4).filter(|s| costs(b, *s).is_some_and(|c| c > 0)).collect()
}

/// Starwarden puts out the light it pointed at, and points at the next.
fn dim(b: &mut Battle, rng: &mut Rng) {
    if !b.kin(1).alive() {
        return;
    }
    b.notes[SMALL] = b.used[0].is_some_and(|m| MOVES[m as usize].cost == 0) as i32;
    b.notes[DARK] = b.notes[NEXT];
    let can: Vec<usize> = lights(b).into_iter().filter(|s| *s as i32 != b.notes[DARK]).collect();
    b.notes[NEXT] = if can.is_empty() {
        -1
    } else {
        can[rng.below(can.len() as u32) as usize] as i32
    };
    if !b.kin(0).alive() {
        return;
    }
    if let Some(s) = Some(b.notes[DARK]).filter(|s| *s >= 0 && costs(b, *s as usize).is_some_and(|c| c > 0)) {
        let n = MOVES[b.kin(0).moves[s as usize] as usize].name;
        b.say(format!("Starwarden cups a paw around {n}, and it goes dark for a turn."));
        let k = b.kin(1);
        if k.hp < k.max_hp() {
            let n = k.max_hp() / 10;
            b.mend(1, n);
            b.say("It warms itself on the light it's minding.");
        }
    }
}

/// Whether a move would trouble someone who is only standing there.
fn rude(mv: &Move) -> bool {
    mv.power > 0 || matches!(mv.effect, Effect::Inflict(..) | Effect::Lower(..) | Effect::Siphon)
}

/// Stillwick never strikes. Strike at it, and it's a lamp post again before the blow lands.
fn stand_still(battle: &mut Battle, act: Action, _: &mut Rng) -> bool {
    match act {
        Action::Move(i) if battle.kin(0).moves.get(i).is_some_and(|m| rude(&MOVES[*m as usize])) => {
            battle.notes[STRUCK] = 1;
            battle.steps.push(Step::Aura(1, 0x8a7a9a));
            battle.say(
                "Before the blow can land, Stillwick takes one step back, into line. It's a lamp post. It has always \
                been a lamp post.",
            );
            battle.over = Some(Outcome::Fled);
            false
        }
        Action::Item(BRIGHT, _) => {
            battle.say("Stillwick squints. That's a very bright lantern. It was thinking of something plainer.");
            true
        }
        _ => true,
    }
}

// ---------------------------------------------------------------- Breath Rock
const MAST_AT: At = (7, 10);
const WIRE: At = (16, 7);
const REACH: i32 = 4;
/// Frames to a breath, in or out.
const BREATH: i32 = 44;
/// Blue rods stand while the rock breathes in, gold ones while it breathes out. The wire counts as gold.
#[derive(Clone, PartialEq, Debug)]
struct Rods {
    blue: [At; 2],
    gold: At,
    done: bool,
    clock: i32,
    slide: Option<(At, At, i32)>,
    lean: (i32, u64),
}

impl Default for Rods {
    fn default() -> Rods {
        Rods {
            blue: [(9, 8), (13, 12)],
            gold: (9, 9),
            done: false,
            clock: 0,
            slide: None,
            lean: (0, 0),
        }
    }
}

impl Rods {
    fn all(&self) -> [(At, bool); 3] {
        [(self.blue[0], false), (self.blue[1], false), (self.gold, true)]
    }

    fn at(&self, p: At) -> bool {
        self.all().iter().any(|r| r.0 == p)
    }

    /// Where lightning goes from the mast: with each breath to the nearest rod that is standing and hasn't been struck.
    /// True if it gets to the wire.
    fn chain(&self) -> (Vec<At>, bool) {
        let mut left = self.all().to_vec();
        left.push((WIRE, true));
        let mut way = vec![MAST_AT];
        loop {
            let (from, gold) = (way[way.len() - 1], way.len() % 2 == 0);
            let near = (1..=REACH)
                .flat_map(|n| [RIGHT, DOWN, LEFT, UP].map(|d| (from.0 + delta(d).0 * n, from.1 + delta(d).1 * n)))
                .find(|p| left.contains(&(*p, gold)));
            let Some(p) = near else { return (way, false) };
            way.push(p);
            if p == WIRE {
                return (way, true);
            }
            left.retain(|r| r.0 != p);
        }
    }

    /// Pushes a rod one step. None if it can't go, or if that would shut the player in at `me`.
    fn push(&self, from: At, d: u8, me: At) -> Option<Rods> {
        let to = step(from, d);
        if self.done || !self.at(from) || ROCK_MAP.tile(to.0, to.1) != 'q' || self.at(to) {
            return None;
        }
        let mut n = self.clone();
        if n.gold == from {
            n.gold = to;
        } else {
            for b in &mut n.blue {
                if *b == from {
                    *b = to;
                }
            }
        }
        flood(&ROCK_MAP, me, &|p| n.at(p)).contains(&LEGENDS[0].door).then_some(n)
    }

    /// Which breath this is, counted from the bolt that strikes the mast.
    fn beat(&self) -> usize {
        let n = self.chain().0.len();
        (self.clock / BREATH) as usize % (n + n % 2 + 2)
    }
}

/// Everywhere that can be walked to in a lair, given what stands in the way there.
fn flood(map: &Map, from: At, wall: &dyn Fn(At) -> bool) -> HashSet<At> {
    let floor = |p: At| {
        !solid(map.tile(p.0, p.1))
            && !matches!(
                map.ent(p.0, p.1),
                Some(Entity::Thing(Thing { solid: true, .. }) | Entity::Warp(..) | Entity::Sign(_) | Entity::Nook(..))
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

// ---------------------------------------------------------------- the Mountain's Temper
struct Vent {
    at: At,
    d: u8,
    sparks: i32,
}

const VENTS: [Vent; 6] = [
    Vent { at: (8, 6), d: DOWN, sparks: 1 },
    Vent { at: (17, 9), d: LEFT, sparks: 5 },
    Vent { at: (16, 14), d: LEFT, sparks: 3 },
    Vent { at: (13, 7), d: DOWN, sparks: 1 },
    Vent { at: (4, 11), d: RIGHT, sparks: 3 },
    Vent { at: (9, 13), d: LEFT, sparks: 2 },
];

const TEN: i32 = 10;
/// Which vents are eased. Steam comes out of those, all the way to the next wall.
#[derive(Clone, PartialEq, Debug)]
struct Vents {
    eased: [bool; 6],
    puff: [i32; 6],
    /// Someone has got past the gate. The mountain is at peace, and there is no more steam in the way back.
    calm: bool,
}

impl Default for Vents {
    fn default() -> Vents {
        let eased = [false, false, true, false, true, false];
        Vents { eased, puff: eased.map(|e| e as i32 * 12), calm: false }
    }
}

fn jet(i: usize) -> Vec<At> {
    let mut v = vec![];
    let mut p = step(VENTS[i].at, VENTS[i].d);
    while !solid(TEMPER_MAP.tile(p.0, p.1)) && !VENTS.iter().any(|v| v.at == p) {
        v.push(p);
        p = step(p, VENTS[i].d);
    }
    v
}

static JETS: LazyLock<Vec<Vec<At>>> = LazyLock::new(|| (0..VENTS.len()).map(jet).collect());
impl Vents {
    fn out(&self) -> i32 {
        VENTS.iter().zip(self.eased).filter(|v| v.1).map(|v| v.0.sparks).sum()
    }

    fn steam(&self, p: At) -> bool {
        !self.calm && (0..VENTS.len()).any(|i| self.eased[i] && JETS[i].contains(&p))
    }

    fn shut(&self, p: At) -> bool {
        self.steam(p) || p == GATE && !self.settled()
    }

    fn settled(&self) -> bool {
        self.calm || self.out() == TEN
    }

    /// Eases or closes a vent. False if whoever does it stands where the steam would come out.
    fn turn(&mut self, i: usize, me: At) -> bool {
        if !self.eased[i] && JETS[i].contains(&me) {
            return false;
        }
        self.eased[i] ^= true;
        true
    }
}

/// The gap between puzzle and legend, in the same place in three of the lairs. On Breath Rock it is `GAP`.
const GATE: At = (9, 4);
const GAP: At = (6, 6);

// ---------------------------------------------------------------- Eleven Minutes Past
/// The middle of the clock on the floor, and the wheels for the short, the long and the thin hand.
const FACE: At = (9, 10);
const WHEELS: [At; 3] = [(11, 15), (13, 15), (15, 15)];
/// The hours that the verse asks for.
const TIME: [i32; 3] = [4, 10, 1];
/// Wrong answers before the clock says which hands are right.
const HELP: i32 = 3;
#[derive(Clone, PartialEq, Debug)]
struct Clock {
    hands: [i32; 3],
    ease: [f32; 3],
    turn: [i32; 3],
    asked: bool,
    wrong: i32,
}

impl Default for Clock {
    fn default() -> Clock {
        let hands = [12, 2, 7];
        Clock { hands, ease: hands.map(|h| h as f32), turn: [0; 3], asked: false, wrong: 0 }
    }
}

impl Clock {
    fn turn(&mut self, i: usize) {
        self.hands[i] = self.hands[i] % 12 + 1;
        self.turn[i] = 40;
    }

    fn right(&self) -> [bool; 3] {
        std::array::from_fn(|i| self.hands[i] == TIME[i])
    }
}

// ---------------------------------------------------------------- the First Star
/// Two star pictures, from the door inwards: the ground each one lies on, its stars in order, and the gap beyond.
struct Sky {
    area: [i32; 4],
    stars: &'static [At],
    gap: At,
    name: &'static str,
}

const SKIES: [Sky; 2] = [
    Sky {
        area: [4, 13, 14, 17],
        stars: &[(11, 16), (7, 14), (5, 16), (14, 15)],
        gap: (9, 12),
        name: "the Kettle",
    },
    Sky {
        area: [3, 5, 15, 11],
        stars: &[(3, 10), (3, 7), (9, 8), (5, 6), (5, 11), (9, 6), (12, 9)],
        gap: GATE,
        name: "the Long Way Home",
    },
];

#[derive(Clone, Default, PartialEq, Debug)]
struct Thread {
    /// Pictures finished.
    done: usize,
    /// Every step since the first star.
    way: Vec<At>,
    /// The thread that has just snapped or been finished, for the eye, and frames since then.
    old: Vec<At>,
    fade: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tread {
    Nothing,
    Began,
    On,
    Back,
    Star,
    Snapped,
    Finished,
}

impl Thread {
    /// How many stars of the picture are on the thread.
    fn lit(&self) -> usize {
        SKIES.get(self.done).map_or(0, |s| s.stars.iter().filter(|p| self.way.contains(p)).count())
    }

    fn tread(&mut self, p: At) -> Tread {
        let Some(s) = SKIES.get(self.done) else { return Tread::Nothing };
        if self.way.is_empty() {
            if p == s.stars[0] {
                self.way.push(p);
                return Tread::Began;
            }
            return Tread::Nothing;
        }
        let n = self.way.len();
        if n > 1 && self.way[n - 2] == p {
            self.way.pop();
            return Tread::Back;
        }
        let star = s.stars.iter().position(|q| *q == p);
        if !within(s.area, p) || self.way.contains(&p) || star.is_some_and(|i| i != self.lit()) {
            (self.old, self.fade) = (std::mem::take(&mut self.way), 40);
            return Tread::Snapped;
        }
        self.way.push(p);
        if star.is_none() {
            return Tread::On;
        }
        if self.lit() < s.stars.len() {
            return Tread::Star;
        }
        self.way.clear();
        self.done += 1;
        Tread::Finished
    }
}

// ---------------------------------------------------------------- the lamp posts of Wickhollow
/// All three, and which of them isn't one.
const POSTS: [At; 3] = [(14, 5), (9, 6), (11, 13)];
const REAL: usize = 2;
const NOTE: i32 = 24;
const HUMMING: i32 = NOTE * 7 + 20;
/// A tune of three notes, hummed to a post, and what the post makes of it.
#[derive(Clone, Default, PartialEq, Debug)]
struct Hum {
    post: usize,
    left: i32,
    tune: [i32; 3],
    back: [i32; 3],
}

/// What a post hums back. The first only knows one note, and the second never gets the end right.
fn answer(post: usize, tune: [i32; 3]) -> [i32; 3] {
    match post {
        0 => [tune[0]; 3],
        1 => [tune[0], tune[1], (tune[2] + 2) % 5],
        _ => tune,
    }
}

fn hum(g: &mut Game, post: usize) {
    let r = &mut g.rng;
    let a = r.below(5) as i32;
    let b = (a + 1 + r.below(4) as i32) % 5;
    let tune = [a, b, (b + 1 + r.below(4) as i32) % 5];
    g.story.legends_b.hum = Hum { post, left: HUMMING, tune, back: answer(post, tune) };
    g.events.extend([
        Event::Wait(HUMMING),
        Event::Ask(
            "You hum three notes. The lamp post hums three notes back.\nWas that your tune? Hold up your lantern to it?"
                .into(),
            vec![Event::Do(greet)],
        ),
    ]);
}

fn greet(g: &mut Game) {
    if g.story.legends_b.hum.post != REAL {
        return g.say(
            "You hold up your lantern to a lamp post. It's a lamp post.\n\
            A passing moth looks at you with great sympathy.",
        );
    }
    if !g.party.iter().any(|k| k.alive()) {
        return g.say(
            "Something stirs behind the glass. But your kin are worn out, and it's far too polite to keep them up. \
            Come back when they've rested.",
        );
    }
    let l = &LEGENDS[4];
    let mut k = Kin::wild(l.kin, l.level, &mut g.rng);
    for v in &mut k.gift {
        *v = (*v).max(9);
    }
    k.hp = k.max_hp();
    g.say(l.meets);
    g.events.push_back(Event::Fight(Foe::Rare(l.flag), vec![k]));
}

fn lamp_post(g: &mut Game, i: usize) -> bool {
    if !g.flags[WATCH] || g.flags[STILL] {
        return false;
    }
    if g.story.legends_b.shy {
        g.say(if i == REAL {
            "A lamp post. It's being one as hard as it can. Better give it a while, and come back to the village \
            another time."
        } else {
            "A lamp post. It hums a little when you stand close, but nobody here is in the mood for a duet."
        });
        return true;
    }
    g.events.push_back(Event::Ask(
        "A lamp post. It hums a little when you stand close.\nHum something to it?".into(),
        vec![Event::Do(match i {
            0 => |g| hum(g, 0),
            1 => |g| hum(g, 1),
            _ => |g| hum(g, 2),
        })],
    ));
    true
}

// ---------------------------------------------------------------- how it all meets the game
fn arrive(g: &mut Game) {
    g.story.legends_b = State::default();
}

fn tread(g: &mut Game) -> bool {
    if g.map == TEMPER && (g.x, g.y) == GATE && !g.story.legends_b.vents.calm {
        g.story.legends_b.vents.calm = true;
        g.synth.sfx(Sfx::Puff);
        g.toast = (150, "The steam dies down behind you".into());
    }
    if g.map != FIRSTSTAR {
        return false;
    }
    let s = &mut g.story.legends_b.thread;
    let (was, now) = (s.done, s.tread((g.x, g.y)));
    match now {
        Tread::Began => {
            g.synth.note(523.0);
            g.toast = (150, format!("This one is called {}", SKIES[was].name));
        }
        Tread::Star => {
            let n = s.lit();
            g.synth.note([523.0, 587.0, 659.0, 784.0, 880.0, 1046.0, 1175.0][n.min(7) - 1]);
        }
        Tread::Snapped => {
            g.synth.sfx(Sfx::Flicker);
            g.toast = (150, "The thread snaps. Back to the bright star!".into());
        }
        Tread::Finished => {
            g.synth.sfx(Sfx::Solve);
            g.toast = (150, "The dark steps politely aside".into());
        }
        _ => {}
    }
    false
}

/// Whether the way to the legend is open.
fn solved(g: &Game) -> bool {
    let s = &g.story.legends_b;
    match g.map {
        BREATHROCK => s.rods.done,
        TEMPER => s.vents.settled(),
        ELEVEN => s.clock.asked,
        FIRSTSTAR => s.thread.done == SKIES.len(),
        _ => false,
    }
}

fn tick(g: &mut Game) {
    let open = solved(g);
    let s = &mut g.story.legends_b;
    s.open = if open { (s.open + 1).min(999) } else { 0 };
    match g.map {
        BREATHROCK => {
            let r = &mut s.rods;
            r.clock += 1;
            if let Some((a, b, n)) = r.slide {
                r.slide = (n > 1).then_some((a, b, n - 1));
            }
            let (way, home) = r.chain();
            if home && !r.done && r.beat() == way.len() - 1 && r.clock % BREATH == 6 {
                r.done = true;
                g.synth.sfx(Sfx::Strong);
                g.synth.sfx(Sfx::Solve);
                g.toast = (150, "The wire sings, and the gate slides open!".into());
            }
        }
        TEMPER => {
            for i in 0..VENTS.len() {
                let to = (s.vents.eased[i] && !s.vents.calm) as i32 * 12;
                s.vents.puff[i] += (to - s.vents.puff[i]).signum();
            }
        }
        ELEVEN => {
            for i in 0..3 {
                let k = &mut s.clock;
                k.turn[i] = (k.turn[i] - 1).max(0);
                // Always clockwise.
                let left = (k.hands[i] as f32 - k.ease[i]).rem_euclid(12.0);
                k.ease[i] = if left < 0.09 || left > 11.99 {
                    k.hands[i] as f32
                } else {
                    k.ease[i] + 0.09 + left * 0.06
                };
            }
        }
        FIRSTSTAR => s.thread.fade = (s.thread.fade - 1).max(0),
        WICK if s.hum.left > 0 => {
            let h = &mut s.hum;
            let n = (HUMMING - h.left) / NOTE;
            if (HUMMING - h.left) % NOTE == 0 && n != 3 && n < 7 {
                let k = if n < 3 { h.tune[n as usize] } else { h.back[n as usize - 4] };
                g.synth.note([392.0, 440.0, 523.0, 587.0, 698.0][k as usize] * if n < 3 { 1.0 } else { 0.5 });
            }
            h.left -= 1;
        }
        _ => {}
    }
}

fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    let at = (x, y);
    if g.map == WICK {
        return POSTS.iter().position(|p| *p == at).is_some_and(|i| lamp_post(g, i));
    }
    let shut = !solved(g);
    let s = &g.story.legends_b;
    g.say(match g.map {
        BREATHROCK if s.rods.at(at) => {
            if s.rods.gold == at {
                "An iron rod with a gold ring. It stands up when the rock breathes out, and has a lie-down when it \
                breathes in."
            } else {
                "An iron rod with a blue ring. It stands up when the rock breathes in, and has a lie-down when it \
                breathes out."
            }
        }
        BREATHROCK if at == GAP && shut => {
            "An iron gate, with a copper wire running into it. It buzzes very faintly, like a bee with an idea."
        }
        TEMPER if at == GATE && shut => {
            if s.vents.out() < TEN {
                "A curtain of fire hangs in the gap. The mountain is still cross. It has too many sparks inside."
            } else {
                "A curtain of cold smoke hangs in the gap. The mountain has let out too many sparks, and now it's \
                sulking."
            }
        }
        TEMPER if s.vents.steam(at) => {
            "Scalding steam. It smells of old eggs and hurt feelings. Nobody is walking through that."
        }
        ELEVEN if at == GATE && shut => {
            "Brass gears as big as cartwheels, locked together in the gap. They aren't stuck. They're waiting."
        }
        FIRSTSTAR if at == GATE && s.thread.done < 2 || at == SKIES[0].gap && s.thread.done < 1 => {
            "The dark is very thick here. It isn't unfriendly. It would just like to see the stars done properly first."
        }
        _ => return false,
    });
    true
}

fn shove(g: &mut Game, x: i32, y: i32, d: u8) -> Option<bool> {
    if g.map != BREATHROCK || !g.story.legends_b.rods.at((x, y)) {
        return None;
    }
    let (at, me, now) = ((x, y), (g.x, g.y), g.ticks);
    let s = &mut g.story.legends_b.rods;
    let mut n = s.push(at, d, me)?;
    // A moment's leaning, like the boulders in the ruins.
    if now > s.lean.1 + 1 {
        s.lean.0 = 0;
    }
    s.lean = (s.lean.0 + 1, now);
    if s.lean.0 < 8 {
        return Some(false);
    }
    (n.lean, n.slide, n.clock) = ((0, now), Some((at, step(at, d), 10)), 0);
    *s = n;
    g.synth.sfx(Sfx::Turn);
    Some(true)
}

fn blocks(g: &Game, x: i32, y: i32) -> bool {
    let (s, at) = (&g.story.legends_b, (x, y));
    match g.map {
        BREATHROCK => s.rods.at(at) || at == GAP && !s.rods.done,
        TEMPER => s.vents.shut(at),
        ELEVEN => at == GATE && !s.clock.asked,
        FIRSTSTAR => (s.thread.done..SKIES.len()).any(|i| SKIES[i].gap == at),
        _ => false,
    }
}

fn ended(g: &mut Game, battle: &Battle) -> bool {
    if battle.foe != Foe::Rare(STILL) || battle.notes[STRUCK] == 0 {
        return false;
    }
    g.story.legends_b.shy = true;
    g.say(
        "You're standing in front of a lamp post, with a lantern in your hand. Nobody saw a thing.\n\
        It might come round, if you leave the village for a bit. And next time, maybe just offer it something.",
    );
    true
}

// ---------------------------------------------------------------- pictures
/// What is left on the spot where each of them used to stand. It lies flat.
static TRACE: Thing = Thing {
    solid: false,
    draw: |g, c, _, t| match g.map {
        FLATS => {
            for (x, y, a) in [(2, 14, 0.5f32), (40, 2, -0.3), (78, 20, 0.25), (112, 8, -0.1)] {
                feather(c, x, y, a);
            }
        }
        ASH => {
            for (i, (x, y)) in [(4, 24), (17, 12), (6, -2)].into_iter().enumerate() {
                c.ellipse(x / 2 + 3, y / 2 + 3, 6, 5, 0x1c1420, 0.8);
                let k = 0.5 + 0.4 * ((t - i as i32 * 20) as f32 * 0.05).sin();
                for (dx, w) in [(0, 5), (7, 5)] {
                    c.fine(x + dx, y + 2, w, 8, mix(0x5a2a24, 0xff9a4a, k));
                }
            }
        }
        FOUNDRY => {
            for (x, y, r) in [(16, 18, 13), (13, -14, 8)] {
                cog(c, x, y, r, 0.0, 0x4a4252, 0x6a5f70);
            }
        }
        STAR => {
            for (i, (x, y, r)) in [(8, 24, 4), (20, 12, 5), (11, 0, 3), (18, -14, 6)].into_iter().enumerate() {
                spark(c, x, y, r + (t / 14 + i as i32) % 2, 0xfff0a8);
            }
        }
        _ => {
            c.ellipse(8, 9, 6, 4, 0x5a4a34, 0.9);
            c.ellipse(8, 9, 4, 3, 0x7a6644, 0.9);
        }
    },
    act: |g, _| {
        g.say(match g.map {
            FLATS => {
                "Feathers as long as you are, still crackling a bit. The wind has laid them out in a line, off to \
                the east."
            }
            ASH => {
                "Hoofprints, burned right into the rock. They go north, into the cliff, and they get calmer as they go."
            }
            FOUNDRY => {
                "Two rings of tooth marks in the iron floor, each tooth exactly like the last. Something heavy has \
                been rolling north, through the wall."
            }
            STAR => "Little sparks lie in the grass, and don't go out. They lead north, in between the trees.",
            _ => "A neat round patch where the grass never grew. You could swear there used to be a lamp post here.",
        })
    },
};

static MAST: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| {
        c.ellipse(8, 13, 8, 3, INK, 0.28);
        c.blit(&art().mast, -4, -26, false);
        let r = &g.story.legends_b.rods;
        if r.beat() == 0 && r.clock % BREATH < 14 {
            c.ellipse(8, -22, 12, 10, 0xd8f0ff, 0.5);
        }
    },
    act: |g, _| {
        g.say("A mast as tall as a house. It has been struck so often that it has started to look forward to it.")
    },
};

static GATE_ROD: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| {
        c.blit(&art().rod[1][1], -4, -11, false);
        if g.story.legends_b.rods.done {
            c.ellipse(8, -6, 9, 8, 0xffe08a, 0.45);
        }
    },
    act: |g, _| g.say("A gold rod, set into the rock. A copper wire runs from it, all along the wall to the gate."),
};

static VENT: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        let Some(i) = VENTS.iter().position(|v| v.at == at) else { return };
        let on = g.story.legends_b.vents.eased[i] || g.story.legends_b.vents.calm;
        let shake = if on { 0 } else { (t / 5 + i as i32 * 3) % 16 / 15 };
        c.ellipse(8, 13, 9, 3, INK, 0.35);
        c.blit(&art().vent[on as usize], -4 + shake, -8, false);
        // As many notches as it has sparks inside. They glow while they're shut in.
        let n = VENTS[i].sparks;
        for k in 0..n {
            let x = 16 - n * 4 + k * 8;
            c.fine(x, 10, 6, 9, INK);
            c.fine(
                x + 1,
                11,
                4,
                7,
                if on {
                    0x5a4a58
                } else {
                    mix(0xff7a3a, 0xffe08a, 0.5 + 0.5 * ((t + k * 9) as f32 * 0.08).sin())
                },
            );
        }
    },
    act: |g, at| {
        let Some(i) = VENTS.iter().position(|v| v.at == at) else { return };
        let me = (g.x, g.y);
        let s = &mut g.story.legends_b.vents;
        if s.calm {
            return g.say("The vent breathes in and out, very softly. It's asleep.");
        }
        let was = s.out();
        if !s.turn(i, me) {
            return g.say("You're standing right where the steam would come out. Best not.");
        }
        let now = s.out();
        g.synth.sfx(Sfx::Clunk);
        if s.eased[i] {
            g.synth.sfx(Sfx::Puff);
        }
        g.toast = (
            120,
            match now {
                TEN => "Ten sparks. The mountain sighs.".into(),
                n if n > TEN => format!("{n} sparks out. That's too many!"),
                n => format!("{n} of {TEN} sparks out"),
            },
        );
        if now == TEN {
            g.synth.sfx(Sfx::Solve);
        } else if was == TEN {
            g.synth.sfx(Sfx::Flicker);
        }
    },
};

static CRANK: Thing = Thing {
    solid: true,
    draw: |g, c, at, _| {
        let i = WHEELS.iter().position(|w| *w == at).unwrap_or(0);
        wheel(c, g.story.legends_b.clock.turn[i]);
        // Which hand it turns: short, long or thin.
        c.rounded(2, -32, 28, 14, 4, INK);
        c.rounded(3, -31, 26, 12, 3, 0x2f3a66);
        let (len, wide) = [(10, 5), (20, 5), (20, 2)][i];
        c.fine(16 - len / 2, -25 - wide / 2, len, wide, HANDS[i]);
    },
    act: |g, at| {
        let Some(i) = WHEELS.iter().position(|w| *w == at) else { return };
        let k = &mut g.story.legends_b.clock;
        if k.asked {
            return g.say("The wheel turns, but the hand stays put. It likes it there.");
        }
        k.turn(i);
        let h = k.hands[i];
        g.synth.sfx(Sfx::Turn);
        g.toast = (110, format!("The {} hand points to {h}", NAMES[i]));
    },
};

static CORD: Thing = Thing {
    solid: true,
    draw: |g, c, _, t| {
        let k = &g.story.legends_b.clock;
        c.ellipse(8, 13, 5, 2, INK, 0.3);
        let o = if k.asked { 0 } else { ((t as f32 * 0.04).sin() * 1.5).round() as i32 };
        c.fine(15, -30, 3, 40, INK);
        c.fine(16, -30, 1, 40, 0xe8b04a);
        c.rounded(10 + o, 8, 13, 16, 5, INK);
        c.rounded(11 + o, 9, 11, 14, 4, 0xc8504a);
        c.fine(13 + o, 10, 2, 8, 0xf0a090);
    },
    act: |g, _| {
        if g.story.legends_b.clock.asked {
            return g.say("The cord hangs still. You know what time it is.");
        }
        g.events.push_back(Event::Ask(
            "A red cord with a tassel. Pull it, and ask the clock the time?".into(),
            vec![Event::Do(ask)],
        ));
    },
};

const NAMES: [&str; 3] = ["short", "long", "thin"];
const HANDS: [u32; 3] = [0xe8604a, 0xffd86a, 0x9fe8ff];
fn ask(g: &mut Game) {
    let k = &mut g.story.legends_b.clock;
    let right = k.right();
    g.synth.sfx(Sfx::Bell);
    if right == [true; 3] {
        k.asked = true;
        g.synth.sfx(Sfx::Solve);
        return g.say(
            "'What's the time, please?'\n\
            The whole hall holds its breath. Then, for the first time in a hundred years, it goes tock. The gears in \
            the gap begin to turn.",
        );
    }
    k.wrong += 1;
    let mut s =
        String::from("'What's the time, please?'\nSomething whirrs, and thinks, and whirrs. No. That isn't it.");
    if k.wrong >= HELP {
        let ok: Vec<&str> = (0..3).filter(|i| right[*i]).map(|i| NAMES[i]).collect();
        s += &match ok.len() {
            0 => "\nNot one of the hands looks happy where it is.".into(),
            1 => format!("\nThe {} hand looks happy where it is, though.", ok[0]),
            _ => format!("\nThe {} hand and the {} hand look happy where they are, though.", ok[0], ok[1]),
        };
    }
    g.say(&s);
}

struct Art {
    mast: Sprite,
    rod: [[Sprite; 2]; 2],
    vent: [Sprite; 2],
}

fn art() -> &'static Art {
    static A: LazyLock<Art> = LazyLock::new(|| {
        use S::*;
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        let iron = |ring: u32| [0x5f6684, 0x9aa4c4, 0x8a8098, ring, 0x5a4e6c];
        // A rod in its stone foot, standing up or having a lie-down. The ring's colour and the ball's shape both tell
        // the kinds apart.
        let rod = |ring: u32, gold: bool, up: bool| {
            let top = if up { 2. } else { 14.5 };
            let ball = if gold {
                E(12., top + 1.4, 2.9, 2.9, 0., 3)
            } else {
                Q(
                    [
                        (12., top - 2.4),
                        (15., top + 1.4),
                        (12., top + 5.),
                        (9., top + 1.4),
                        (12., top - 2.4),
                        (12., top - 2.4),
                    ],
                    4,
                    3,
                )
            };
            paint(
                24,
                &iron(ring),
                &[
                    E(12., 21.2, 6.6, 3.2, 0., 4),
                    E(12., 20., 6.2, 3., 0., 2),
                    L(12., 19., 1.6, 12., top + 3., 1.2, 0),
                    E(12., 18.6, 3.4, 1.6, 0., 3),
                    ball,
                ],
            )
        };
        let vent = |open: bool| {
            let mut v = vec![
                E(12., 21., 9.4, 3.2, 0., 1),
                P(&[(3.4, 21.), (5.6, 9.), (18.4, 9.), (20.6, 21.)], 0),
                E(12., 9., 6.6, 2.8, 0., 1),
                M(12., 9., 4.6, 1.7, 0., 3),
            ];
            if !open {
                v.push(E(12., 7.6, 6.2, 2.6, 0., 2));
                v.push(E(12., 5., 1.5, 1.5, 0., 2));
            } else {
                v.push(E(20., 6.4, 2.4, 5.2, 20., 2));
            }
            paint(24, &[0x7a6468, 0x5a4a56, 0xc87f45, 0x2a1a24], &v)
        };
        let mut p = Painter::new(42 * RES, 42.0, &iron(0xc87f45));
        p.draw(&[
            E(12., 38.6, 7.2, 3.4, 0., 4),
            E(12., 37.4, 6.8, 3.2, 0., 2),
            L(12., 36., 1.9, 12.4, 20., 1.6, 0),
            L(12.4, 20., 1.6, 11.6, 6., 1.2, 0),
            L(8., 27., 0.7, 16., 28., 0.7, 3),
            L(9., 20., 0.7, 15., 20.4, 0.7, 3),
            E(11.6, 4.6, 3.2, 3.2, 0., 3),
        ]);
        Art {
            mast: p.finish(),
            rod: [(0x5a9cf0, false), (0xf0b840, true)].map(|(r, g)| [false, true].map(|up| rod(r, g, up))),
            vent: [vent(false), vent(true)],
        }
    });
    &A
}

/// A great feather lying on the ground, in real pixels.
fn feather(c: &mut Canvas, x: i32, y: i32, lean: f32) {
    for i in 0..34 {
        let (px, py) = (x + i, y + (i as f32 * lean) as i32);
        let w = if i < 8 {
            0
        } else {
            (((i - 7) as f32 / 27.0 * std::f32::consts::PI).sin() * 6.0) as i32
        };
        for k in -w..=w {
            if (i + k.abs()) % 9 != 0 {
                c.fine(px, py + k, 1, 1, if k < 0 { 0x8a78d0 } else { 0x5a4a90 });
            }
        }
        c.fine(px, py, 1, 2, 0xe0b040);
    }
}

/// A four-pointed star, in real pixels.
fn spark(c: &mut Canvas, x: i32, y: i32, r: i32, col: u32) {
    place(c, x, y, |c| c.ellipse(0, 0, r, r, col, 0.22));
    for k in -r..=r {
        let w = (r - k.abs()) / 3;
        c.fine(x + k, y - w, 1, w * 2 + 1, col);
        c.fine(x - w, y + k, w * 2 + 1, 1, col);
    }
    c.fine(x - 1, y - 1, 3, 3, 0xffffff);
}

/// A cogwheel seen from above, in real pixels.
fn cog(c: &mut Canvas, x: i32, y: i32, r: i32, turn: f32, dark: u32, light: u32) {
    for dy in -r - 4..=r + 4 {
        for dx in -r - 4..=r + 4 {
            let d = (dx as f32).hypot(dy as f32);
            let tooth = (((dy as f32).atan2(dx as f32) + turn) * (r as f32 / 2.6).round().max(5.0)).sin() > 0.0;
            let edge = r as f32 + if tooth { 3.5 } else { 0.0 };
            if d > edge || d < r as f32 * 0.32 {
                continue;
            }
            c.fine(
                x + dx,
                y + dy,
                1,
                1,
                if d > edge - 1.5 || d < r as f32 * 0.32 + 1.5 {
                    INK
                } else if dx + dy < -r / 2 {
                    mix(light, 0xffffff, 0.25)
                } else if d > r as f32 * 0.7 {
                    light
                } else {
                    dark
                },
            );
        }
    }
}

fn mid(p: At) -> At {
    (p.0 * TILE + 16, p.1 * TILE + 16)
}

/// Flat on the ground.
fn ground(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.legends_b;
    match g.map {
        BREATHROCK => {
            let (way, done) = s.rods.chain();
            let low = |p: At| (mid(p).0, mid(p).1 + 8);
            for w in way.windows(2) {
                let (a, b) = (low(w[0]), low(w[1]));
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
            // How far it could still jump, in the colour of the rod it needs.
            let end = way[way.len() - 1];
            let col = if way.len() % 2 == 0 { 0xffd060 } else { 0x7fc0ff };
            if !done {
                for d in 0..4 {
                    for n in 1..=REACH {
                        let p = (end.0 + delta(d).0 * n, end.1 + delta(d).1 * n);
                        if ROCK_MAP.tile(p.0, p.1) != 'q' || s.rods.at(p) {
                            continue;
                        }
                        let ((x, y), r) = (mid(p), 4 + (t / 10 - n).rem_euclid(5) / 3);
                        for (w, col) in [(r + 1, 0x4a5a8a), (r, col)] {
                            for j in -w..=w {
                                let h = w - j.abs();
                                c.fine(x - h, y + j, h * 2 + 1, 1, col);
                            }
                        }
                    }
                }
            }
            // The copper wire along the wall, from the gold rod to the gate.
            let (x0, x1, y) = (mid(GAP).0 + 14, mid(WIRE).0, GAP.1 * TILE + 20);
            let (hot, wire) = (s.rods.done, if s.rods.done { 0xffe08a } else { 0xc87f45 });
            c.fine(x1 - 1, y, 4, 26, INK);
            c.fine(x1, y, 2, 26, wire);
            c.fine(x0, y - 1, x1 - x0 + 3, 4, INK);
            c.fine(x0, y, x1 - x0 + 2, 2, wire);
            if hot {
                let x = x1 - (t * 6) % (x1 - x0);
                place(c, x, y, |c| c.ellipse(0, 0, 4, 4, 0xffffff, 0.8));
            }
            for i in 0..5 {
                c.fine(x0 + 30 + i * 60, y - 3, 5, 8, 0x4a4450);
            }
        }
        TEMPER => {
            // Cracks where each jet would come out, so that nobody is taken by surprise.
            for i in 0..VENTS.len() {
                for p in &JETS[i] {
                    tile(c, *p, |c| {
                        let along = delta(VENTS[i].d).0 != 0;
                        let col = if s.vents.eased[i] { 0xb8a8b0 } else { 0xd8683a };
                        for k in 0..16 {
                            let o = (cloud(p.0 * 32 + k * 2, p.1 * 32 + i as i32 * 40, 9) * 7.0) as i32 - 3;
                            if along {
                                c.fine(k * 2, 15 + o, 2, 3, INK);
                                c.fine(k * 2, 16 + o, 2, 1, col);
                            } else {
                                c.fine(15 + o, k * 2, 3, 2, INK);
                                c.fine(16 + o, k * 2, 1, 2, col);
                            }
                        }
                    });
                }
            }
        }
        ELEVEN => face(c, &s.clock, t),
        FIRSTSTAR => sky(c, &s.thread, t),
        _ => {}
    }
}

/// The great clock, let into the floor.
fn face(c: &mut Canvas, k: &Clock, t: i32) {
    let (x, y) = mid(FACE);
    let r = 138;
    for dy in -r..=r {
        for dx in -r..=r {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d > r as f32 {
                continue;
            }
            let col = if d > 135.0 || (124.0..127.0).contains(&d) {
                0x4a3040
            } else if d > 127.0 {
                if dx + dy < 0 {
                    0xe8b860
                } else {
                    0xb87f45
                }
            } else if d > 86.0 {
                0x3a3a62
            } else if d > 83.0 {
                0xb87f45
            } else {
                0x44446e
            };
            c.blend_dot(x + dx, y + dy, col, 236);
        }
    }
    for h in 1..=12 {
        let a = (h as f32 * 30.0).to_radians();
        let (px, py) = (x + (a.sin() * 105.0) as i32, y - (a.cos() * 105.0) as i32);
        if h == 12 {
            spark(c, px, py - 11, 6, 0xffe9a0);
        }
        place(c, px, py, |c| c.text_center(0, -3, &h.to_string(), if h == 12 { 0xffe9a0 } else { CREAM }));
        for m in 0..5 {
            let b = a + (m as f32 * 6.0).to_radians();
            c.fine(x + (b.sin() * 121.0) as i32 - 1, y - (b.cos() * 121.0) as i32 - 1, 2, 2, 0xb8a890);
        }
    }
    for (i, len, wide) in [(1, 88, 7), (0, 54, 9), (2, 92, 3)] {
        let a = (k.ease[i] * 30.0).to_radians()
            + if k.asked && i == 2 { (t as f32 * 0.05).sin().max(0.0) * 0.05 } else { 0.0 };
        let tip = (x + (a.sin() * len as f32) as i32, y - (a.cos() * len as f32) as i32);
        let tail = (x - (a.sin() * 16.0) as i32, y + (a.cos() * 16.0) as i32);
        line(c, tail, tip, wide + 2, INK, 256);
        line(c, tail, tip, wide, HANDS[i], 256);
    }
    c.rounded(x - 8, y - 8, 17, 17, 8, INK);
    c.rounded(x - 6, y - 6, 13, 13, 6, 0xffe0a0);
}

/// Two fields of night, with the star pictures on them and the player's thread.
fn sky(c: &mut Canvas, s: &Thread, t: i32) {
    for (n, k) in SKIES.iter().enumerate() {
        let [x0, y0, x1, y1] = k.area;
        let dark = |p: At| within(k.area, p) && !solid(STAR_LAIR.tile(p.0, p.1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                if dark((x, y)) {
                    tile(c, (x, y), |c| {
                        for j in (0..32).step_by(2) {
                            for i in (0..32).step_by(2) {
                                let (a, b) = (x * 32 + i, y * 32 + j);
                                c.fine(i, j, 2, 2, if cloud(a, b, 38) > 0.58 { 0x2a2a62 } else { 0x20204e });
                            }
                        }
                        // Faint squares, to count steps by.
                        c.fine(0, 0, 32, 1, 0x34347a);
                        c.fine(0, 0, 1, 32, 0x34347a);
                        for (q, d) in [((x, y - 1), 0), ((x, y + 1), 1), ((x - 1, y), 2), ((x + 1, y), 3)] {
                            if !dark(q) {
                                match d {
                                    0 => c.fine(0, 0, 32, 3, 0x6a62b0),
                                    1 => c.fine(0, 29, 32, 3, 0x14143a),
                                    2 => c.fine(0, 0, 3, 32, 0x6a62b0),
                                    _ => c.fine(29, 0, 3, 32, 0x14143a),
                                }
                            }
                        }
                        let h = crate::world::tiles::hash(x * 7, y * 3);
                        if h.is_multiple_of(3) {
                            let k = ((t + h as i32 % 200) as f32 * 0.04).sin();
                            c.fine(
                                4 + (h >> 4) as i32 % 24,
                                4 + (h >> 9) as i32 % 24,
                                2,
                                2,
                                mix(0x4a4a8c, 0xd8d8ff, k.max(0.0)),
                            );
                        }
                    });
                }
            }
        }
        // The picture itself, faintly dotted.
        for w in k.stars.windows(2) {
            let (a, b) = (mid(w[0]), mid(w[1]));
            let len = ((b.0 - a.0) as f32).hypot((b.1 - a.1) as f32) as i32 / 9;
            for i in 1..len {
                c.fine(
                    a.0 + (b.0 - a.0) * i / len - 1,
                    a.1 + (b.1 - a.1) * i / len - 1,
                    3,
                    3,
                    if s.done > n { 0xffe9a0 } else { 0x8a86d8 },
                );
            }
        }
        let lit = if s.done > n {
            k.stars.len()
        } else if s.done == n {
            s.lit()
        } else {
            0
        };
        for (i, p) in k.stars.iter().enumerate() {
            let next = s.done == n && i == lit;
            let r = if i < lit {
                10
            } else if next {
                9 + (t / 12) % 3
            } else {
                7
            };
            let (x, y) = mid(*p);
            if next {
                tile(c, *p, |c| c.ellipse(8, 8, 10, 10, 0xffe9a0, 0.18 + 0.08 * (t as f32 * 0.08).sin()));
            }
            spark(
                c,
                x,
                y,
                r,
                if i < lit {
                    0xffe08a
                } else if next {
                    0xfff6d0
                } else {
                    0x9a96e8
                },
            );
        }
    }
    let draw = |c: &mut Canvas, v: &[At], k: u32| {
        for w in v.windows(2) {
            let (a, b) = (mid(w[0]), mid(w[1]));
            line(c, a, b, 7, 0xffb850, k * 90 / 256);
            line(c, a, b, 3, 0xfff0b0, k);
        }
    };
    draw(c, &s.way, 256);
    if s.fade > 0 {
        draw(c, &s.old, s.fade as u32 * 6);
    }
}

/// What bars the way to a legend. It goes when `open`, the frames since the puzzle was solved, runs on.
fn gate(c: &mut Canvas, map: usize, open: i32, t: i32, cold: bool) {
    match map {
        BREATHROCK => {
            let up = open.min(26);
            for i in 0..5 {
                c.fine(1 + i * 7, -14 + up, 4, (42 - up).max(0), INK);
                c.fine(2 + i * 7, -14 + up, 2, (41 - up).max(0), 0x8a94b4);
            }
            if up < 26 {
                for y in [-10, 14] {
                    if y > -14 + up {
                        c.fine(0, y, 32, 4, INK);
                        c.fine(0, y + 1, 32, 2, 0xc87f45);
                    }
                }
            }
        }
        TEMPER => {
            if open < 20 {
                for i in 0..11 {
                    for k in 0..3 {
                        let h = (cloud((i * 3 + k) * 13, t * 5 + k * 70, 19) * 34.0) as i32 + 14 - open;
                        let x = i * 3;
                        for j in 0..h.max(0) {
                            let f = j as f32 / h as f32;
                            c.blend_dot(
                                x + k,
                                30 - j,
                                if cold {
                                    mix(0xb8c0d8, 0x5a6080, f)
                                } else if f < 0.35 {
                                    0xfff0a0
                                } else if f < 0.7 {
                                    0xffa040
                                } else {
                                    0xe85030
                                },
                                225,
                            );
                        }
                    }
                }
            }
        }
        ELEVEN => {
            let a = t as f32 * if open > 0 { 0.08 } else { 0.0 };
            let o = open.min(40);
            for (x, y, r, k) in [(5 - o, 4, 15, 1.0), (27 + o, 12, 13, -1.2)] {
                if o < 40 {
                    cog(c, x, y, r, a * k, 0xa86a40, 0xe0a850);
                }
            }
        }
        _ => {
            let k = 1.0 - open.min(40) as f32 / 40.0;
            if k > 0.0 {
                for i in 0..7 {
                    let a = t as f32 * 0.03 + i as f32 * 0.9;
                    c.ellipse(8 + (a.sin() * 5.0) as i32, 5 + (a * 1.3).cos() as i32 * 4, 9, 9, 0x0c0a24, 0.4 * k);
                }
                spark(c, 10, 6, 4, mix(0x0c0a24, 0xfff0a8, 0.7 * k));
                spark(c, 23, 12, 3, mix(0x0c0a24, 0xfff0a8, 0.6 * k));
            }
        }
    }
}

/// Everything that stands up: what is behind the player first, then, over the player, what is in front.
fn stand(g: &Game, c: &mut Canvas, t: i32, front: bool) {
    let (s, me) = (&g.story.legends_b, hero(g));
    let here = |y: i32| (y > me.1) == front;
    match g.map {
        // The trees around would hide these, so they're drawn last, unless the player stands right in front.
        FLATS if front != (me.1 > 20 * TILE && me.0 >= 24 * TILE) => arch(c, (25, 20), false),
        STAR if front != ((me.0 - 5 * TILE).abs() < TILE && me.1 < 10 * TILE) => arch(c, (5, 8), false),
        BREATHROCK => {
            let beat = s.rods.beat();
            let since = s.rods.clock % BREATH;
            for (p, gold) in s.rods.all() {
                let at = match s.rods.slide {
                    Some((a, b, n)) if b == p => {
                        (p.0 * TILE + (a.0 - b.0) * TILE * n / 10, p.1 * TILE + (a.1 - b.1) * TILE * n / 10)
                    }
                    _ => (p.0 * TILE, p.1 * TILE),
                };
                if !here(at.1) {
                    continue;
                }
                let up = (beat % 2 == 0) == gold || s.rods.done;
                place(c, at.0, at.1, |c| {
                    c.ellipse(8, 13, 8, 3, INK, 0.28);
                    c.blit(&art().rod[gold as usize][up as usize], -4, -8 + if since < 4 && up { 3 } else { 0 }, false);
                });
            }
            if here(GAP.1 * TILE) {
                tile(c, GAP, |c| gate(c, g.map, s.open, t, false));
            }
        }
        TEMPER | ELEVEN if here(GATE.1 * TILE) => tile(c, GATE, |c| gate(c, g.map, s.open, t, s.vents.out() > TEN)),
        FIRSTSTAR => {
            for (i, k) in SKIES.iter().enumerate() {
                if here(k.gap.1 * TILE) {
                    tile(c, k.gap, |c| {
                        gate(
                            c,
                            g.map,
                            if s.thread.done <= i {
                                0
                            } else if i == 0 {
                                99
                            } else {
                                s.open
                            },
                            t,
                            false,
                        )
                    });
                }
            }
        }
        _ => {}
    }
    if g.map == TEMPER {
        for i in 0..VENTS.len() {
            let n = s.vents.puff[i];
            if n == 0 {
                continue;
            }
            for (j, p) in JETS[i].iter().enumerate() {
                if here(p.1 * TILE) {
                    tile(c, *p, |c| {
                        for k in 0..3 {
                            let a = (t * 2 + k * 11 + j as i32 * 7) % 33;
                            let (dx, dy) = delta(VENTS[i].d);
                            // It stops at the wall.
                            if j + 1 == JETS[i].len() && a > 14 {
                                continue;
                            }
                            let f = n as f32 / 12.0;
                            c.ellipse(
                                8 + dx * (a / 2 - 8),
                                7 + dy * (a / 2 - 8) - a / 9,
                                5 + a / 10,
                                4 + a / 12,
                                0xf4eef4,
                                0.42 * f,
                            );
                        }
                    });
                }
            }
        }
    }
}

/// Over everybody's heads: the light of the place, and what the player has to see.
fn above(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.legends_b;
    match g.map {
        BREATHROCK => {
            c.fade(0x1c2450, 0.22);
            let (r, n) = (&s.rods, s.rods.clock % BREATH);
            let (way, k) = (r.chain().0, r.beat());
            if n < 14 && !r.done {
                let top = |p: At| {
                    (
                        p.0 * TILE + 16,
                        p.1 * TILE
                            - if p == MAST_AT {
                                42
                            } else if p == WIRE {
                                14
                            } else {
                                10
                            },
                    )
                };
                if k == 0 {
                    let a = top(MAST_AT);
                    bolt(c, (a.0 + 60, a.1 - 330), a, t);
                } else if k < way.len() {
                    bolt(c, top(way[k - 1]), top(way[k]), t);
                }
            }
            breeze(c, t, k % 2 == 1);
        }
        TEMPER if !s.vents.calm => studs(c, s.vents.out(), t),
        ELEVEN => c.fade(0x2a2050, 0.10),
        FIRSTSTAR => c.fade(0x14144a, 0.16),
        WICK if s.hum.left > 0 => notes(g, c),
        _ => {}
    }
}

/// The rock breathing: streaks of air towards the summit, and back out over the field.
fn breeze(c: &mut Canvas, t: i32, inward: bool) {
    let org = std::mem::take(&mut c.org);
    for i in 0..16 {
        let h = crate::world::tiles::hash(i * 5, 9) as i32;
        let (x, y) = (
            (h % PW + if inward { -t * 3 } else { t * 5 } * (2 + i % 2) / 2).rem_euclid(PW + 80) - 40,
            (h >> 9).rem_euclid(PH - 130) + 10,
        );
        for k in 0..if inward { 26 } else { 44 } {
            c.blend_dot(x + k, y + ((x + k) as f32 * 0.03).sin() as i32 * 3, 0xe8f4ff, 70);
        }
    }
    c.org = org;
}

/// Ten studs along the top of the screen, one for every spark that is out. Whatever is too much runs over, in red.
fn studs(c: &mut Canvas, out: i32, t: i32) {
    let org = std::mem::take(&mut c.org);
    let n = out.max(TEN);
    let (w, y) = (n * 20 + 14, 12);
    let x = (PW - w) / 2;
    c.rounded(x, y, w, 30, 9, INK);
    c.rounded(x + 2, y + 2, w - 4, 26, 8, if out == TEN { 0x2f5a50 } else { 0x3a2a48 });
    for i in 0..n {
        let col = if i >= TEN {
            0x9ab0e8
        } else if i < out {
            if out == TEN {
                0x9ff0b0
            } else {
                mix(0xff8a3a, 0xffd86a, 0.5 + 0.5 * ((t + i * 7) as f32 * 0.07).sin())
            }
        } else {
            0x1f1830
        };
        c.rounded(x + 9 + i * 20, y + 7, 16, 16, 7, INK);
        c.rounded(x + 10 + i * 20, y + 8, 14, 14, 6, col);
        if i >= TEN {
            c.fine(x + 13 + i * 20, y + 14, 8, 2, INK);
        }
    }
    c.org = org;
}

/// Your tune over your head, and the lamp post's over its glass. Higher notes stand higher.
fn notes(g: &Game, c: &mut Canvas) {
    let h = &g.story.legends_b.hum;
    let (n, post) = ((HUMMING - h.left) / NOTE, POSTS[h.post]);
    let me = hero(g);
    let write = |c: &mut Canvas, x: i32, y: i32, tune: [i32; 3], shown: i32, col: u32| {
        c.rounded(x - 34, y - 34, 68, 48, 8, INK);
        c.rounded(x - 32, y - 32, 64, 44, 7, 0x2f2a52);
        for i in 0..5 {
            c.fine(x - 28, y + 4 - i * 7, 56, 1, 0x5a5488);
        }
        for i in 0..shown.clamp(0, 3) {
            let (px, py) = (x - 20 + i * 20, y + 4 - tune[i as usize] * 7);
            c.rounded(px - 5, py - 4, 11, 9, 4, INK);
            c.rounded(px - 4, py - 3, 9, 7, 3, col);
            c.fine(px + 4, py - 14, 2, 13, col);
        }
    };
    // Side by side, so that they can be compared, and never over one another.
    let (px, py) = (post.0 * TILE + 16, post.1 * TILE - 50);
    let side = if me.0 + 16 > px { 38 } else { -38 };
    write(c, px + side, py, h.tune, n + 1, 0xffd86a);
    if n >= 3 {
        write(c, px - side, py, h.back, n - 3, 0x9ff0e0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::legends_a::legends;
    use super::super::legends_a::tests::*;
    use super::*;
    use crate::common::resume;
    use crate::game::Pad;
    use std::collections::VecDeque;

    const DOORS: [(usize, At, u8); 4] =
        [(FLATS, (24, 20), RIGHT), (ASH, (4, 4), UP), (FOUNDRY, (26, 19), UP), (STAR, (5, 9), UP)];
    fn visits() -> [Visit; 4] {
        std::array::from_fn(|i| Visit {
            l: &LEGENDS[i],
            door: DOORS[i],
            solve: [push_rods, ease_vents, set_clock, walk_stars][i],
        })
    }

    fn beside(r: &HashSet<At>, p: At) -> bool {
        (0..4).any(|d| r.contains(&step(p, d)))
    }

    // ------------------------------------------------------------ the rules, searched
    /// The shortest list of pushes: which rod stands where, and which way it goes.
    fn rods_answer() -> &'static [(At, u8)] {
        static A: LazyLock<Vec<(At, u8)>> = LazyLock::new(|| {
            let key = |r: &Rods, me: At| {
                let mut b = r.blue;
                b.sort();
                (b, r.gold, *flood(&ROCK_MAP, me, &|p| r.at(p)).iter().min().unwrap())
            };
            let start = (Rods::default(), LEGENDS[0].door);
            let mut from = vec![(start.clone(), 0, ((0, 0), 0))];
            let mut seen = HashSet::from([key(&start.0, start.1)]);
            let mut i = 0;
            loop {
                let (r, me) = from.get(i).expect("a way for the lightning").0.clone();
                let area = flood(&ROCK_MAP, me, &|p| r.at(p));
                assert!(area.contains(&LEGENDS[0].door), "nobody may be shut in");
                for (p, _) in r.all() {
                    for d in 0..4 {
                        if !area.contains(&step(p, d ^ 1)) {
                            continue;
                        }
                        let Some(n) = r.push(p, d, p) else { continue };
                        if n.chain().1 {
                            let (mut v, mut k) = (vec![(p, d)], i);
                            while k > 0 {
                                v.push(from[k].2);
                                k = from[k].1;
                            }
                            v.reverse();
                            return v;
                        }
                        if seen.insert(key(&n, p)) {
                            from.push(((n, p), i, (p, d)));
                        }
                    }
                }
                i += 1;
            }
        });
        &A
    }

    /// The shortest list of vents to turn, each with where to stand, and in how many ways they can all end up.
    fn vents_answer() -> (Vec<(usize, At)>, usize) {
        let start = Vents::default();
        let area = |s: &Vents, me: At| flood(&TEMPER_MAP, me, &|p| s.shut(p));
        let mut q = VecDeque::from([(start.clone(), LEGENDS[1].door, vec![])]);
        let mut seen = HashSet::new();
        let (mut answer, mut ends) = (None, HashSet::new());
        while let Some((s, me, way)) = q.pop_front() {
            let r = area(&s, me);
            if !seen.insert((s.eased, *r.iter().min().unwrap())) {
                continue;
            }
            if r.contains(&step(GATE, UP)) {
                ends.insert(s.eased);
                answer.get_or_insert(way.clone());
                continue;
            }
            for i in 0..VENTS.len() {
                for d in 0..4 {
                    let me = step(VENTS[i].at, d);
                    let mut n = s.clone();
                    if !r.contains(&me) || !n.turn(i, me) {
                        continue;
                    }
                    assert!(!n.steam(me), "nobody may be scalded");
                    // It can always be undone from the same spot.
                    let mut back = n.clone();
                    assert!(back.turn(i, me) && back.eased == s.eased);
                    let mut v: Vec<(usize, At)> = way.clone();
                    v.push((i, me));
                    q.push_back((n, me, v));
                }
            }
        }
        (answer.expect("a way to calm it"), ends.len())
    }

    /// A shortest thread through a star picture.
    fn thread_answer(n: usize) -> Vec<At> {
        let s = &SKIES[n];
        let far = |a: At, b: At| (a.0 - b.0).abs() + (a.1 - b.1).abs();
        let rest: Vec<i32> =
            (0..s.stars.len()).map(|i| s.stars[i..].windows(2).map(|w| far(w[0], w[1])).sum()).collect();
        fn go(s: &Sky, rest: &[i32], way: &mut Vec<At>, k: usize, left: i32, budget: &mut i32) -> bool {
            *budget -= 1;
            if k == s.stars.len() {
                return true;
            }
            if *budget < 0 {
                return false;
            }
            for d in 0..4 {
                let p = step(way[way.len() - 1], d);
                let star = s.stars.iter().position(|q| *q == p);
                if !within(s.area, p)
                    || solid(STAR_LAIR.tile(p.0, p.1))
                    || way.contains(&p)
                    || star.is_some_and(|i| i != k)
                {
                    continue;
                }
                let n = k + star.is_some() as usize;
                let need = if n < s.stars.len() {
                    (p.0 - s.stars[n].0).abs() + (p.1 - s.stars[n].1).abs() + rest[n]
                } else {
                    0
                };
                if need >= left {
                    continue;
                }
                way.push(p);
                if go(s, rest, way, n, left - 1, budget) {
                    return true;
                }
                way.pop();
            }
            false
        }
        for more in (0..30).step_by(2) {
            let mut way = vec![s.stars[0]];
            if go(s, &rest, &mut way, 1, rest[0] + more, &mut 20_000_000) {
                assert!(more > 0, "{} is only a stroll", s.name);
                return way;
            }
        }
        panic!("{} can't be walked", s.name)
    }

    #[test]
    fn every_puzzle_has_an_answer_and_none_can_trap() {
        assert_eq!(rods_answer().len(), 12);
        let (way, ends) = vents_answer();
        assert_eq!((way.len(), ends), (7, 1), "{way:?}");
        assert!((0..2).all(|n| thread_answer(n).len() < 60));
        // The verse: as many as there are lamps, straight across from that, and the half-way hour nearer noon.
        let lamps = ELEVEN_MAP.rows.iter().map(|r| r.matches('L').count()).sum::<usize>() as i32;
        let apart = |a: i32, b: i32| (a - b).rem_euclid(12).min((b - a).rem_euclid(12));
        let long = (1..=12).find(|h| apart(*h, lamps) == 6).unwrap();
        let thin = (1..=12).filter(|h| apart(*h, lamps) == apart(*h, long)).min_by_key(|h| apart(*h, 12)).unwrap();
        assert_eq!(TIME, [lamps, long, thin]);
        // Before that, nobody gets to where they wait.
        for (map, door, gate) in [
            (&ROCK_MAP, LEGENDS[0].door, GAP),
            (&TEMPER_MAP, LEGENDS[1].door, GATE),
            (&ELEVEN_MAP, LEGENDS[2].door, GATE),
            (&STAR_LAIR, LEGENDS[3].door, SKIES[0].gap),
        ] {
            let r = flood(map, door, &|p| p == gate);
            assert!(!beside(&r, map.find('G').unwrap()), "{}", map.name);
        }
    }

    #[test]
    fn a_thread_snaps_where_it_crosses_and_winds_up_again() {
        let mut s = Thread::default();
        assert_eq!(s.tread((10, 16)), Tread::Nothing);
        assert_eq!(s.tread((11, 16)), Tread::Began);
        assert_eq!([(11, 15), (10, 15), (10, 16)].map(|p| s.tread(p)), [Tread::On; 3]);
        assert_eq!(s.tread((10, 15)), Tread::Back);
        assert_eq!(s.way.len(), 3);
        s.tread((10, 16));
        assert_eq!(s.tread((11, 16)), Tread::Snapped);
        assert!(s.way.is_empty() && s.done == 0);
        // Out of turn, and off the edge.
        for p in [(14, 15), (11, 18)] {
            s.tread((11, 16));
            assert_eq!(s.tread(p), Tread::Snapped);
        }
        for n in 0..2 {
            let way = thread_answer(n);
            for p in &way[..way.len() - 1] {
                assert_ne!(s.tread(*p), Tread::Snapped);
            }
            assert_eq!(s.tread(way[way.len() - 1]), Tread::Finished);
        }
        assert_eq!(s.done, 2);
    }

    // ------------------------------------------------------------ in the game itself
    fn wait(g: &mut Game, n: i32) {
        for _ in 0..n {
            g.tick(0);
        }
    }

    fn push_rods(g: &mut Game) {
        for (p, d) in rods_answer() {
            walk(g, step(*p, d ^ 1));
            go(g, *d);
            assert_eq!((g.x, g.y), *p, "the rod at {p:?} won't go");
        }
        for _ in 0..1200 {
            g.tick(0);
            if solved(g) {
                break;
            }
        }
        assert!(solved(g), "the lightning never got there");
        wait(g, 40);
    }

    fn ease_vents(g: &mut Game) {
        for (i, me) in vents_answer().0 {
            walk(g, me);
            let d = (0..4).find(|d| step(me, *d) == VENTS[i].at).unwrap();
            while g.dir != d {
                g.tick([Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT][d as usize]);
                g.tick(0);
            }
            g.tick(0);
            g.tick(Pad::A);
            wait(g, 20);
        }
        assert!(solved(g));
        wait(g, 40);
    }

    fn set_clock(g: &mut Game) {
        for i in 0..3 {
            press(g, WHEELS[i]);
            while g.story.legends_b.clock.hands[i] != TIME[i] {
                g.tick(0);
                g.tick(Pad::A);
            }
            g.tick(0);
        }
        press(g, ELEVEN_MAP.find('B').unwrap());
        read(g);
        assert!(solved(g));
        wait(g, 60);
    }

    fn walk_stars(g: &mut Game) {
        for n in 0..2 {
            walk(g, SKIES[n].stars[0]);
            for w in thread_answer(n).windows(2) {
                go(g, (0..4).find(|d| step(w[0], *d) == w[1]).unwrap());
                assert_eq!((g.x, g.y), w[1]);
            }
            assert_eq!(g.story.legends_b.thread.done, n + 1);
        }
        wait(g, 60);
    }

    #[test]
    fn thundraught_is_reached_solved_battled_and_befriended_by_button() {
        visits()[0].befriend();
    }

    #[test]
    fn calderon_is_reached_solved_battled_and_befriended_by_button() {
        visits()[1].befriend();
    }

    #[test]
    fn chronocog_is_reached_solved_battled_and_befriended_by_button() {
        visits()[2].befriend();
    }

    #[test]
    fn starwarden_is_reached_solved_battled_and_befriended_by_button() {
        visits()[3].befriend();
    }

    /// Someone who befriended all of them long ago can still play it all, for a bout that costs nothing.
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

    #[test]
    fn a_restless_player_is_never_shut_in() {
        for v in visits() {
            v.mash();
        }
    }

    #[test]
    fn the_clock_helps_after_a_few_wrong_answers() {
        let mut g = visits()[2].enter(&[]);
        press(&mut g, WHEELS[0]);
        while g.story.legends_b.clock.hands[0] != TIME[0] {
            g.tick(0);
            g.tick(Pad::A);
        }
        for n in 1..=HELP {
            ask(&mut g);
            let Some(Event::Say(s)) = g.events.pop_back() else { panic!("not a word") };
            assert_eq!(s.contains("The short hand looks happy"), n == HELP, "{s}");
        }
        assert!(!solved(&g) && (0..4).all(|d| way(&g, step(GATE, d)).is_none() || d == DOWN));
    }

    /// Next to each lamp post.
    fn by(p: At) -> At {
        step(p, DOWN)
    }

    fn village(flags: &[usize]) -> Game {
        at(WICK, by(POSTS[0]), UP, flags)
    }

    #[test]
    fn only_one_lamp_post_hums_in_tune_and_it_comes_to_a_paper_lantern() {
        // Before the Long Watch they are all just lamp posts.
        let mut g = village(&[]);
        for p in POSTS {
            press(&mut g, p);
            read(&mut g);
            assert!(g.story.legends_b.hum == Hum::default());
        }
        let mut g = village(&[WATCH]);
        for (i, p) in POSTS.into_iter().enumerate() {
            press(&mut g, p);
            let fight = read(&mut g);
            let h = g.story.legends_b.hum.clone();
            assert_eq!((h.post, h.back == h.tune, fight), (i, i == REAL, i == REAL));
        }
        // Strike at it, and it steps back into line until the village has been left.
        fight(&mut g, true);
        read(&mut g);
        assert!(g.story.legends_b.shy && !g.flags[STILL] && g.map == WICK);
        press(&mut g, POSTS[REAL]);
        assert!(!read(&mut g));
        g.story.legends_b.shy = false;
        g.map = LODGE;
        (g.x, g.y) = (6, 7);
        let mut g = resume(&g.to_save(), 9, 200);
        go(&mut g, DOWN);
        wait(&mut g, 80);
        assert_eq!(g.map, WICK);
        // Hold out a plain paper lantern, and it comes at once.
        g.bag[LANTERN] = 1;
        g.bag[BRIGHT] = 0;
        press(&mut g, POSTS[REAL]);
        assert!(read(&mut g));
        for n in 0..4000 {
            let Some(a) = g.arena() else { break };
            let k = match a.screen() {
                // After a fall: on to who is next.
                (6, _) => Pad::B,
                (0, _) => Pad::A,
                (1, 2) => Pad::A,
                (1, c) => {
                    if c < 2 {
                        Pad::RIGHT
                    } else {
                        Pad::LEFT
                    }
                }
                (_, c) => {
                    if c == LANTERN {
                        Pad::A
                    } else {
                        Pad::DOWN
                    }
                }
            };
            g.tick(if n % 2 == 0 { k } else { 0 });
        }
        for n in 0..2000 {
            if g.idle() {
                break;
            }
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
        assert!(
            g.flags[STILL]
                && g.friend[STILLWICK as usize]
                && g.party.iter().chain(&g.lodge).any(|k| k.kind == STILLWICK)
        );
        // Two lamp posts are left, and a round patch in the grass that can be walked over.
        let mut g = resume(&g.to_save(), 9, 200);
        assert!(!g.blocked(WICK, POSTS[REAL].0, POSTS[REAL].1) && g.tile(WICK, POSTS[REAL].0, POSTS[REAL].1) == '.');
        walk(&mut g, POSTS[REAL]);
        for p in &POSTS[..REAL] {
            press(&mut g, *p);
            assert!(!read(&mut g));
        }
    }

    #[test]
    fn hummed_tunes_can_be_told_apart() {
        for a in 0..5 {
            for b in 0..5 {
                for c in 0..5 {
                    if a != b && b != c {
                        let t = [a, b, c];
                        assert!(
                            answer(REAL, t) == t
                                && answer(0, t) != t
                                && answer(1, t) != t
                                && answer(1, t).iter().all(|n| (0..5).contains(n))
                        );
                    }
                }
            }
        }
    }

    /// The hint about Stillwick comes only after the Long Watch.
    #[test]
    fn nobody_counts_the_lamp_posts_too_early() {
        let p = MAPS[LODGE].find('2').unwrap();
        for (won, heard) in [(false, false), (true, true)] {
            let mut g = at(LODGE, step(p, DOWN), UP, if won { &[WATCH, F_END] } else { &[F_END] });
            for _ in 0..4 {
                g.tick(Pad::A);
                g.tick(0);
                read(&mut g);
            }
            assert_eq!(
                g.to_save()
                    .lines()
                    .find(|l| l.starts_with("legends "))
                    .is_some_and(|l| l.split(' ').nth(11) != Some("0")),
                heard
            );
        }
    }

    #[test]
    fn every_line_can_be_printed() {
        let mut said = vec![];
        for (i, m) in FEATURE.maps.iter().enumerate() {
            let map = BREATHROCK + i;
            said.push(stone(map).to_string());
            for e in m.all() {
                if let Entity::Sign(s) = e {
                    said.push(s.to_string());
                }
            }
            for y in 0..m.h() {
                for x in 0..m.w() {
                    let mut g = Game::new(1, None);
                    g.map = map;
                    poke(&mut g, x, y);
                    while let Some(Event::Say(s)) = g.events.pop_front() {
                        said.push(s);
                    }
                }
            }
        }
        for m in [FLATS, ASH, FOUNDRY, STAR, WICK] {
            let mut g = Game::new(1, None);
            g.map = m;
            (TRACE.act)(&mut g, (0, 0));
            if let Some(Event::Say(s)) = g.events.pop_front() {
                said.push(s);
            }
        }
        assert!(said.len() > 20);
        for s in said {
            assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "{s}");
        }
    }

    // ------------------------------------------------------------ tricks
    fn bout(f: usize, mine: &[u16], level: u8) -> (Battle, Rng) {
        let l = legends().find(|l| l.flag == f).unwrap();
        let mut k = Kin::new(l.kin, level);
        k.train = [20; 4]; // so that nothing ends too soon
        k.hp = k.max_hp();
        (
            Battle::under(Weather::Clear, Foe::Rare(f), mine.iter().map(|m| Kin::new(*m, 50)).collect(), vec![k]),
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
    fn thundraught_breathes_out_on_the_second_and_bracing_leaves_it_breathless() {
        let took = |brace: bool| {
            let (mut b, mut r) = bout(THUNDRAUGHT, &[1, 3], 40);
            b.theirs[0].moves = vec![0];
            let usual = b.sides[1].stage[0];
            b.turn(Action::Brace, &mut r);
            assert_eq!(b.took[0], 0, "it only breathes in");
            let calm = b.bond_chance(BRIGHT);
            let a = if brace { Action::Brace } else { using(&mut b, 2) };
            b.turn(a, &mut r);
            assert!(b.took[0] > 0);
            assert_eq!((b.sides[1].stage[0], b.bond_chance(BRIGHT) > calm), (usual, brace));
            let hit = b.took[0];
            b.turn(Action::Brace, &mut r);
            assert_eq!(b.bond_chance(BRIGHT), calm);
            hit
        };
        assert!(took(true) < took(false));
    }

    #[test]
    fn calderon_minds_what_a_move_costs() {
        let (mut b, mut r) = bout(CALDERON, &[1, 3], 40);
        b.theirs[0].moves = vec![2];
        let (warm, usual) = (b.bond_chance(BRIGHT), b.sides[1].stage[0]);
        let a = using(&mut b, 0);
        b.turn(a, &mut r);
        b.theirs[0].heal_full();
        assert!(b.notes[HEAT] == 2 && b.sides[1].stage[0] == usual - 1 && b.bond_chance(BRIGHT) > warm);
        for n in 0..2 {
            b.theirs[0].heal_full();
            let a = using(&mut b, 25);
            b.turn(a, &mut r);
            assert_eq!(b.notes[HEAT], [6, 5][n]);
        }
        // The second one went over the edge.
        assert!(b.mine[0].hp < b.mine[0].max_hp() && b.mine[0].status == Status::Scorch);
    }

    #[test]
    fn chronocog_winds_itself_back_once() {
        let (mut b, mut r) = bout(CHRONOCOG, &[1, 3], 50);
        b.theirs[0].moves = vec![2];
        let mut then = 0;
        for n in 1..=8 {
            let before = b.theirs[0].hp;
            let a = using(&mut b, 0);
            b.turn(a, &mut r);
            if n == 2 {
                then = b.theirs[0].hp;
                assert!(then < b.theirs[0].max_hp());
            }
            if n == 5 {
                assert_eq!((b.theirs[0].hp, b.notes[WOUND]), (then, 1));
            } else {
                assert!(b.theirs[0].hp < before, "turn {n}");
            }
        }
    }

    #[test]
    fn starwarden_never_puts_out_a_free_move() {
        let (mut b, mut r) = bout(STARWARDEN, &[1, 3], 50);
        b.theirs[0].moves = vec![2];
        b.mine[0].moves = vec![0, 4, 11, 12];
        b.notes[NEXT] = 1;
        let big = b.bond_chance(BRIGHT);
        let mut next = 1;
        for n in 0..12 {
            b.theirs[0].heal_full();
            b.sides[0].focus = 6;
            assert!((0..4).all(|i| b.affordable(0, i) == (n == 0 || i as i32 != b.notes[DARK])) || n == 0);
            b.turn(if n == 0 { Action::Brace } else { Action::Move(0) }, &mut r);
            b.theirs[0].heal_full();
            assert_eq!(b.notes[DARK], next, "what it points at goes out next");
            next = b.notes[NEXT];
            assert!((1..4).contains(&next) && next != b.notes[DARK] && b.affordable(0, 0));
            assert_eq!(b.bond_chance(BRIGHT) > big, n > 0);
        }
        // A kin that can do nothing but one free thing is left alone.
        b.mine[0].moves = vec![0];
        for _ in 0..3 {
            b.turn(Action::Move(0), &mut r);
            assert!(b.affordable(0, 0));
        }
    }

    #[test]
    fn stillwick_only_ever_stands_there() {
        let (mut b, mut r) = bout(STILL, &[1, 3], 50);
        let hp = b.theirs[0].hp;
        for _ in 0..4 {
            b.turn(Action::Brace, &mut r);
        }
        assert!(b.over.is_none() && b.mine[0].hp == b.mine[0].max_hp());
        assert_eq!((b.bond_chance(LANTERN), b.bond_chance(BRIGHT)), (100, 0));
        let a = using(&mut b, 4);
        b.turn(a, &mut r);
        assert_eq!((b.over, b.theirs[0].hp, b.notes[STRUCK]), (Some(Outcome::Fled), hp, 1));
        let (mut b, mut r) = bout(STILL, &[1], 50);
        b.turn(Action::Item(LANTERN, 0), &mut r);
        assert_eq!(b.over, Some(Outcome::Caught));
    }

    /// `LEGEND_SHOTS=1 cargo test --lib legend_pictures` draws every map, puzzle state and scene into shots/lb_*.ppm.
    #[test]
    fn legend_pictures_two() {
        if std::env::var("LEGEND_SHOTS").is_err() {
            return;
        }
        let shot = |g: &mut Game, n: &str| {
            let was = std::mem::replace(&mut g.drawing, true);
            g.tick(0);
            save_ppm(&g.canvas, &format!("shots/lb_{n}.ppm"));
            g.drawing = was;
        };
        let to_menu = |g: &mut Game| {
            for _ in 0..500 {
                if g.arena().is_some_and(|a| a.screen().0 == 1) {
                    break;
                }
                g.tick(Pad::A);
                g.tick(0);
            }
        };
        for (i, v) in visits().iter().enumerate() {
            let (m, p, d) = v.door;
            let out = step(p, if i == 0 { LEFT } else { DOWN });
            let mut g = at(m, out, d, &[]);
            shot(&mut g, &format!("{i}_out"));
            let mut g = at(m, p, d, &[]);
            shot(&mut g, &format!("{i}_door"));
            let mut g = v.enter(&[]);
            wait(&mut g, 140);
            shot(&mut g, &format!("{i}_in"));
            walk(&mut g, [(7, 11), (9, 15), (10, 15), (9, 16)][i]);
            wait(&mut g, 60);
            shot(&mut g, &format!("{i}_a"));
            if i == 3 {
                let w = thread_answer(0);
                walk(&mut g, w[0]);
                for q in w[1..].iter().take(9) {
                    let d = (0..4).find(|d| step((g.x, g.y), *d) == *q).unwrap();
                    go(&mut g, d);
                }
                shot(&mut g, "3_b");
                let mut h = v.enter(&[]);
                walk_first(&mut h);
                shot(&mut h, "3_c");
                g = v.enter(&[]);
            }
            (v.solve)(&mut g);
            if i == 0 {
                g.story.legends_b.rods.done = false;
                g.story.legends_b.rods.clock = BREATH * 3;
                g.story.legends_b.open = 0;
                shot(&mut g, "0_strike");
                g.story.legends_b.rods.done = true;
            }
            wait(&mut g, 60);
            shot(&mut g, &format!("{i}_open"));
            if i == 1 {
                walk(&mut g, (9, 5));
                let mut h = v.enter(&[]);
                (h.x, h.y) = (9, 5);
                (h.from, h.stride) = ((9, 5), 0);
                wait(&mut h, 30);
                shot(&mut h, "1_fire");
                h.story.legends_b.vents.eased = [true; 6];
                wait(&mut h, 30);
                shot(&mut h, "1_cold");
            }
            let l = v.l;
            let p = super::super::legends_a::seat(&g).unwrap();
            let near = [DOWN, LEFT, RIGHT, UP].into_iter().map(|d| step(p, d)).find(|q| way(&g, *q).is_some()).unwrap();
            walk(&mut g, near);
            shot(&mut g, &format!("{i}_seat"));
            press(&mut g, p);
            wait(&mut g, 200);
            shot(&mut g, &format!("{i}_meets"));
            assert!(read(&mut g), "{}", l.id);
            to_menu(&mut g);
            shot(&mut g, &format!("{i}_fight"));
        }
        let mut g = village(&[WATCH]);
        shot(&mut g, "4_post");
        press(&mut g, POSTS[REAL]);
        for _ in 0..200 {
            if g.story.legends_b.hum.left > 0 {
                break;
            }
            g.tick(Pad::A);
            g.tick(0);
        }
        wait(&mut g, 50);
        shot(&mut g, "4_hum1");
        wait(&mut g, 110);
        shot(&mut g, "4_hum2");
        assert!(read(&mut g));
        to_menu(&mut g);
        shot(&mut g, "4_fight");
        let mut g = at(WICK, by(by(POSTS[REAL])), UP, &[WATCH, STILL]);
        shot(&mut g, "4_gone");
    }

    /// The first of the two star pictures.
    fn walk_first(g: &mut Game) {
        let w = thread_answer(0);
        walk(g, w[0]);
        for q in &w[1..] {
            let d = (0..4).find(|d| step((g.x, g.y), *d) == *q).unwrap();
            go(g, d);
        }
        walk(g, step(SKIES[0].gap, UP));
        walk(g, SKIES[1].stars[0]);
        for q in thread_answer(1)[1..].iter().take(26) {
            let d = (0..4).find(|d| step((g.x, g.y), *d) == *q).unwrap();
            go(g, d);
        }
    }
}
