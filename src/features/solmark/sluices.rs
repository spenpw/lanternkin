//! The Sluice House at the head of the Water Stair, where Hester Locke is Warden of the river.
//!
//! She sold the River Light and is glad that she did: it used to keep every boat on the river tied to one post, and the
//! night it went out they cast off, and became a town that travels. But nobody ever came to fetch it. It stands beside her in
//! its crate, paid for once a year, and she has told no one. She waits until the player has read as much in the Douters' log
//! (`LOG`). When she is beaten (`LOCKE`), the light goes up on the town's own mast, so that it goes where they go
//! (`RIVER_LIT`).
use super::{puzzles::*, river::keeper, river_art, river_people::*};
use crate::battle::Battle;
use crate::data::{Prize, BRIGHT, RILLHEART, SPEED};
use crate::engine::audio::{Sfx, Tune};
use crate::engine::rng::Rng;
use crate::features::evening::Part;
use crate::features::puzzle::{Piece::*, Room};
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{nooks::river as nooks, river::*};
use crate::game::{Event, Game};
use crate::story::{Duel, Gate, Trick};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[HOUSE_MAP],
    rooms: &[
        Room { map: SLUICES, area: [2, 43, 12, 54], flag: SLUICE },
        Room { map: SLUICES, area: [2, 32, 12, 42], flag: SLUICE + 1 },
        Room { map: SLUICES, area: [2, 20, 12, 31], flag: SLUICE + 2 },
        Room { map: SLUICES, area: [2, 8, 12, 19], flag: SLUICE + 3 },
    ],
    duels: &[
        keeper(BRISA, SLUICE_HAND_BRISA, (50, 88)),
        Duel {
            sight: 0,
            tune: Some(Tune::Warden),
            then: Some(up_the_mast),
            ..keeper(LOCKE, WARDEN_LOCKE, (45, 85))
        },
    ],
    gates: &[Gate {
        keeper: LOCKE,
        when: When::after(&[LOG]),
        text: "I'm the Warden here, yes. Hester Locke. I signed it, and I'd sign it again tomorrow, so you needn't look at me like that.\n\
            The crate? That's a crate.\n\
            You want to know where the lights go? So do I, some nights. There's a grey barge tied up below the second lock, and people \
            who write down everything. If they've written down everything... well. Go and read it, and then come and look at me like that.",
    }],
    tricks: &[THE_LOCK],
    beckons: |g, x, y| g.map == SLUICES && g.this_map().raw(x, y) == 'H' && g.flags[LOG] && !g.flags[LOCKE],
    // Closing the game half-way through the scene must not leave the light in its crate.
    loaded: |g| g.flags[RIVER_LIT] |= g.flags[LOCKE],
    ..Feature::PLAIN
};

