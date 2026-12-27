//! Little Raftering, the town that floats, and how it gets about.
//!
//! The river above the first lock is in three reaches, and there's only water enough to keep one of them full. Each has a
//! landing with a sluice wheel. Whoever turns a wheel lets the water in there, and the town comes with it, because the town
//! is on top. So it lies at the landing whose wheel was turned last, and anybody can see where that is: on the boards by
//! the wheels, from the town's own tiller, and on the map screen.
//!
//! Nobody can be stranded by it:
//! - Whatever the flags say, exactly one of `Mooring`'s three conditions holds, so the town is always somewhere, and has
//!   exactly one gangway out.
//! - Each landing has a wheel on dry land that works for everyone, always, and brings the town there.
//! - It only ever moves because somebody by a wheel or at the tiller asked for it, and both stand well out of its way.
//!   Nothing that shuts when it leaves was ground that anyone could be standing on.
use super::{people::CHILD_LOOK, places::*, river_art, river_people::*};
use crate::data::{look, Prize, HONEY, LANTERN};
use crate::engine::audio::Sfx;
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{nooks::river as nooks, river::*};
use crate::game::{Event, Game};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature { maps: &[TOWN_MAP, HEARTH_MAP, HOMES_MAP], ..Feature::PLAIN };

/// Where the town lies: by the road in the Sedgeways, at the Holm in the middle of them, or up at the Water Stair.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mooring {
    Low,
    Middle,
    Top,
}

use Mooring::*;

pub(super) const LOW: When = When::before(&[MID, HIGH]);
pub(super) const MIDDLE: When = When::after(&[MID]).until(&[HIGH]);
pub(super) const TOP: When = When::after(&[HIGH]);

impl Mooring {
    pub const ALL: [Mooring; 3] = [Low, Middle, Top];

    pub fn now(flags: &[bool]) -> Mooring {
        match (flags[MID], flags[HIGH]) {
            (_, true) => Top,
            (true, false) => Middle,
            (false, false) => Low,
        }
    }

    pub fn settle(self, flags: &mut [bool]) {
        (flags[MID], flags[HIGH]) = (self == Middle, self == Top);
    }

    pub fn place(self) -> &'static str {
        ["the Low Landing, by the road", "the Holm", "the Water Stair"][self as usize]
    }

    /// The landing that a wheel stands at.
    fn of_wheel(map: usize, mark: char) -> Mooring {
        match (map, mark) {
            (WATERSTAIR, _) => Top,
            (_, 'y') => Middle,
            _ => Low,
        }
    }
}

