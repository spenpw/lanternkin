//! Evernoon, the city under the Dry Reach, which never had a night.
//!
//! Its doors go by the sun. Some only open while it is up (`SUN_DOOR`), and some only once it's down (`MOON_DOOR`), so the way
//! through leads from bed to bed (`BED`): there are three of them, and each can turn the day round. Nobody can be shut in.
//! Whoever stands in a doorway may always walk on, time goes by for everybody who walks, and from every room, by day and by
//! night, there is a way to a bed and on to the way out. tests/desert.rs tries all of it.
//!
//! At the far end two Douters sit by the last lamp of the desert, and behind them hangs a bucket that belongs to Nooning.
//! Looking at that (`CISTERN`) is what the first Warden needs, and it opens the way straight back to the entrance, by day and by night (`WAY_OUT`).
//!
//! What the pictures on the walls say is true, but nobody down here can explain it, and nobody should: see
//! docs/SECOND_LAND.md.
use super::{desert_people::*, evernoon_art, hours::lies_here, places::ROOM, river::keeper};
use crate::data::{Prize, BRIGHT, COALHEART, DEW, FOCUS_KNOT, HONEY};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{desert::*, nooks::desert as nooks};
use crate::game::{Event, Game};
use crate::story::{Duel, Pair};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[CITY_MAP],
    duels: &[
        keeper(PHYLLIDA, DIGGER_PHYLLIDA, (50, 90)),
        Duel { pair: Pair::Two, ..keeper(LULLABY, LULL_AND_DROWSE, (45, 86)) },
    ],
    enter: |g, _| g.desert.doors = None,
    tick: Game::mind_the_doors,
    blocks: |g, x, y| g.door_shut(x, y),
    bump: |g, x, y| g.door_shut(x, y),
    beckons: |g, x, y| g.map == EVERNOON && g.this_map().raw(x, y) == 'K' && g.flags[LULLABY] && !g.flags[CISTERN],
    light: evernoon_art::lights,
    ..Feature::PLAIN
};

/// Nine rooms, three by three. The way in is at the bottom, and the last lamp at the top.
const CITY_MAP: Map = Map {
    name: "Evernoon",
    biome: Biome::Buried,
    tune: Tune::Grotto,
    wild: &[(312, 11), (315, 11), (316, 9), (311, 8), (313, 6)],
    lvls: (52, 54),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%qqqqqqqqq%%%~~~K~~~%%%qqqqqqqqq%",
        "%qeqqqqqqq%qqqqqqqqq6q%qqqqqqqBq%",
        "%uuuuqqqqq%qqZqQqOqqqq%qqqqqqqqq%",
        "%uuuuuqqqqaqqqqqqqqqqqAqqquqqqqq%",
        "%quuuqqqqq%qqqqqqqqqqq%qquuuqqqq%",
        "%qqqqqqqqq%qqqqqqqqqqq%qqqqqqqqq%",
        "%%%%%q%%%%%%%%%%d%%%%%%%%%%q%%%%%",
        "%%%%%q%%%%%%%%%%d%%%%%%%%%%a%%%%%",
        "%qqqqqqqqq%qqqqqqqqq5q%qqqqqqqqq%",
        "%qquuuqqqq%qqqqqqqqqqq%qqqqqqqBq%",
        "%uuuuuuqqq%qqiqqqqqiqq%qqqiqqqqq%",
        "%qquuuuqqqqqqPqqqqqqqqqqqqqqqqqq%",
        "%qqqqqqqqq%quuuqqqqqqq%qqqqqqqqq%",
        "%qqqqqqqqq%qqquqqqqqqq%qqqqqqqqq%",
        "%%%%%A%%%%%%%%%%A%%%%%%%%%%a%%%%%",
        "%%%%%q%%%%%%%%%%q%%%%%%%%%%q%%%%%",
        "%qqqqqqqqq%q4qqqqqqqqq%qqqqqqqqq%",
        "%qBqqqqqqq%qqqqqqqqqqq%qqqqquqqq%",
        "%qqqqqqiqq%qqiqqqqqiqq%qqquuuuqq%",
        "%qqqqqqqqqaqqqqqqqqqqqAqquuuuuqq%",
        "%qqqqqqqqq%qqqqqqqqqSq%qquuuuqfq%",
        "%qqqqqqqqq%qqqqqqqqqqq%qqqqqqqqq%",
        "%%%%%%%%%%%%%%%%1%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'q', Warp(RIVERBED, 'H', DOWN)),
        ('A', 'q', Thing(&SUN_DOOR)),
        ('a', 'q', Thing(&MOON_DOOR)),
        ('d', 'q', If(When::after(&[CISTERN]), '%', &Thing(&PLAIN_DOOR))),
        ('B', 'q', Thing(&BED)),
        ('i', 'q', Thing(&PILLAR)),
        ('4', 'q', Thing(&FIRST_PICTURE)),
        ('5', 'q', Thing(&SECOND_PICTURE)),
        ('6', 'q', Thing(&THIRD_PICTURE)),
        ('Z', 'q', Thing(&LATE_LAMP)),
        ('K', '~', Thing(&BUCKET)),
        ('P', 'q', Keeper(PHYLLIDA, DOWN)),
        ('Q', 'q', Keeper(LULLABY, DOWN)),
        ('O', 'q', Actor(DROWSE, DOWN, |g, _| g.meet_pair(LULLABY))),
        ('S', 'q', Sign(
            "Phyllida's notes, on a stick. \"Doors with a SUN open by day. Doors with a MOON open after dark. The city had three beds, and I've made them up. Lie down, \
            and it'll be the other one. DON'T sit in the doorways, you'll be swept.\"",
        )),
        ('e', 'q', Nook(nooks::SPARE_ROOM, Find(&[Prize::Item(COALHEART, 1), Prize::Item(HONEY, 5)]))),
        ('f', 'q', Nook(nooks::TREASURY, Find(&[Prize::Charm(FOCUS_KNOT), Prize::Item(BRIGHT, 7), Prize::Item(DEW, 6)]))),
    ],
    ..ROOM
};

