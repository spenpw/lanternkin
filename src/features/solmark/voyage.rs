//! The Second Candle, and the crossing to Solmark.
//!
//! She sails once Tarnholm's story is over and there is a harbour light to steer home by. The first voyage takes a night:
//! the captain casts off (`CAST_OFF`, `AT_SEA`), the sun goes down over the passengers, and in the morning she lies at
//! Dimhaven's pier (`ACROSS`). After that she goes over in a moment, either way, whenever somebody asks.
//!
//! Nobody may be stranded. The gangway only ever leads to the land she lies at, `ACROSS` follows from where the player is
//! (`settle`), and at every sailing the ship becomes home, so that no lost battle can carry anybody over the sea.
use super::{art, people::*, places::*};
use crate::data::{look, Prize, HONEY};
use crate::engine::audio::{Sfx, Tune};
use crate::features::evening::Part;
use crate::features::quay::people as ashore;
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{nooks::solmark as nooks, quay::QUAY_LIT, solmark::*};
use crate::game::{Event, Game};
use crate::story::Line;
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    maps: &[CANDLE_MAP, BELOW_MAP],
    patches: &[
        Patch::Add(QUAY, &[(46, 32)], 'P', '=', If(READY, '~', &Thing(&PLANK))),
        Patch::Add(QUAY, &[(46, 33)], 'Y', '=', If(READY, '~', &Warp(CANDLE, '1', DOWN))),
        Patch::Add(QUAY, &[(44, 31)], 'U', '=', If(READY, '=', &Actor(MATE, DOWN, |g, _| g.meet_mate()))),
        // Three of the people who said they would come have come.
        Patch::Swap(SHIPYARD, '3', If(AT_HOME, '_', &Npc(look::INDIGO, LEFT, ashore::SAILMAKER))),
        Patch::Swap(LODGING, '4', If(AT_HOME, '_', &Npc(look::INDIGO, LEFT, ashore::MAP_MAKER))),
        Patch::Swap(MARKETROW, '5', If(AT_HOME, '_', &Npc(look::ELDER, DOWN, ashore::RETIRED_SAILOR))),
    ],
    lines: &[
        Line {
            map: SHIPYARD,
            mark: '2',
            when: READY,
            text: "She's finished! Mast, rudder, sails, and a captain who's brave enough for three. The Second Candle, at the end of \
                the far pier. I keep going down to look at her.",
        },
        Line {
            map: SHIPYARD,
            mark: '4',
            when: READY,
            text: "I did one of the important knots! I'm not going to say which. The master says it's holding very nicely.",
        },
        Line {
            map: QUAY,
            mark: 'H',
            when: When::after(&[LANDED]),
            text: "You went and looked! I saw you go, and I saw you come back in. I'm going to need a bigger book.",
        },
    ],
    beckons: |g, x, y| g.map == QUAY && g.this_map().raw(x, y) == 'U' && !g.flags[CAST_OFF],
    loaded: settle,
    arrive: first_steps,
    floor: art::deck,
    light: art::lights,
    ..Feature::PLAIN
};

/// She is finished, and there is a light to come home to.
pub(super) const READY: When = When::after(&[F_END, QUAY_LIT]);
const AT_HOME: When = When::before(&[CAST_OFF]);

const CANDLE_MAP: Map = Map {
    name: "The Second Candle",
    biome: Biome::Strand,
    tune: Tune::Harbour,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~1~~2~~~~~~~~~~~~~~",
        "~~~~~===================~~~~~~",
        "~~~~======m================~~~",
        "~~~~===w=====M=====M====l==~~~",
        "~~~~==C===d===E============~~~",
        "~~~~======c=========B======~~~",
        "~~~~~==================A~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    ],
    entities: &[
        ('1', '=', If(When::before(&[ACROSS, AT_SEA]), '~', &Warp(QUAY, 'Y', UP))),
        ('2', '=', If(When::after(&[ACROSS]).until(&[AT_SEA]), '~', &Warp(DIMHAVEN, 'g', UP))),
        ('d', '=', Warp(BELOWDECK, '1', UP)),
        ('w', '=', Thing(&WHEEL)),
        ('C', '=', Actor(CAPTAIN, RIGHT, |g, _| g.meet_captain())),
        ('m', '=', If(When::after(&[AT_SEA]), '=', &Npc(MATE, DOWN, MATE_AT_SEA))),
        ('M', '=', Thing(&MAST)),
        ('l', '=', Thing(&BOW_LAMP)),
        ('E', '=', If(When::after(&[CAST_OFF]), '=', &Npc(look::INDIGO, DOWN, SAILMAKER))),
        (
            'B',
            '=',
            If(When::after(&[CAST_OFF]), '=', &Actor(look::ELDER, DOWN, |g, _| g.say(g.latest(OLD_SAILOR)))),
        ),
        ('A', '=', If(When::after(&[CAST_OFF]), '=', &Npc(look::KEEPER, RIGHT, MAP_MAKER))),
        ('c', '=', Thing(&CRATES)),
    ],
};