const TOWN_MAP: Map = Map {
    name: "Little Raftering",
    roof: 0xb8604a,
    lvls: (44, 47),
    rows: &[
        "~~~~~~~~~~~~~~~~~~~~~~~~7~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~=~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~RRRRRRR~~~~~=~~~~RRRRR~~~~~~",
        "~~RRRRR~~~~~RRRRRRR~~~=====~~RRRRR~~~~~~",
        "~~RRRRR~~~~~RRRRRRR~~~=.,.=~~RRRRR~~~~~~",
        "~~RRRRR~~~~=WwWwWwW=~~=.T.J~~WwWwW~~~~~~",
        "~~WwWwW~~~~=WwW2WwW=~~=...=~=WW5WW=~*~~~",
        "~=WW3WW=~~==========~~=====~=======~~~~~",
        "~===E===~~=========================~~~~~",
        "~============B======U====P=~~~F=~~~~~~~~",
        "~~~=~~~~~~=================~~~==~~~~~~~~",
        "~~~=~~*~~~=======M=========~~==~~~~~~~~~",
        "~~~=~~~~~~====Q====C=======~~=~~~~~~~~~~",
        "~~~==~~~~~=================~~==~~~~~~~~~",
        "6====~~~~~===========A====S~~~=~~~~~~~~~",
        "~~~==~~~~~=============================1",
        "~~~=~~~~~~==K=========G=============~~~~",
        "~~==~~~~~~~============~~~~~~~==~~~~~~~~",
        "~~=~~~~~~~~~=====~~~~==~~~~~~~==~~~~~~~~",
        "~====~~~~~~~==~~~~~~~~=~~~~~=====~~~~~~~",
        "~=.,=~~*~~~~~=~~~RRRRR=~~~~~=.HN=~*~~~~~",
        "~=T.==========~~~RRRRR=~~~~~=.T.=~~~~~~~",
        "~=.I.~~~~~~~~~~~~RRRRR=~~~~~=,..=~~~~~~~",
        "~=..=~~~~~*~~~~~~WwWwW=~~~~~=====~~~~~~~",
        "~====~~~~~~~~~~~~WW9WW=~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~==O====~~~*~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~=====~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    ],
    entities: &[
        ('1', '=', If(LOW, '~', &Warp(SEDGEWAYS, 't', RIGHT))),
        ('6', '=', If(MIDDLE, '~', &Warp(SEDGEWAYS, 'm', LEFT))),
        ('7', '=', If(TOP, '~', &Warp(WATERSTAIR, 't', UP))),
        ('2', 'D', Warp(HRAFT, '1', UP)),
        ('3', 'D', Warp(RAFTHOMES, '1', UP)),
        ('5', 'D', Warp(RAFTHOMES, '2', UP)),
        ('9', 'D', Warp(RAFTHOMES, '3', UP)),
        ('M', '=', Thing(&MAST)),
        ('A', '=', Actor(TILLERWOMAN, DOWN, |g, _| g.meet_bess())),
        ('B', '=', Npc(look::MOSS, RIGHT, MARKET_WOMAN)),
        ('C', '=', Npc(CHILD_LOOK, DOWN, RAFT_CHILD)),
        ('E', '=', Npc(look::ELDER, DOWN, OLD_BOATMAN)),
        ('F', '=', Npc(look::SAILOR, RIGHT, PLANK_LAYER)),
        ('G', '=', Npc(look::INDIGO, LEFT, LETTER_CARRIER)),
        ('H', '.', Npc(look::ROSE, LEFT, HOME_AT_LAST)),
        ('I', '.', Npc(look::MOSS, UP, RAFT_GARDENER)),
        ('J', '.', Asker(12, look::KEEPER, DOWN)),
        ('K', '=', Npc(look::MINER, UP, MILLER)),
        ('O', '=', Npc(CHILD_LOOK, DOWN, LAMP_CHILD)),
        ('P', '=', Npc(look::KEEPER, DOWN, GLAD_OF_IT)),
        ('Q', '=', Npc(look::ELDER, LEFT, NOT_SO_GLAD)),
        ('U', '=', Npc(look::ROSE, DOWN, NET_MENDER)),
        ('S', '=', Sign(
            "LITTLE RAFTERING\nYou are here. So are we, for now.\nGangways: east for the road, west for the Holm, north for the Water Stair. One at a time, please.",
        )),
        ('N', '.', Nook(nooks::CHIMNEY, Find(&[Prize::Item(LANTERN, 6), Prize::Item(HONEY, 4)]))),
    ],
    ..RIVER
};

const HEARTH_MAP: Map = Map {
    name: "The Floating Hearth",
    rows: &[
        "||||||||||||||||||||||",
        "|kk__bb__hh__bb__kkpk|",
        "|__________2______3__|",
        "|_________________ccc|",
        "|p____rrrrrrrrr_____p|",
        "|_tt__rrrrrrrrr__tt__|",
        "|_tt4_rrrrrrrrr_5tt__|",
        "|_____rrrrrrrrr______|",
        "|p__6_____________p__|",
        "||||||||||1|||||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(RAFTERING, '2', DOWN)),
        ('2', '_', Host(HEARTH_KEEPER)),
        ('3', '_', Shop(look::MOSS)),
        ('4', '_', Npc(look::SAILOR, LEFT, SEASICK_GUEST)),
        ('5', '_', Npc(look::MINER, RIGHT, SOUP_JUDGE)),
        ('6', '_', Npc(look::INDIGO, RIGHT, RIVER_WRITER)),
    ],
    ..ROOM
};

/// Three houses: a clerk's, with a great many spoons; the lamp boatman's; and the doctor's.
const HOMES_MAP: Map = Map {
    name: "Raftering Houses",
    rows: &[
        "||||||||||||||||||||||||||||||||||||",
        "|kk__hh_bb||hh__kk__kk||bb_hh_kk_kk|",
        "|_______bb||__________||bb_________|",
        "|__4______||___6______||____8______|",
        "|_tt___5__||_____tt_7_||_tt____9___|",
        "|_tt______||p____tt___||_tt________|",
        "|p_______p||_________p||p_________p|",
        "||||||1||||||||||2|||||||||||3||||||",
    ],
    entities: &[
        ('1', 'x', Warp(RAFTERING, '3', DOWN)),
        ('2', 'x', Warp(RAFTERING, '5', DOWN)),
        ('3', 'x', Warp(RAFTERING, '9', DOWN)),
        ('4', '_', Npc(look::ELDER, DOWN, SPOON_WOMAN)),
        ('5', '_', Npc(look::SAILOR, LEFT, SPOON_HUSBAND)),
        ('6', '_', Npc(look::SAILOR, DOWN, LAMP_BOATMAN)),
        ('7', '_', Npc(CHILD_LOOK, LEFT, BOATMANS_GIRL)),
        ('8', '_', Npc(look::KEEPER, DOWN, DOCTOR)),
        ('9', '_', Npc(look::ROSE, LEFT, PATIENT)),
    ],
    ..ROOM
};

static MAST: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::town_mast,
    act: |g, _| {
        g.say(if g.flags[RIVER_LIT] {
            "The River Light, hung from the town's mast. It sways a little, and every shadow in Little Raftering sways with it. Underneath, \
            painted small: IT COMES WITH US."
        } else {
            "The mast in the middle of town. It's never had a sail. There's a hook at the top, which people have used for washing, flags, \
            and one goat."
        })
    },
};

