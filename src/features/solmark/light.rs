//! How the cold coast gets its light back: the Lamplighters' Walk under Dimhaven, and Gaffer Tine at the end of it.
//!
//! The bargain: three hundred street lamps and a lighthouse are on the bill of sale (`BILL`), and the town has been paid
//! for them for eleven years. The small flame that they were all lit from is not on it. Nobody asked about it, and Tine
//! kept quiet. The town could light everything from it tonight and keep the money too. It won't: the Reeve has promised to
//! pay all of it back, a year for a year, and nobody cheered. Then Tine, who never stopped going out with his ladder, finds
//! out whether the flame can stand a wind. With that he is Warden (`TINE`), and the coast is lit (`COAST_LIT`).
use super::{art, people::*, places::*, puzzles::*};
use crate::battle::Battle;
use crate::engine::audio::{Sfx, Tune};
use crate::features::evening::Part;
use crate::features::puzzle::{Emblem, Piece::*, Room};
use crate::features::Feature;
use crate::flags::solmark::*;
use crate::game::{Event, Game};
use crate::story::{Duel, Trick};
use crate::world::maps::{self, Entity::*, *};

/// The Reeve and Tine are down there once the last room is open, and until the lamps are lit.
pub(super) const ALL_OPEN: usize = WALK + 4;
pub(super) const DOWN_BELOW: When = When::after(&[ALL_OPEN]).until(&[COAST_LIT]);

pub static FEATURE: Feature = Feature {
    maps: &[WALK_MAP],
    rooms: &[
        Room { map: LAMPWALK, area: [2, 58, 12, 65], flag: WALK },
        Room { map: LAMPWALK, area: [2, 46, 12, 57], flag: WALK + 1 },
        Room { map: LAMPWALK, area: [2, 34, 12, 45], flag: WALK + 2 },
        Room { map: LAMPWALK, area: [2, 22, 12, 33], flag: WALK + 3 },
        Room { map: LAMPWALK, area: [2, 10, 12, 21], flag: ALL_OPEN },
    ],
    duels: &[Duel {
        late: true,
        sight: 0,
        tune: Some(Tune::Warden),
        then: Some(up_goes_the_light),
        ..Duel::new(TINE, WARDEN_TINE, (45, 85))
    }],
    tricks: &[THE_ROUND],
    lines: ONCE_LIT,
    beckons: |g, x, y| g.map == LAMPWALK && g.this_map().raw(x, y) == 'R' && !g.flags[TINE],
    // Closing the game half-way through the scene must not leave a beaten Warden in the dark.
    loaded: |g| g.flags[COAST_LIT] |= g.flags[TINE],
    floor: art::hatch,
    ..Feature::PLAIN
};

