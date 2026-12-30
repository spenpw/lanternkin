//! The Halfway House on the Red Stairs, where Mabel Tarry, Warden of the sand and leader of the caravan, stands still.
//!
//! Its puzzle is made of raked sand. Each yard wants one set of footprints that goes over all of it, everywhere once and nowhere
//! twice. Treading on a footprint, or stepping off the sand, smooths it, and that's all that can go wrong: nothing in a yard
//! ever gets in anybody's way but its stones, and those never move. Footprints aren't saved, so a game that is loaded in the
//! middle of a yard starts with smooth sand.
//!
//! Mabel's bargain was a good one: a timetable, and nobody lost, for as long as she is never late. She comes here once she has had
//! an invitation to supper (`ASKED`), and when she's beaten she's late for the first time. So the brass posts go, as agreed, and the
//! Douters ought to give the Lead Lamp back, and say why they can't just yet. The caravan lights the old lamps along the
//! road from Nooning's (`SANDS_LIT`).
use super::{desert_people::*, evernoon_art, hours::lies_here, places::ROOM, river::keeper};
use crate::battle::{Action, Battle, FOE, PLAYER};
use crate::data::{Prize, BOLTHEART, BRIGHT, LANTERN};
use crate::engine::audio::{Sfx, Tune};
use crate::engine::rng::Rng;
use crate::features::evening::Part;
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{desert::*, nooks::desert as nooks};
use crate::game::{Event, Game};
use crate::story::{Duel, Trick};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[HOUSE_MAP],
    duels: &[
        keeper(JUNO, OUTRIDER_JUNO, (50, 90)),
        Duel {
            sight: 0,
            tune: Some(Tune::Warden),
            then: Some(late_for_once),
            ..keeper(TARRY, WARDEN_TARRY, (45, 85))
        },
    ],
    tricks: &[ALL_CHANGE],
    arrive: |g| g.desert.tracks.clear(),
    step: |g| {
        g.tread_the_yard();
        false
    },
    blocks: |g, x, y| g.gate_shut(x, y),
    bump: |g, x, y| g.gate_shut(x, y),
    beckons: |g, x, y| g.map == HALFWAY && g.this_map().raw(x, y) == 'H' && g.flags[ASKED] && !g.flags[TARRY],
    // Closing the game half-way through the scene must not leave the road in the dark.
    loaded: |g| g.flags[SANDS_LIT] |= g.flags[TARRY],
    ..Feature::PLAIN
};

/// Read from the bottom up: the doorstep, three yards, and a parlour with one chair.
const HOUSE_MAP: Map = Map {
    name: "The Halfway House",
    biome: Biome::Buried,
    tune: Tune::Vault,
    rows: &[
        "%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%",
        "%%qqqqqqqxq%%",
        "%%qqnqHqqqq%%",
        "%%qqqqqqqqq%%",
        "%%%%%%G%%%%%%",
        "%%%yyyyyyy%%%",
        "%%%yyy@yyy%%%",
        "%%%yyyy@yy%%%",
        "%%%yyy@@yy%%%",
        "%%%yyyyyyy%%%",
        "%%%%%%q%%%%%%",
        "%%qqqqqqqwq%%",
        "%%qqqqqqqqq%%",
        "%%qqqqqqqqq%%",
        "%%%%%%G%%%%%%",
        "%%%yyyy@@%%%%",
        "%%%@yyyyy%%%%",
        "%%%yy@yyy%%%%",
        "%%%yyyyyy%%%%",
        "%%%yyyyyy%%%%",
        "%%%%%%q%%%%%%",
        "%%qrqqqqqqq%%",
        "%%qqqqqqqqq%%",
        "%%qqqqqqqqq%%",
        "%%%%%%G%%%%%%",
        "%%%%y@yyy%%%%",
        "%%%%yyy@y%%%%",
        "%%%%yyyyy%%%%",
        "%%%%yyyyy%%%%",
        "%%%%%%q%%%%%%",
        "%%qqqQqqqqq%%",
        "%%qqqqqqqSq%%",
        "%%qqqqqqqqq%%",
        "%%qqqqqqqqq%%",
        "%%%%%%0%%%%%%",
        "%%%%%%%%%%%%%",
    ],
    entities: &[
        ('0', 'q', Warp(REDSTAIRS, '2', DOWN)),
        ('H', 'q', If(When::after(&[ASKED]).until(&[SANDS_LIT]), 'q', &Keeper(TARRY, DOWN))),
        ('Q', 'q', Keeper(JUNO, RIGHT)),
        ('G', 'q', Thing(&GATE)),
        ('y', 'q', Thing(&RAKED_SAND)),
        ('@', 'q', Thing(&YARD_STONE)),
        ('n', 'q', Thing(&ONE_CHAIR)),
        ('S', 'q', Sign(
            "THE HALFWAY HOUSE. Raked daily.\nLeave ONE set of footprints. Go over all of the sand, everywhere once and nowhere twice. \
            If you tread on your own, it's smoothed, and you may start again from there. M. T.",
        )),
        ('r', 'q', Sign("A card on the wall: A GOOD ROUTE GOES INTO EVERY CORNER ON THE WAY PAST. IT NEVER HAS TO GO BACK FOR ONE.")),
        ('w', 'q', Sign("A card on the wall: DRIVERS! THERE IS NO SUCH THING AS A SHORT CUT. THERE IS ONLY A BIT THAT YOU'VE MISSED.")),
        ('x', 'q', Nook(nooks::LOST_PROPERTY, Find(&[Prize::Item(BOLTHEART, 1), Prize::Item(BRIGHT, 8), Prize::Item(LANTERN, 6)]))),
    ],
    ..ROOM
};

