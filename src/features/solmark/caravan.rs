//! Tarry's Caravan, which is somewhere else every day.
//!
//! It has four stops, one on each of the big maps of the desert, and it goes round them in the same order for ever: one stop
//! on with every morning. So where it is follows from the number of mornings alone, and anybody can work out where it will
//! be. A timetable at every stop, and one in Nooning, says where it is today and tomorrow.
//!
//! Where it can be seen is in the flags `CAMPS`, of which exactly one is up. `hours.rs` settles them, and only ever when
//! nobody is looking. A camp is wagons, a fire and people on open ground beside the road, never across it, so it shuts nobody
//! in when it comes and strands nobody when it goes: tests/desert.rs walks every map with the camp there and without.
use super::{desert_art, desert_people::*, hours::in_the_desert};
use crate::data::look;
use crate::features::Feature;
use crate::flags::desert::*;
use crate::game::{Event, Game};
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;

/// Sets up a camp: which stop it is, on which map, the tile of its first wagon, and what is behind the wagons when they aren't
/// there. It is eleven tiles wide and five deep. Nobody can stand right behind a wagon, where they couldn't be seen.
macro_rules! camp {
    ($stop:literal, $map:expr, $x:literal, $y:literal, $behind:literal) => {{
        const HERE: When = When::after(&[CAMPS + $stop]);
        const WITH_MABEL: When = When::after(&[CAMPS + $stop]).until(&[ASKED]);
        [
            Patch::Add($map, &[($x, $y), ($x + 4, $y), ($x + 8, $y)], '[', '.', If(HERE, '.', &Thing(&WAGON))),
            Patch::Add(
                $map,
                &[($x + 1, $y), ($x + 2, $y), ($x + 5, $y), ($x + 6, $y), ($x + 9, $y), ($x + 10, $y)],
                '/',
                '.',
                If(HERE, '.', &Thing(&WAGON_SIDE)),
            ),
            Patch::Add(
                $map,
                &[
                    ($x, $y - 1),
                    ($x + 1, $y - 1),
                    ($x + 2, $y - 1),
                    ($x + 4, $y - 1),
                    ($x + 5, $y - 1),
                    ($x + 6, $y - 1),
                    ($x + 8, $y - 1),
                    ($x + 9, $y - 1),
                    ($x + 10, $y - 1),
                ],
                '(',
                $behind,
                If(HERE, $behind, &Thing(&WAGON_SIDE)),
            ),
            Patch::Add($map, &[($x + 1, $y + 2)], '{', '.', If(WITH_MABEL, '.', &Actor(MABEL, DOWN, |g, _| g.meet_mabel()))),
            Patch::Add($map, &[($x + 4, $y + 3)], '!', '.', If(HERE, '.', &Thing(&CAMPFIRE))),
            Patch::Add($map, &[($x + 5, $y + 2)], '}', '.', If(HERE, '.', &Actor(CAMEL_MINDER_LOOK, DOWN, |g, _| g.meet_the_minder()))),
            Patch::Add($map, &[($x + 8, $y + 2)], '$', '.', If(HERE, '.', &Shop(look::MINER))),
            Patch::Add($map, &[($x + 10, $y + 3)], '?', '.', If(HERE, '.', &Thing(&TIMETABLE))),
        ]
    }};
}

const CAMP_SITES: [[Patch; 8]; 4] = [
    camp!(0, SANDS, 24, 40, '.'),
    camp!(1, RIVERBED, 3, 39, '.'),
    camp!(2, NOONING, 11, 37, '.'),
    camp!(3, REDSTAIRS, 24, 37, '#'),
];

/// The same, one after another.
const ALL_SITES: [Patch; 32] = {
    let mut all = [CAMP_SITES[0][0]; 32];
    let mut i = 0;
    while i < all.len() {
        all[i] = CAMP_SITES[i / 8][i % 8];
        i += 1;
    }
    all
};

pub static FEATURE: Feature = Feature { patches: &ALL_SITES, ..Feature::PLAIN };

/// The stops in order, as people say them.
const STOPS: [&str; 4] = [
    "the Long Sands, by the road",
    "the Dry Reach, by the river",
    "Nooning, by the south gate",
    "the Red Stairs, at the bottom",
];

/// Which stop it's at after this many mornings.
pub(super) fn stop_on(mornings: i32) -> usize {
    mornings.rem_euclid(STOPS.len() as i32) as usize
}

/// Where the caravan is now, as far as anybody here can see.
fn stop_now(g: &Game) -> usize {
    (0..STOPS.len())
        .find(|stop| g.flags[CAMPS + stop])
        .unwrap_or_else(|| stop_on(g.desert.hours.mornings()))
}

/// Where to look for it, for whoever wants to know.
pub(crate) fn caravan_today(g: &Game) -> &'static str {
    STOPS[stop_now(g)]
}

static WAGON: maps::Thing = maps::Thing { solid: true, draw: desert_art::wagon, act: |g, _| g.look_at_the_wagon() };
static WAGON_SIDE: maps::Thing = maps::Thing { solid: true, draw: |_, _, _, _| {}, act: |g, _| g.look_at_the_wagon() };
static CAMPFIRE: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::campfire,
    act: |g, _| {
        g.offer_a_rest("The caravan's fire, with a kettle on it. There's always room for one more, and there's always somebody in the way of it.")
    },
};
pub(super) static TIMETABLE: maps::Thing =
    maps::Thing { solid: true, draw: desert_art::timetable, act: |g, _| g.read_the_timetable() };

impl Game {
    fn look_at_the_wagon(&mut self) {
        self.say("A wagon, painted blue, with a brass number on it and not a speck of sand anywhere. On the side it says: TARRY'S. ALWAYS ON TIME.");
    }

    fn read_the_timetable(&mut self) {
        let now = stop_now(self);
        let stop = |on: usize| STOPS[(now + on) % STOPS.len()];
        self.say(&format!(
            "TARRY'S CARAVAN: TIMETABLE\n\
            Today: {}.\n\
            Tomorrow: {}.\n\
            After that: {}. Then {}. Then round again.\n\
            We leave with the first light of every morning.",
            stop(0),
            stop(1),
            stop(2),
            stop(3),
        ));
    }

    /// Looks after the camels, and knows why the caravan is still here, or isn't.
    fn meet_the_minder(&mut self) {
        if in_the_desert(self.map) && self.hours_overdue() && self.sun_up() {
            return self.say(
                "Morning! We're all packed. We go the moment that you've turned your back. It's bad luck to be waved off, so we never set out while anybody \
                is watching. It makes us look late. We're not. We're waiting.",
            );
        }
        self.say(self.latest(CAMEL_MINDER));
        self.say(&format!("We're here until morning. Then it's {}.", STOPS[(stop_now(self) + 1) % STOPS.len()]));
    }

    /// Mabel Tarry with her caravan, before she has been asked to supper.
    fn meet_mabel(&mut self) {
        self.say(self.latest(MABEL_ON_THE_ROAD));
        if !self.flags[INVITED] {
            return;
        }
        self.flags[ASKED] = true;
        self.events.push_back(Event::Do(Game::autosave));
        self.say(
            "She hands the whistle to a tall girl on a camel, and it takes her two goes to let go of it. Then she's off across the sand, looking at her \
            watch.",
        );
        // She is gone when the light comes back.
        let (map, x, y, dir) = (self.map, self.x, self.y, self.dir);
        self.events.push_back(Event::Go(map, x, y, dir));
    }
}