/// Five rooms, read from the bottom up, and the Pilot at the end.
const WALK_MAP: Map = Map {
    name: "The Lamplighters' Walk",
    biome: Biome::Cave,
    tune: Tune::Vault,
    lit_by: ALL_OPEN,
    rows: &[
        "%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%",
        "%%%%%^ooo^%%%%%",
        "%%%%ooo!ooo%%%%",
        "%%%%ooooooo%%%%",
        "%%%%ooTooRo%%%%",
        "%%%%ooooooo%%%%",
        "%%%%%ooooo%%%%%",
        "%%%%ooo%%%%%%%%",
        "%%%%o%%%%%%%%%%",
        // A boulder behind gates.
        "%%%%G%%%%%%%%%%",
        "%%qqq%qqq2qqq%%",
        "%%qqq%iqq%qhq%%",
        "%%%%3%%%6%%%6%%",
        "%%qlq%qqq3qqq%%",
        "%%qqq3qkq%qqq%%",
        "%%2%%%%%%%5%%%%",
        "%%qqqqqqqhqBq%%",
        "%%qqqqPqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooSo%%",
        "%%ooooooooooo%%",
        // Levers, and the wheel.
        "%%%%%%%G%%%%%%%",
        "%%qiW%qqq%qqq%%",
        "%%qqq3qjq%hqq%%",
        "%%%3%%%%5%%%%%%",
        "%%qqq%qqq%lqq%%",
        "%%qqq2qqq4qqq%%",
        "%%%%2%%3%%%1%%%",
        "%%qqqqqqq7qqq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        // Mirrors.
        "%%%%%%%G%%%%%%%",
        "%%cqqqqqbqqqq%%",
        "%%qcqqYqqqq*q%%",
        "%%qqqqqqq%q%q%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqqq%qqqqq%%",
        "%%qdqqqqcqqqq%%",
        "%%*qqqbqqqqq<%%",
        "%%qqq%qqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooUo%%",
        "%%ooooooooooo%%",
        // Boulders.
        "%%%%G%%%%%%%%%%",
        "%%q%qqqq%%q%q%%",
        "%%qBP%O%%qqqq%%",
        "%%qq%qqqqqqqq%%",
        "%%q%qqqqqq%%%%%",
        "%%qqqq%q%q%%q%%",
        "%%Pq%qBqqq%qq%%",
        "%%qqqqqBqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNooooooooo%%",
        "%%ooooooooooo%%",
        "%%%%%%%o%%%%%%%",
        // The round.
        "%%%%%%%G%%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qmqqwqqtqqv%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooEo%%",
        "%%ooooooooooo%%",
        "%%%%%ooooo%%%%%",
        "%%%%%%ooo%%%%%%",
        "%%%%%%%o%%%%%%%",
        "%%%%%%%0%%%%%%%",
    ],
    entities: &[
        ('0', 'o', Warp(DIMHOMES, 'H', DOWN)),
        ('T', 'o', If(DOWN_BELOW, 'o', &Keeper(TINE, DOWN))),
        ('R', 'o', If(DOWN_BELOW, 'o', &Actor(REEVE, LEFT, |g, _| g.reeve_below()))),
        ('!', 'o', Thing(&PILOT)),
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
        ('i', 'q', Piece(Lever(3))),
        ('h', 'q', Piece(Lever(5))),
        ('j', 'q', Piece(Lever(4))),
        ('k', 'q', Piece(Lever(6))),
        ('7', 'q', Piece(Lever(2))),
        ('<', 'q', Piece(Lamp(LEFT))),
        ('*', 'q', Piece(Crystal)),
        ('Y', 'q', Piece(Prism)),
        ('b', 'q', MIRRORS[1]),
        ('c', 'q', MIRRORS[2]),
        ('d', 'q', MIRRORS[3]),
        ('t', 'q', Piece(Bowl(0, Emblem::Wave, "A bowl with a wave on it. Underneath, in chalk: QUAY."))),
        ('m', 'q', Piece(Bowl(1, Emblem::Leaf, "A bowl with a leaf on it. Underneath, in chalk: HILL."))),
        ('v', 'q', Piece(Bowl(2, Emblem::Brick, "A bowl with bricks on it. Underneath, in chalk: SQUARE."))),
        ('w', 'q', Piece(Bowl(3, Emblem::Kettle, "A bowl with a kettle on it. Underneath, in chalk: MINE."))),
        ('E', 'o', Piece(Tablet(
            "The lamplighter's round, for whoever comes after.\n\
            The quay is first, for the boats are late. Then up the hill, for the old folk wait. The square once the market has gone. \
            My own door last, and the kettle on.",
        ))),
        ('U', 'o', Piece(Tablet(
            "One flame can light three hundred lamps and be no smaller for it.\nWe tested this. It took all evening.",
        ))),
        ('X', 'o', Piece(Tablet(
            "The doors here were built by a man who locked himself out a great deal. The great wheel frees them all.",
        ))),
        ('S', 'o', Piece(Tablet(
            "Last room. Somebody has cut a ladder into the wall, and under it forty-one small lines. Then, further down and fainter, eleven more.",
        ))),
    ],
    ..ROOM
};

static PILOT: maps::Thing = maps::Thing {
    solid: true,
    draw: art::pilot,
    act: |g, _| {
        g.say(if g.flags[COAST_LIT] {
            "The Pilot. It looks no different. You'd never think it had just given away three hundred and sixty-two lights."
        } else {
            "A flame the size of a thumb, in a cracked glass. A brass plate says: THE PILOT. LIGHT OTHERS FROM ME. PLEASE PUT ME BACK."
        });
    },
};

// ---------------------------------------------------------------- the battle

/// How many lamps there are on his round, and in which note he keeps count.
const LAMPS: i32 = 4;
const BURNING: usize = 0;
/// A hit that takes at least one part in this many of his kin's health blows a lamp out.
const GUST: i32 = 4;