/// At every landing. Turning it fills that reach.
pub(super) static SLUICE_WHEEL: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::sluice_wheel,
    act: |g, at| {
        let here = Mooring::of_wheel(g.map, g.this_map().raw(at.0, at.1));
        g.stand_at_the_wheel(here);
    },
};

fn arrive_at(g: &mut Game, landing: Mooring) {
    landing.settle(&mut g.flags);
    g.synth.sfx(Sfx::Splash);
    // Everything goes dark for a moment, and there it is.
    let (map, x, y, dir) = (g.map, g.x, g.y, g.dir);
    g.events.push_back(Event::Go(map, x, y, dir));
    g.events.push_back(Event::Do(Game::autosave));
}

fn call_the_town(g: &mut Game, landing: Mooring) {
    arrive_at(g, landing);
    g.say(
        "The wheel goes round as easily as a tap. Somewhere a gate thumps, and the water comes up over the stones.\n\
        Then something large and full of windows slides out of the reeds, with washing on the line and somebody still frying onions. \
        A gangway comes down. Little Raftering has arrived.",
    );
}

fn cast_off(g: &mut Game, landing: Mooring) {
    arrive_at(g, landing);
    g.say(match landing {
        Low => {
            "Bess Quant: Down we go! Mind your soup!\n\
            The reeds slide by, and then stop. The gangway's down on the east side, by the road."
        }
        Middle => {
            "Bess Quant: Holm next! Anyone for the Holm?\n\
            The whole town turns once round, slowly, like a cat lying down. The gangway's down on the west side."
        }
        Top => {
            "Bess Quant: Up the river! Hold on to your hats, and your hens!\n\
            The town noses in below the locks and stops with a bump. All the doorbells ring. The gangway's down on the north side."
        }
    });
}

impl Game {
    fn stand_at_the_wheel(&mut self, here: Mooring) {
        let now = Mooring::now(&self.flags);
        if now == here {
            return self.say(&format!(
                "A sluice wheel, and a painted board to show how deep the water is. It says FULL. The town lies here, at {}.",
                here.place()
            ));
        }
        self.events.push_back(Event::Ask(
            format!(
                "A sluice wheel, and a painted board to show how deep the water is. It says LOW. The town is at {}. Turn the wheel, and bring \
                it here?",
                now.place()
            ),
            vec![Event::Do(match here {
                Low => |g| call_the_town(g, Low),
                Middle => |g| call_the_town(g, Middle),
                Top => |g| call_the_town(g, Top),
            })],
        ));
    }

    /// Bess Quant, at the tiller. She takes the town one landing up or down.
    fn meet_bess(&mut self) {
        let now = Mooring::now(&self.flags);
        self.say(self.latest(BESS));
        self.say(&format!("Bess Quant: We're at {} just now.", now.place()));
        match now {
            Low => self.offer_to_move("up to the Holm", |g| cast_off(g, Middle)),
            Top => self.offer_to_move("down to the Holm", |g| cast_off(g, Middle)),
            Middle => {
                self.offer_to_move("up to the Water Stair", |g| cast_off(g, Top));
                self.events.push_back(Event::Do(|g| {
                    if Mooring::now(&g.flags) == Middle {
                        g.offer_to_move("down to the road", |g| cast_off(g, Low));
                    }
                }));
            }
        }
    }

    fn offer_to_move(&mut self, way: &str, go: fn(&mut Game)) {
        self.events
            .push_back(Event::Ask(format!("Bess Quant: Shall we take her {way}?"), vec![Event::Do(go)]));
    }
}