// ---------------------------------------------------------------- doors and beds

/// The sun door between the last lamp and the way in. It stays open once the bucket has been seen.
const WAY_OUT: (i32, i32) = (16, 15);

pub(super) static SUN_DOOR: maps::Thing = maps::Thing {
    solid: false,
    draw: evernoon_art::sun_door,
    act: |g, spot| {
        g.say(if g.sun_door_open(spot) && !g.sun_up() {
            "A stone door with a sun on it. It has slid back into the wall, and stuck there. Nobody seems to mind."
        } else if g.sun_up() {
            "A stone door with a sun on it, slid back into the wall. Daylight comes down a long thin slit and rests on the sill."
        } else {
            "A stone door with a sun on it, shut tight. Over it there's a long thin slit, right up to the sky. There's nothing in it but stars.\n\
            It'll open by day. There are three beds down here, and lying down in one is quicker than waiting."
        })
    },
};
pub(super) static MOON_DOOR: maps::Thing = maps::Thing {
    solid: false,
    draw: evernoon_art::moon_door,
    act: |g, _| {
        g.say(if g.sun_up() {
            "A stone door with a moon on it, shut tight. The stone is warm. It isn't going anywhere while the sun is on it.\n\
            It'll open after dark. There are three beds down here, and lying down in one is quicker than waiting."
        } else {
            "A stone door with a moon on it. It has cooled down, and slid back into the wall with a sort of sigh."
        })
    },
};
static PLAIN_DOOR: maps::Thing = maps::Thing { solid: false, draw: |_, _, _, _| {}, act: |_, _| {} };
static BED: maps::Thing = maps::Thing {
    solid: true,
    draw: evernoon_art::stone_bed,
    act: |g, _| {
        g.offer_a_rest(
            "A stone bed, with new blankets. Somebody has cut words into the end of it: THIS IS A BED. PLEASE TRY IT. The letters are very worn, as if a great \
            many people had stood here and read them.",
        )
    },
};
static PILLAR: maps::Thing = maps::Thing {
    solid: true,
    draw: evernoon_art::pillar,
    act: |g, _| {
        g.say("A pillar, with a bracket for a lamp on every side of it. There are forty in this room alone. All of them are empty.")
    },
};

impl Game {
    fn door_shut(&self, x: i32, y: i32) -> bool {
        let wrong = |door| lies_here(self, x, y, door);
        self.map == EVERNOON && (self.sun_up() && wrong(&MOON_DOOR) || !self.sun_door_open((x, y)) && wrong(&SUN_DOOR))
    }