static ONE_CHAIR: maps::Thing = maps::Thing {
    solid: true,
    draw: evernoon_art::one_chair,
    act: |g, _| {
        g.say(if g.flags[SANDS_LIT] {
            "Mabel Tarry's chair. There's a cushion on it now, and a second chair next to it. The rake has a scarf on."
        } else if g.flags[ASKED] {
            "One chair, as clean as the day it was bought. It has never been sat in. Mabel Tarry is standing next to it."
        } else {
            "One chair, as clean as the day it was bought. On it there's a card: BACK WHEN ASKED. M. T.\n\
            She'll be with her caravan. It's on the timetable."
        })
    },
};

// ---------------------------------------------------------------- the yards

pub(super) static RAKED_SAND: maps::Thing =
    maps::Thing { solid: false, draw: evernoon_art::raked_sand, act: |_, _| {} };
static YARD_STONE: maps::Thing = maps::Thing {
    solid: true,
    draw: evernoon_art::yard_stone,
    act: |g, _| {
        g.say("A stone, with the sand raked round it in rings. It looks very calm. It's the only thing here that's ever sat down.")
    },
};
pub(super) static GATE: maps::Thing = maps::Thing {
    solid: false,
    draw: evernoon_art::yard_gate,
    act: |g, (_, y)| {
        if !g.flags[RAKED + yard_of(y)] {
            g.say("A gate, with a brass rake on it. It opens when there's one set of footprints over the whole yard: everywhere once, and nowhere twice.")
        }
    },
};

/// Rows of the three yards with their gates, from the bottom one up.
const YARDS: [std::ops::RangeInclusive<i32>; 3] = [25..=30, 15..=21, 5..=11];

/// Which yard this row belongs to. Only asked about rows that do.
pub(super) fn yard_of(y: i32) -> usize {
    YARDS.iter().position(|rows| rows.contains(&y)).unwrap_or(0)
}

impl Game {
    fn gate_shut(&self, x: i32, y: i32) -> bool {
        lies_here(self, x, y, &GATE) && !self.flags[RAKED + yard_of(y)]
    }

    /// A step is done. On raked sand it leaves a footprint, and what that means is seen to.
    fn tread_the_yard(&mut self) {
        if self.map != HALFWAY {
            return;
        }
        let here = (self.x, self.y);
        if !lies_here(self, here.0, here.1, &RAKED_SAND) {
            return self.desert.tracks.clear();
        }
        let yard = yard_of(here.1);
        if self.flags[RAKED + yard] {
            return;
        }
        if self.desert.tracks.contains(&here) {
            self.desert.tracks.clear();
            self.synth.sfx(Sfx::Puff);
            self.toast = (110, "Trodden twice! The sand is smooth again.".into());
        }
        self.desert.tracks.push(here);
        if self.desert.tracks.len() == sand_in(yard) {
            self.flags[RAKED + yard] = true;
            self.synth.sfx(Sfx::Solve);
            self.toast = (150, "The way is open!".into());
            self.autosave();
        }
    }
}