const BELOW_MAP: Map = Map {
    name: "Below Deck",
    tune: Tune::Harbour,
    rows: &[
        "||||||||||||||||||||||",
        "|k_z__z__z_|_hh__kk_k|",
        "|__________|_________|",
        "|______________2_____|",
        "|_z__z__z__|___tttt__|",
        "|__________|___tttt_3|",
        "|e______4__|_________|",
        "||||||||||||1|||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(CANDLE, 'd', DOWN)),
        ('2', '_', Host(COOK)),
        ('3', '_', Npc(look::MINER, LEFT, STOWAWAY)),
        ('4', '_', Npc(look::ROSE, UP, SEASICK)),
        ('z', '_', Thing(&BUNK)),
        ('e', '_', Nook(nooks::SHIP, Find(&[Prize::Item(HONEY, 5)]))),
    ],
    ..ROOM
};

/// Where the player wakes after losing, from any sailing until they rest at a hearth ashore: beside the cook.
const BUNKSIDE: (usize, i32, i32) = (BELOWDECK, 14, 3);
/// Where she lands people: the end of the pier at Lanternquay, and of the one at Dimhaven.
const PIERS: [(usize, i32, i32); 2] = [(QUAY, 46, 31), (DIMHAVEN, 25, 33)];

static PLANK: maps::Thing = maps::Thing { solid: false, draw: art::plank, act: |_, _| {} };
static MAST: maps::Thing = maps::Thing {
    solid: true,
    draw: art::mast,
    act: |g, _| g.say("A mast as thick as a barrel. Somebody has cut a small candle into it, and the date."),
};
static BOW_LAMP: maps::Thing = maps::Thing {
    solid: true,
    draw: art::bow_lamp,
    act: |g, _| {
        g.say("The bow lantern. It was lit from the Harbour Light, and the captain checks on it more often than on the crew.")
    },
};
static CRATES: maps::Thing = maps::Thing {
    solid: true,
    draw: art::crates,
    act: |g, _| {
        g.say("Lamp oil, honey, forty yards of rope, and a crate marked \"SPARE LANTERNS, IN CASE THEY'D LIKE SOME\".")
    },
};
static WHEEL: maps::Thing = maps::Thing {
    solid: true,
    draw: art::wheel,
    act: |g, _| g.say("The wheel. It turns a little by itself, like a cat pretending not to be interested."),
};
static BUNK: maps::Thing = maps::Thing {
    solid: true,
    draw: art::bunk,
    act: |g, _| {
        if !g.flags[AT_SEA] {
            return g.say("A bunk with a patchwork blanket. It creaks when the ship does.");
        }
        g.events.push_back(Event::Ask(
            "Your bunk. The ship goes up, and down, and up. Sleep until morning?".into(),
            vec![Event::Do(morning)],
        ));
    },
};

/// The land the ship is at counts as where its passengers are: for the map screen, and for who can reach whom.
pub(crate) fn moored(g: &Game) -> usize {
    match g.map {
        CANDLE | BELOWDECK if g.flags[ACROSS] => DIMHAVEN,
        map => map,
    }
}

/// Puts the ship on the player's side of the sea, and their home as well. A save only ever says otherwise if somebody
/// wrote it by hand, but then nobody would come home from it.
fn settle(g: &mut Game) {
    match g.map {
        CANDLE | BELOWDECK => {}
        map => (g.flags[ACROSS], g.flags[AT_SEA]) = (in_solmark(map), false),
    }
    let home = g.home.0;
    let elsewhere = in_solmark(home) != g.flags[ACROSS] && !matches!(home, CANDLE | BELOWDECK);
    if elsewhere {
        g.home = BUNKSIDE;
    }
}

fn first_steps(g: &mut Game) {
    if g.map != DIMHAVEN || g.flags[LANDED] || !g.flags[CAST_OFF] {
        return;
    }
    g.flags[LANDED] = true;
    g.say(
        "The planks are wet and cold, and it is very quiet. There are lamp posts all the way up the hill, and nothing at all on \
        top of them.\n\
        Somewhere behind a shutter, somebody says: What's that? It's *moving*. It's... warm.\n\
        They mean your lantern.",
    );
}

