//! The Well House in Nooning, where Ida Welling is Warden of the pool.
//!
//! Its puzzle is made of buckets. Two of them hang on every rope, each with a landing at the top and one at the bottom, and
//! when one goes down its partner comes up. A bucket can be ridden from wherever it is. So a ride never only moves the
//! rider: it also fetches or takes away a bucket somewhere else. As the same bucket always goes straight back again, no ride
//! can ever shut anybody in, and nothing needs to be put back. Which end each rope is at is kept in the save (`Buckets`).
//!
//! Ida won't hear of a light until somebody has seen the bottom of her well (`CISTERN`). When she's beaten the bucket goes right
//! down, and comes up with the last lamp of Evernoon in it (`WELL_LIT`). Nobody takes the well back.
use super::{evernoon_art, nooning_people::*, places::ROOM, river::keeper};
use crate::battle::{Action, Battle, FOE, PLAYER};
use crate::data::{look, Prize, BRIGHT, HONEY, RILLHEART};
use crate::engine::audio::{Sfx, Tune};
use crate::features::evening::Part;
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{desert::*, nooks::desert as nooks};
use crate::game::{Event, Game};
use crate::story::{Duel, Gate, Trick};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[HOUSE_MAP],
    save: |g| match g.desert.buckets {
        0 => String::new(),
        buckets => format!("buckets {buckets}\n"),
    },
    load: |g, key, numbers| {
        if let ("buckets", [buckets]) = (key, numbers) {
            g.desert.buckets = *buckets as u32 & ALL_ROPES;
        }
    },
    duels: &[
        keeper(TAM, BUCKET_BOY, (50, 90)),
        Duel {
            sight: 0,
            tune: Some(Tune::Warden),
            then: Some(right_to_the_end),
            ..keeper(IDA, WARDEN_WELLING, (45, 85))
        },
    ],
    gates: &[Gate { keeper: IDA, when: When::after(&[CISTERN]), text: IDA_WAITS }],
    tricks: &[THE_NOONING],
    bump: |g, x, y| g.map == WELLHOUSE && landing_at((x, y)).is_some(),
    beckons: |g, x, y| g.map == WELLHOUSE && g.this_map().raw(x, y) == 'H' && g.flags[CISTERN] && !g.flags[IDA],
    // Closing the game half-way through the scene must not leave the town in the dark.
    loaded: |g| g.flags[WELL_LIT] |= g.flags[IDA],
    ..Feature::PLAIN
};

/// Read from the bottom up: the doorstep, three shafts, and the well.
const HOUSE_MAP: Map = Map {
    name: "The Well House",
    biome: Biome::Buried,
    tune: Tune::Vault,
    rows: &[
        "%%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%%ooooUooxo%%%%",
        "%%%%oooHooooo%%%%",
        "%%%%ooooooooo%%%%",
        "%%%%%%%%%q%%%%%%%",
        "%%%%%%%k%q%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%kkk%%%%%kkk%%%",
        "%%%qqq%%%%%qqq%%%",
        "%%%qqq%%%%%qqq%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%kkk%%%%%kkk%%%",
        "%%%qqq%%%%%qqq%%%",
        "%%%qqq%%%%%qqq%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%%%%%kkk%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%%q%%%%%%%%",
        "%%%%o5ooooooo%%%%",
        "%%%%ooooooooo%%%%",
        "%%%%ooooooooo%%%%",
        "%%%%%%%%%q%%%%%%%",
        "%%%%%%%k%q%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%kkk%%k%k%%kkk%%",
        "%%qqq%%qqq%%qqq%%",
        "%%qqq%%qqq%%qqq%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%%%%%kkk%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%%q%%%%%%%%",
        "%%%%o6ooooooo%%%%",
        "%%%%ooooooooo%%%%",
        "%%%%ooooooooo%%%%",
        "%%%%%%%%%q%%%%%%%",
        "%%%%%%%k%q%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%k%k%%%%%k%k%%%",
        "%%%qqq%%%%%qqq%%%",
        "%%%qqq%%%%%qqq%%%",
        "%%%%%%%%%%%%%%%%%",
        "%%%%%%%kkk%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%qqq%%%%%%%",
        "%%%%%%%%q%%%%%%%%",
        "%%%%oooQooooo%%%%",
        "%%%%ooooooSoo%%%%",
        "%%%%oooooooMo%%%%",
        "%%%%ooooooooo%%%%",
        "%%%%%%%%0%%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('0', 'o', Warp(NOONING, '8', DOWN)),
        ('H', 'o', Keeper(IDA, DOWN)),
        ('Q', 'o', Keeper(TAM, RIGHT)),
        ('M', 'o', Npc(look::ELDER, LEFT, ROPE_LISTENER)),
        ('U', 'o', Thing(&WELL_HEAD)),
        ('k', 'q', Thing(&LANDING)),
        ('S', 'o', Sign(
            "Two buckets to a rope. When one goes down, its partner comes up.\nFace a bucket and step in. It always brings you back. Elbows in, please. I. W.",
        )),
        ('5', 'o', Sign(
            "Chalked on the wall: IF THE ONE YOU WANT IS AT THE WRONG END, RIDE ITS PARTNER.",
        )),
        ('6', 'o', Sign(
            "Chalked on the wall: TAM IS NOT TO RIDE THESE WITH HIS DINNER. Under it, in another hand: TOO LATE.",
        )),
        ('x', 'o', Nook(nooks::WELL_SHELF, Find(&[Prize::Item(RILLHEART, 1), Prize::Item(BRIGHT, 8), Prize::Item(HONEY, 4)]))),
    ],
    ..ROOM
};