    pub(super) fn sun_door_open(&self, spot: (i32, i32)) -> bool {
        self.sun_up() || self.flags[CISTERN] && spot == WAY_OUT
    }

    /// When the sun comes or goes, half of the doors move, and everybody hears them.
    fn mind_the_doors(&mut self) {
        if self.map != EVERNOON {
            return;
        }
        let up = self.sun_up();
        if self.desert.doors.replace(up).is_some_and(|before| before != up) {
            self.synth.sfx(Sfx::Roll);
            self.toast = (150, if up { "The sun doors open." } else { "The moon doors open." }.into());
        }
    }
}

// ---------------------------------------------------------------- what the walls say

static FIRST_PICTURE: maps::Thing = maps::Thing {
    solid: true,
    draw: |g, c, _, t| evernoon_art::picture(g, c, 0, t),
    act: |g, _| {
        g.say(
            "A picture, laid in small stones. A city, with a lamp on every roof, and lamps on all the lamps. The people are dancing. Over them there are forty suns, \
            all with the same face.\n\
            Underneath: EVERNOON. IT IS ALWAYS NOON HERE.",
        )
    },
};
static SECOND_PICTURE: maps::Thing = maps::Thing {
    solid: true,
    draw: |g, c, _, t| evernoon_art::picture(g, c, 1, t),
    act: |g, _| {
        g.say(
            "The same city, and the same people. They've stopped dancing. Somebody has picked out a ring of red stones round every eye. One of them has a \
            bucket on his head, and the others look as if they'd like a turn.\n\
            Underneath: IT IS STILL NOON HERE.",
        )
    },
};
static THIRD_PICTURE: maps::Thing = maps::Thing {
    solid: true,
    draw: |g, c, _, t| evernoon_art::picture(g, c, 2, t),
    act: |g, _| {
        g.say(
            "The last picture. Everybody is walking away over the hills, with a pillow under one arm. In front of them somebody is painting the sky in, from the \
            top, very black, with a small brush. The rest of them are clapping. Two have lain down already.\n\
            Behind them there's one lamp left, on a step. Underneath: FOR WHOEVER COMES BACK LATE.",
        )
    },
};
static LATE_LAMP: maps::Thing = maps::Thing {
    solid: true,
    draw: evernoon_art::late_lamp,
    act: |g, _| {
        g.say(if g.flags[WELL_LIT] {
            "The late lamp, on its step. A lot of flames have been lit from it by now. It doesn't seem to have noticed."
        } else {
            "One small lamp, on a step, burning quite steadily. There isn't a speck of dust on it. You look for whoever fills it, and there's nobody. You find yourself \
            walking on tiptoe."
        })
    },
};

// ---------------------------------------------------------------- the bottom of the well

static BUCKET: maps::Thing =
    maps::Thing { solid: true, draw: evernoon_art::bucket, act: |g, _| g.look_at_the_bucket() };

impl Game {
    fn look_at_the_bucket(&mut self) {
        if !self.flags[LULLABY] {
            return self.say(
                "Behind the lamp the floor stops, and there's dark water, going by without a sound. Something is hanging over it. The two people in grey have moved their chairs, \
                so that you can't quite see what.",
            );
        }
        if self.flags[CISTERN] {
            return self.say("Nooning's bucket, on the end of Nooning's rope, a long way over a very great deal of water. It's gently turning round.");
        }
        self.flags[CISTERN] = true;
        self.synth.sfx(Sfx::Chime);
        self.say(
            "A bucket hangs out of a round hole in the roof. There's a broken tile beside the hole. On the bucket it says: NOONING. NOT TO THE END, PLEASE.\n\
            It doesn't reach the water by the height of a house. And under it the water goes by, and by, and by. There's no other side to it. You hold up your lantern, and \
            the light just goes on out over it, until it's tired.\n\
            So this is where the river went.",
        );
        self.say(
            "Ida Welling ought to be told that. She's in the Well House, in Nooning.\n\
            In the wall behind you something heavy slides, and stops. It's a door, with nothing on it at all. Further off, something else slides, and sticks. The way \
            out is straight ahead, at any hour.",
        );
        let (map, x, y, dir) = (self.map, self.x, self.y, self.dir);
        self.events.push_back(Event::Go(map, x, y, dir));
    }
}