/// Read from the bottom up: the doorstep, four rooms, and the Warden's own, with the crate.
const HOUSE_MAP: Map = Map {
    name: "The Sluice House",
    biome: Biome::Cave,
    tune: Tune::Vault,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "%%%%%%%%%%%%%%%",
        "%%%%ooooooo%%%%",
        "%%%ooo!ooooo%%%",
        "%%%ooooooocx%%%",
        "%%%oooHooooo%%%",
        "%%%ooooooooo%%%",
        "%%%%ooooooo%%%%",
        "%%%%%%%%ooo%%%%",
        // Boulders behind gates.
        "%%%%%%%%%%G%%%%",
        "%%qqqq3qqqqqq%%",
        "%%iqqq%qjqqqq%%",
        "%%%%3%%%%%2%%%%",
        "%%q7qqqq%qqqq%%",
        "%%qqqq7q1qqqq%%",
        "%%6%%%%%%%%4%%%",
        "%%qqqqqqqqqqq%%",
        "%%PqqqqqqqBhq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooEo%%",
        "%%ooooooooooo%%",
        // Mirrors.
        "%%%G%%%%%%%%%%%",
        "%%rqqqYqqqqq*%%",
        "%%qrqqqqnqqqq%%",
        "%%qqqqq%qqqqq%%",
        "%%qqqqnqqqqq<%%",
        "%%qqqqqqqqqqq%%",
        "%%qnqqq*qqqqq%%",
        "%%dqqqqqrq%q%%%",
        "%%qqqq%qqq%qq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooUo%%",
        "%%ooooooooooo%%",
        // Boulders.
        "%%%%%%%%%%G%%%%",
        "%%qqBqPqq%qqq%%",
        "%%qqq%qBq%O%q%%",
        "%%%q%qqqqOqq%%%",
        "%%qqq%qqqqqqq%%",
        "%%qq%q%q%%%qq%%",
        "%%qqqqqq%qqqq%%",
        "%%qqqBqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooSo%%",
        "%%ooooooooooo%%",
        // Levers, and the wheel.
        "%%%%%%%%G%%%%%%",
        "%%lqq%qkq%qqq%%",
        "%%qqq4qqq%qWq%%",
        "%%%1%%3%%%%%1%%",
        "%%qqq%qiq%qqq%%",
        "%%qqq5qqq4qq7%%",
        "%%%5%%1%%%%3%%%",
        "%%qqqqqqqqqqi%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        "%%%%%%%o%%%%%%%",
        "%%%%ooooooo%%%%",
        "%%%ooQoooooo%%%",
        "%%%oooooooMo%%%",
        "%%%%ooooooo%%%%",
        "%%%%%%%0%%%%%%%",
        "%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('0', 'o', Warp(WATERSTAIR, 'D', DOWN)),
        ('H', 'o', Keeper(LOCKE, DOWN)),
        ('Q', 'o', Keeper(BRISA, RIGHT)),
        ('M', 'o', Npc(crate::data::look::ELDER, LEFT, WHEEL_OILER)),
        ('!', 'o', Thing(&CRATED_LIGHT)),
        ('x', 'o', Thing(&PAYMENTS)),
        ('c', 'o', Nook(nooks::CELLAR, Find(&[Prize::Item(RILLHEART, 1), Prize::Item(BRIGHT, 6)]))),
        ('G', 'q', Piece(Gate(0, false))),
        ('N', 'o', Piece(Bell)),
        ('B', 'q', Piece(Boulder)),
        ('P', 'q', Piece(Plate)),
        ('O', 'q', Piece(Pit)),
        ('W', 'q', Piece(Wheel)),
        ('1', 'q', SHUT[0]),
        ('2', 'q', SHUT[1]),
        ('3', 'q', SHUT[2]),
        ('4', 'q', OPEN[0]),
        ('5', 'q', OPEN[1]),
        ('6', 'q', OPEN[2]),
        ('l', 'q', Piece(Lever(1))),
        ('7', 'q', Piece(Lever(2))),
        ('i', 'q', Piece(Lever(3))),
        ('j', 'q', Piece(Lever(4))),
        ('h', 'q', Piece(Lever(5))),
        ('k', 'q', Piece(Lever(6))),
        ('<', 'q', Piece(Lamp(LEFT))),
        ('*', 'q', Piece(Crystal)),
        ('Y', 'q', Piece(Prism)),
        ('n', 'q', MIRRORS[1]),
        ('r', 'q', MIRRORS[2]),
        ('d', 'q', MIRRORS[3]),
        ('X', 'o', Piece(Tablet(
            "SLUICES, FIRST FLOOR. Open one and another shuts. That isn't a fault, it's how a river works.",
        ))),
        ('S', 'o', Piece(Tablet(
            "SLUICES, SECOND FLOOR. Weights to be returned to the holes that they came from.",
        ))),
        ('U', 'o', Piece(Tablet(
            "SLUICES, THIRD FLOOR. This was the light's own room. It went round by mirrors to every landing on the river, and wherever it went, \
            the boats had to stay.",
        ))),
        ('E', 'o', Piece(Tablet(
            "SLUICES, TOP FLOOR. If you've come about the crate, there isn't one. H. L.",
        ))),
    ],
};