/// The first voyage begins, and with it the evening.
fn cast_off(g: &mut Game) {
    (g.flags[CAST_OFF], g.flags[AT_SEA]) = (true, true);
    g.home = BUNKSIDE;
    g.skip_to(Part::Night);
    g.synth.sfx(Sfx::Door);
    g.say(
        "Ropes splash. The sails come down with a noise like a hundred people shaking out one tablecloth, and Lanternquay begins to \
        slide away behind you.\n\
        Everybody on the quay is waving. The Harbour Light swings round, and round again, until it is as small as a candle.\n\
        Then it's night, and there is only the sea. You can walk about, and there's a bunk for you below.",
    );
    g.autosave();
}

/// The first voyage ends.
fn morning(g: &mut Game) {
    (g.flags[AT_SEA], g.flags[ACROSS]) = (false, true);
    g.home = BUNKSIDE;
    g.skip_to(Part::Day);
    g.mend_all();
    g.synth.sfx(Sfx::Level);
    g.say(
        "You wake because the ship has stopped creaking. Feet run overhead, and a voice calls down the hatch.\n\
        Captain Fairlead: Land! Everybody up! Land, and a pier to tie up to, and not one light to find it by. I felt my way in \
        with a boathook.",
    );
    g.autosave();
}

/// There or back again, without the night.
fn sail(g: &mut Game) {
    let to = !g.flags[ACROSS];
    g.flags[ACROSS] = to;
    g.home = BUNKSIDE;
    g.synth.sfx(Sfx::Splash);
    let (map, x, y) = PIERS[to as usize];
    g.events.push_back(Event::Go(map, x, y, UP));
}

fn harbour(across: bool) -> &'static str {
    if across {
        "Dimhaven"
    } else {
        "Lanternquay"
    }
}

impl Game {
    fn offer_to_sail(&mut self, who: &str) {
        let to = harbour(!self.flags[ACROSS]);
        self.events.push_back(Event::Ask(
            format!("{who}: The wind's with us whichever way we point her. Shall we go over to {to}?"),
            vec![Event::Do(sail)],
        ));
    }

    /// Mate Tolly Splice, at the foot of the gangway in either harbour.
    pub(super) fn meet_mate(&mut self) {
        if self.flags[LANDED] {
            return self.offer_to_sail("Tolly");
        }
        self.say(
            "Tolly: Tolly Splice, first mate! And there she is. The Second Candle, sails and all. They finished her the day the light \
            came back, near enough.\n\
            We're going right across. Nobody's been for years. The captain wants somebody aboard who's good with lamps, and she's \
            heard about you. Everybody has.",
        );
        self.events.push_back(Event::Ask(
            "Tolly: There's a bunk for you, and room for all your kin. Coming aboard?".into(),
            vec![Event::Go(CANDLE, 12, 8, DOWN)],
        ));
    }

    /// Captain Fairlead, at the wheel.
    fn meet_captain(&mut self) {
        if self.flags[AT_SEA] {
            self.say(
                "Captain Fairlead: Listen to that. Nothing! I do like a night with nothing in it.\n\
                There used to be lights all along that shore, my grandmother said. So many that you'd steer by the gaps. I'd have \
                given a lot to see that.",
            );
            return self.events.push_back(Event::Ask(
                "Captain Fairlead: Go below and sleep, if you like. Or keep me company until it gets light?".into(),
                vec![Event::Do(morning)],
            ));
        }
        if self.flags[LANDED] {
            return self.offer_to_sail("Captain Fairlead");
        }
        if self.flags[ACROSS] {
            return self.say(
                "Captain Fairlead: There's your land. After you! You've got the lantern.\n\
                We'll stay tied up here as long as you like. Whenever you want to go home, tell Tolly or me, and home we go.",
            );
        }
        self.say(
            "Captain Fairlead: So you're the one with the lantern. Isaura Fairlead. Welcome aboard the Second Candle.\n\
            The first Candle went across when I was small, and didn't find a single light to come in by. So she turned round. I've \
            thought about that ever since.",
        );
        self.events.push_back(Event::Ask(
            "Captain Fairlead: It's one night's sailing, and we can turn for home whenever you say. Ready to cast off?"
                .into(),
            vec![Event::Do(cast_off)],
        ));
    }
}