/// How many tiles of sand there are in a yard.
fn sand_in(yard: usize) -> usize {
    let m = &MAPS[HALFWAY];
    YARDS[yard].clone().map(|y| m.rows[y as usize].matches('y').count()).sum()
}

// ---------------------------------------------------------------- the battle

/// Every so many turns the whistle goes.
const TURNS: i32 = 3;

/// Every third turn the whistle goes, and both sides have to send in whoever is next in line. A side that has changed of its own
/// accord in that very turn is let off.
const ALL_CHANGE: Trick = Trick {
    flag: TARRY,
    start: |b| {
        b.say("Mabel looks at her watch. Every third turn it's ALL CHANGE! Whoever is out goes to the back, and the next in line comes in.")
    },
    after: |b, _: &mut Rng| {
        if b.turns % TURNS == 0 {
            blow_the_whistle(b);
        }
    },
    gauge: |b| {
        let left = TURNS - b.turns % TURNS;
        let words = if left == 1 {
            "ALL CHANGE after this turn!".into()
        } else {
            format!("All change in {left} turns")
        };
        Some((words, (TURNS + 1 - left) as f32 / TURNS as f32))
    },
    ..Trick::PLAIN
};

fn blow_the_whistle(b: &mut Battle) {
    b.say("The whistle goes. All change!");
    for side in [PLAYER, FOE] {
        // Whoever has just fallen is seen to in the usual way.
        if matches!(b.acts[side], Some(Action::Swap(_))) || !b.kin(side).alive() {
            continue;
        }
        let (at, team) = (b.sides[side].at, b.team(side));
        let next = (1..team.len()).map(|on| (at + on) % team.len()).find(|kin| team[*kin].alive());
        if let Some(next) = next {
            b.enter(side, next);
        }
    }
}

// ---------------------------------------------------------------- the scene

/// Everything is decided before anybody speaks, so that the save has it whatever happens.
fn late_for_once(g: &mut Game) {
    g.flags[SANDS_LIT] = true;
    g.say(
        "Mabel Tarry takes off her watch, and looks at it for a while. Then she sits down in the chair.\n\
        Outside, a long way off, something goes *ting*. And then something nearer. Ting. Ting. Ting. All down the road the brass posts are going back into the sand, one after \
        another, quite gently, as was agreed.\n\
        Mabel Tarry: Nineteen. That's that, then. I'm late. ...I'm *hungry*. Come on.",
    );
    g.events.push_back(Event::Do(|g| g.skip_to(Part::Night)));
    g.events.push_back(Event::Go(NOONING, 17, 14, UP));
    g.events.push_back(Event::Do(|g| {
        g.say(
            "There's a person in grey at the hearth door, holding their hat. \"Good evening. The bargain's over, so you ought to have the Lead Lamp back. We're very strict about \
            that. Only it can't be spared just now. It's holding something up. It's very nearly ready.\" They look as if they'd like to say more, and they don't.\n\
            Mabel Tarry: Then keep it warm. We've brought our own.",
        );
        g.say(
            "She doesn't mean herself. Behind her stands the whole caravan. Nobody went on without her. They've been down to the pool, and lit every lantern that they have at \
            the light in the bucket.",
        );
    }));
    g.events.push_back(Event::Go(SANDS, 32, 19, DOWN));
    g.events.push_back(Event::Do(|g| {
        g.synth.sfx(Sfx::Beacon);
        g.say(
            "They dig all night. Where every brass post was, there's an old lamp post, up to its neck. They dig, and they pull, and somebody lights it, and they go on to the next.\n\
            By the time that the sky is turning pale, you can see the road. All of it, from the jungle to the Red Stairs.\n\
            The great desert is alight!",
        );
        g.say(
            "Mabel Tarry: Look at that. You could be as late as you liked, along there.\n\
            I'd better go. He's put it back in the oven *twice*. You'll come by, won't you? And go up and see that station, while you're about. They're ever so proud of it. It hasn't got a train.",
        );
        g.autosave();
    }));
}