static CRATED_LIGHT: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::crated_light,
    act: |g, _| {
        g.say(if g.flags[RIVER_LIT] {
            "An empty crate, still a little warm. The label says PAID FOR, and under that, in another hand: RETURNED, WITH INTEREST. H. L."
        } else {
            "A tall crate, tied with string. It's been dusted, and quite recently. A thread of light comes out between two boards. The label says: \
            PAID FOR. KEEP IT UNTIL WE SEND."
        });
    },
};
static PAYMENTS: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::payments,
    act: |g, _| g.say("Eleven little bags of coin in a row, each with a year on it. Not one of them has been opened."),
};

// ---------------------------------------------------------------- the battle

/// Turns that the water takes to come up, and to go down again.
const REACH: i32 = 2;
/// Which turn of the reach it is, and whether the water is high.
const TURNS: usize = 0;
const HIGH_WATER: usize = 1;

/// The chamber fills for two turns and empties for two. While the water is high, whoever is slowest goes first.
const THE_LOCK: Trick = Trick {
    flag: LOCKE,
    start: |b| {
        b.say("Hester Locke leans on a lever, and water comes in round your feet. When it's high, the slow go first. When it's low, the quick do.")
    },
    speed: |b, side| if b.notes[HIGH_WATER] == 1 { -2.0 * b.stat(side, SPEED) } else { 0.0 },
    after: turn_the_water,
    gauge: |b| {
        let words = if b.notes[HIGH_WATER] == 1 {
            "High water: slowest first"
        } else {
            "Low water: quickest first"
        };
        let so_far = (b.notes[TURNS] + 1) as f32 / (REACH + 1) as f32;
        Some((words.into(), if b.notes[HIGH_WATER] == 1 { 1.0 - so_far / 2.0 } else { so_far / 2.0 }))
    },
    ..Trick::PLAIN
};

fn turn_the_water(b: &mut Battle, _: &mut Rng) {
    b.notes[TURNS] += 1;
    if b.notes[TURNS] < REACH {
        return;
    }
    b.notes[TURNS] = 0;
    b.notes[HIGH_WATER] ^= 1;
    b.say(if b.notes[HIGH_WATER] == 1 {
        "The gates thump, and the lock fills. High water! Now the slowest goes first."
    } else {
        "The gates groan, and the lock empties. Low water! Now the quickest goes first."
    });
}

// ---------------------------------------------------------------- the scene

/// Everything is decided before anybody speaks, so that the save has it whatever happens.
fn up_the_mast(g: &mut Game) {
    g.flags[RIVER_LIT] = true;
    g.say(
        "Hester Locke: Eleven years I've dusted it. I told myself that a deal's a deal. The truth is that I didn't want anyone to know it was \
        here, because then I'd have had to ask them.\n\
        So let's ask them. Take the other end of this crate. Mind the string, it's good string.",
    );
    g.events.push_back(Event::Do(|g| g.skip_to(Part::Night)));
    g.events.push_back(Event::Go(RAFTERING, 18, 14, UP));
    g.events.push_back(Event::Do(|g| {
        g.synth.sfx(Sfx::Beacon);
        g.say(
            "They ask everybody. It takes half the night, because everybody has something to say.\n\
            Some want it, and some don't, and an old man says that he won't be tied to a post again for all the lamps in the world. Then the \
            small girl from the last house says: So don't put it on a post. Put it on US.\n\
            There's a hook at the top of the mast that nobody has ever known the use of. It fits.\n\
            The River Light is burning!",
        );
        g.say(
            "Hester Locke: Look at that. It *sways*.\n\
            I'm still glad that we sold it, you know. We'd never have untied the boats. But I shall send those bags back, all eleven, and a note \
            that says thank you, and no. I ought to have learned to say the second half years ago.\n\
            That green night light in their book. It's an odd thing to put next to lighthouses, isn't it? Somebody wants it very badly, and wants it *lit*. \
            I keep thinking about that.",
        );
        g.autosave();
    }));
}