/// Tine lights a lamp every turn. When all four burn his kin warm themselves at them, and he starts again. Hit hard, and
/// the wind blows one out.
const THE_ROUND: Trick = Trick {
    flag: TINE,
    start: |b| {
        b.say("Tine sets four little lamps along the wall. One a turn, that's his round. A good hard hit makes a draught.")
    },
    after: next_lamp,
    gauge: |b| Some((format!("Lamps lit: {} of {LAMPS}", b.notes[BURNING]), b.notes[BURNING] as f32 / LAMPS as f32)),
    ..Trick::PLAIN
};

fn next_lamp(b: &mut Battle, _: &mut crate::engine::rng::Rng) {
    if b.took[1] * GUST >= b.kin(1).max_hp() {
        if b.notes[BURNING] > 0 {
            b.notes[BURNING] -= 1;
            b.say("That was a draught! One of the lamps goes out.");
        }
        return;
    }
    if !b.kin(1).alive() {
        return;
    }
    b.notes[BURNING] += 1;
    if b.notes[BURNING] < LAMPS {
        return;
    }
    b.notes[BURNING] = 0;
    let warmth = b.kin(1).max_hp() / 4;
    b.mend(1, warmth);
    b.set_focus(1, b.sides[1].focus + 1);
    let who = b.label(1);
    b.say(format!("All four lamps burn, and {who} warms itself. Then Tine starts his round again."));
}

// ---------------------------------------------------------------- the scene

/// Everything is decided before anybody speaks, so that the save has it whatever happens.
fn up_goes_the_light(g: &mut Game) {
    g.flags[COAST_LIT] = true;
    g.say(
        "Reeve Haddow: Then that's settled. Sign here, Gaffer. No, under \"Warden\".\n\
        He writes it slowly, one letter and then the next, like somebody with a long street in front of him.\n\
        He lights his pole at the Pilot, and puts the little glass back where it was.",
    );
    g.events.push_back(Event::Do(|g| g.skip_to(Part::Night)));
    g.events.push_back(Event::Go(DIMHAVEN, 24, 19, UP));
    g.events.push_back(Event::Do(|g| {
        g.synth.sfx(Sfx::Beacon);
        g.say(
            "The quay first. Then the hill. One window after another comes open, all the way up.\n\
            He leaves the lighthouse for last. For a moment nothing happens, ninety feet up, among the pickles. Then the whole bay is there, \
            every wave of it, as if it had only been waiting to be asked.\n\
            Nobody says anything. Somebody starts to cry, and somebody else says that it's the light, it gets in your eyes.\n\
            The Coast Light is burning!",
        );
        g.say(
            "Reeve Haddow: There. Now we can see what it cost.\n\
            I've put the first year's payment in the post. Ten more to go. It will be a thin winter, and I'll be blamed for it, and quite right.\n\
            Perpetua will have seen that from the lock. Go on. Somebody up that river is waiting for a crate of our lamps, and I'd like them to have \
            a letter instead.",
        );
        g.autosave();
    }));
}

impl Game {
    /// The Reeve beside the Pilot, with the town's account book under her arm.
    fn reeve_below(&mut self) {
        self.say(
            "Reeve Haddow: Eleven years I've walked about on top of this.\n\
            It isn't on the bill. I've read it four times on the way down. Street lamps, bedside candles, one lighthouse. Nobody asked for the \
            flame they were lit from, and he never mentioned it.\n\
            So it's ours. We could light every lamp on the coast from it tonight, and keep the money too. All quite legal. It's just what \
            they would do.",
        );
        self.say(
            "Reeve Haddow: I went round the town this morning, door by door. I said that if it burns, we pay them back. All eleven years, one a year, \
            on the first of the month. The boats are mended and the children are fed, and I'd sign for that again. But it was never free.\n\
            Nobody cheered. They all said yes.\n\
            There's one thing missing. A light needs a Warden, and ours went off inland with a purse. I know who I'd ask. Go and see if he'll \
            have it.",
        );
    }

    /// Tine at home, once he knows what the player has read.
    pub(super) fn meet_tine(&mut self) {
        self.say(self.latest(LAMPLIGHTER));
        if !self.flags[BILL] {
            return;
        }
        self.say(
            "Gaffer Tine: There's something that isn't on that paper, and I've carried it about for eleven years. Move the rug.\n\
            It's the Lamplighters' Walk. It goes under the whole town, and there's a flame at the end of it. The Pilot. Every lamp on this coast was \
            lit from that one. They never asked about it. I never said. I don't sleep well.\n\
            It's all locks and riddles, to keep apprentices out. You go that way, on young knees. I'll go round by the cellars, and I'm fetching \
            the Reeve. She ought to be there.",
        );
    }
}