// ---------------------------------------------------------------- buckets

type Spot = (i32, i32);

/// Two buckets on one rope. The first goes between the first two landings, and its partner between the others.
struct Rope {
    ends: [Spot; 4],
}

/// The ropes of each shaft. As long as a rope's bit in `Desert::buckets` is down, its buckets are at the first landing and the last.
const SHAFTS: [&[Rope]; 3] = [
    &[
        Rope { ends: [(7, 50), (3, 46), (5, 46), (11, 46)] },
        Rope { ends: [(13, 46), (8, 50), (9, 50), (7, 42)] },
    ],
    &[
        Rope { ends: [(7, 34), (7, 30), (12, 30), (7, 26)] },
        Rope { ends: [(2, 30), (9, 30), (8, 34), (3, 30)] },
        Rope { ends: [(4, 30), (13, 30), (14, 30), (9, 34)] },
    ],
    &[
        Rope { ends: [(3, 14), (3, 10), (4, 10), (7, 18)] },
        Rope { ends: [(11, 14), (4, 14), (5, 14), (11, 10)] },
        Rope { ends: [(8, 18), (12, 14), (12, 10), (13, 14)] },
        Rope { ends: [(7, 6), (9, 18), (13, 10), (5, 10)] },
    ],
];
const ALL_ROPES: u32 = (1 << 9) - 1;
/// The row where somebody stands who has just climbed out at the far side of each shaft. Nobody gets out anywhere else on it.
const FAR_SIDE: [i32; 3] = [43, 27, 7];
const COLOURS: [&str; 4] = ["red", "blue", "green", "yellow"];

/// One place where a bucket stops.
#[derive(Clone, Copy)]
pub(super) struct Landing {
    pub shaft: usize,
    /// Its rope: within the shaft, for the colour, and among all of them.
    pub rope: usize,
    pub bit: usize,
    /// Which of the rope's two buckets stops here.
    pub partner: bool,
    /// Whether that bucket is here when the bit is up.
    up: bool,
    /// The bucket's other landing.
    other: Spot,
}

pub(super) fn landing_at(spot: Spot) -> Option<Landing> {
    let mut bit = 0;
    for (shaft, ropes) in SHAFTS.iter().enumerate() {
        for (rope, Rope { ends }) in ropes.iter().enumerate() {
            if let Some(end) = ends.iter().position(|end| *end == spot) {
                // The first bucket starts at end 0 and the second at end 3, and each swaps with its neighbour.
                let up = end == 1 || end == 2;
                return Some(Landing { shaft, rope, bit, partner: end > 1, up, other: ends[end ^ 1] });
            }
            bit += 1;
        }
    }
    None
}

/// Whether a bucket hangs here. In a shaft that has been climbed once every landing has one of its own, and stays so.
pub(super) fn bucket_here(g: &Game, landing: Landing) -> bool {
    g.flags[WELLS + landing.shaft] || (g.desert.buckets >> landing.bit & 1 == 1) == landing.up
}

static LANDING: maps::Thing = maps::Thing { solid: true, draw: evernoon_art::landing, act: |g, spot| g.step_in(spot) };

impl Game {
    fn step_in(&mut self, spot: Spot) {
        let Some(landing) = landing_at(spot) else { return };
        let (colour, band) = (COLOURS[landing.rope], if landing.partner { ", with a white band" } else { "" });
        if !bucket_here(self, landing) {
            return self.say(&format!(
                "A {colour} rope{band}, and no bucket. It's at its other landing. It'll come if its partner goes: the other {colour} one{}.",
                if landing.partner { ", without a band" } else { ", with the white band" }
            ));
        }
        self.desert.buckets ^= 1 << landing.bit;
        self.synth.sfx(Sfx::Roll);
        let (x, y) = landing.other;
        self.events.push_back(Event::Go(WELLHOUSE, x, y + 1, DOWN));
        self.events.push_back(Event::Do(Game::climbed));
    }

    /// Out of the bucket. The first time at the far side of a shaft, somebody ties on the buckets that were missing.
    fn climbed(&mut self) {
        let Some(shaft) = (0..3).find(|shaft| self.y == FAR_SIDE[*shaft]) else {
            return;
        };
        if !std::mem::replace(&mut self.flags[WELLS + shaft], true) {
            self.synth.sfx(Sfx::Solve);
            self.toast = (150, "The way is open!".into());
            self.autosave();
        }
    }
}

static WELL_HEAD: maps::Thing = maps::Thing {
    solid: true,
    draw: evernoon_art::well_head,
    act: |g, _| {
        g.say(if g.flags[WELL_LIT] {
            "The well. The rope goes all the way down now, and hums. If you lean over, you can hear the river going past, like somebody turning over in bed."
        } else {
            "The well. The rope goes down into the dark, and stops at a knot. By the knot there's a very old label. NOT TO THE END."
        })
    },
};

// ---------------------------------------------------------------- the battle

/// Every so many turns it's noon.
const ROUND: i32 = 3;
/// Whoever is still working at noon loses one part in this many of their health, and whoever rests gets one part in that many.
const SCORCHED: i32 = 7;
const RESTED: i32 = 6;

/// Every third turn is noon. Whoever braces then has a rest in the shade, and is mended. Whoever does anything else is out in the sun.
const THE_NOONING: Trick = Trick {
    flag: IDA,
    start: |b| {
        b.say("Ida pulls back the roof. Every third turn is noon! Whoever braces then has a rest in the shade. Whoever doesn't is out in the sun.")
    },
    // She has lived here all her life, but she never did know when to stop.
    choose: |b, rng| {
        let worn = b.kin(FOE).hp * 3 < b.kin(FOE).max_hp() * 2;
        (noon_in(b) == 1 && worn && rng.pct(55)).then_some(Action::Brace)
    },
    after: |b, _| {
        if b.turns % ROUND == 0 {
            noon(b);
        }
    },
    gauge: |b| {
        let left = noon_in(b);
        let words = match left {
            1 => "It's NOON! Brace, and rest".into(),
            2 => "Noon in 1 turn".into(),
            _ => format!("Noon in {} turns", left - 1),
        };
        Some((words, (ROUND + 1 - left) as f32 / ROUND as f32))
    },
    ..Trick::PLAIN
};

/// Turns until noon has been and gone, counting this one.
fn noon_in(b: &Battle) -> i32 {
    ROUND - b.turns % ROUND
}

fn noon(b: &mut Battle) {
    for side in [PLAYER, FOE] {
        if !b.kin(side).alive() {
            continue;
        }
        let (label, most) = (b.label(side), b.kin(side).max_hp());
        if matches!(b.acts[side], Some(Action::Brace)) {
            b.say(format!("Noon! {label} dozes in the shade."));
            b.mend(side, most / RESTED);
        } else {
            b.say(format!("Noon! {label} is out in the sun."));
            // Nobody is knocked out by the weather.
            let burn = (most / SCORCHED).min(b.kin(side).hp - 1);
            b.hurt(side, burn);
        }
    }
}

// ---------------------------------------------------------------- the scene

/// Everything is decided before anybody speaks, so that the save has it whatever happens.
fn right_to_the_end(g: &mut Game) {
    g.flags[WELL_LIT] = true;
    g.say(
        "Ida Welling: Right. That's enough being careful. Tam! Let it go. Let it ALL go.\n\
        The rope runs out, and out. The knot goes past, and nobody breathes. And then, a very long way down, something goes *splosh*.\n\
        It sounds like the best thing that anybody in this room has ever heard.",
    );
    g.say(
        "She winds it up herself. It takes a long time, and she counts under her breath, and then she stops counting. There's a glow on the wall of the shaft.\n\
        In the bucket, up to its knees in water, there's a small lamp. It's lit. On the handle hangs a label, in two sorts of handwriting. \"It was left on for somebody \
        late. We rather think that it's you. L. and D.\"",
    );
    g.events.push_back(Event::Do(|g| g.skip_to(Part::Night)));
    g.events.push_back(Event::Go(NOONING, 24, 33, UP));
    g.events.push_back(Event::Do(|g| {
        g.synth.sfx(Sfx::Beacon);
        g.say(
            "They hang it up where the old one was, still in its bucket. The light goes out over the water, and comes back, and goes round again.\n\
            Nooning is alight!",
        );
        g.say(
            "Ida Welling: It isn't ours, mind. We sold ours, and I'd do it again, and nobody's asking for the well back. This one's only *staying* with us. I can live with \
            a guest.\n\
            Somebody splashed just now. Did you hear? I didn't say a word.\n\
            Go and get something to eat. Old Tarrant's been standing at the hearth door for ten minutes, looking at a plate.",
        );
        g.autosave();
    }));
}
