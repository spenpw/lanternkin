//! Hot days and cold nights in the great desert, and what they change.
//!
//! - The Griddle (`GRIDDLE`) is black stone that bakes all day. It can only be crossed once the sun is off it.
//! - Frosty steps (`FROST`) freeze as soon as the sun is gone, and can only be climbed by day.
//! - Some people are only about by day, and others only after dark (`BY_DAY`, `BY_DARK`).
//! - Some flowers only open after dark (`NIGHT_BUD`), and other kin come out of the scrub: see `features/evening`.
//!
//! None of it can shut anybody in:
//! - Whoever stands on hot stone or on ice may always walk on, whichever way they like. Only stepping onto it can be refused.
//! - Wherever such a crossing leads there is an awning (`AWNING`), where anybody can rest until the other half of the day.
//!   tests/desert.rs walks all of it, by day and by night.
//! - Nothing that the story needs lies behind one.
//!
//! People, and the caravan (`caravan.rs`), never come or go in full view. Who is where is kept in flags, and those are
//! only brought up to date on coming to another map, after a rest, or while whoever would come or go is well out of sight.
use super::{caravan, desert_art};
use crate::engine::audio::Sfx;
use crate::features::evening::Part;
use crate::features::Feature;
use crate::flags::{desert::*, nooks::desert as nooks};
use crate::game::{Event, Game};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    save: |g| {
        let hours = &g.desert.hours;
        match (hours.mornings, hours.settled) {
            (0, None) => String::new(),
            (mornings, settled) => format!("desert {mornings} {}\n", settled.map_or(-1, |map| map as i32)),
        }
    },
    load: |g, key, numbers| {
        if let ("desert", [mornings, settled]) = (key, numbers) {
            g.desert.hours.mornings = (*mornings).max(0);
            g.desert.hours.settled = usize::try_from(*settled).ok();
        }
    },
    forget: |g| g.desert = Default::default(),
    arrive: |g| {
        g.count_mornings();
        if in_solmark(g.map) && g.desert.hours.settled != Some(g.map) {
            g.settle_hours();
        }
    },
    tick: Game::count_mornings,
    time: |g, _| g.settle_out_of_sight(),
    blocks: |g, x, y| g.too_hot(x, y) || g.too_icy(x, y),
    bump: |g, x, y| g.too_hot(x, y) || g.too_icy(x, y),
    ..Feature::PLAIN
};

#[derive(Default)]
pub struct Hours {
    /// How many mornings have come, walked to or slept to.
    mornings: i32,
    /// The map that the flags were last settled for.
    settled: Option<usize>,
    /// How much of the day had gone when somebody last looked. Not saved.
    sun: Option<f32>,
}

impl Hours {
    pub(super) fn mornings(&self) -> i32 {
        self.mornings
    }
}

/// Who is about while the sun is on the sand, and who once it isn't.
pub(super) const BY_DAY: When = When::before(&[BY_NIGHT]);
pub(super) const BY_DARK: When = When::after(&[BY_NIGHT]);

/// Further than this, across and down, nobody sees somebody come or go, even at the edge of a map.
const SIGHT: (i32, i32) = (21, 18);

impl Game {
    /// Whether the sun is on the sand.
    pub(super) fn sun_up(&self) -> bool {
        self.part_of_day() == Part::Day
    }

    /// Only over here, so that nothing at home is any different.
    fn count_mornings(&mut self) {
        if !in_solmark(self.map) {
            return;
        }
        let sun = self.sun();
        if self.desert.hours.sun.replace(sun).is_some_and(|last| sun < last) {
            self.desert.hours.mornings += 1;
        }
    }

    /// The flags as they ought to be by now.
    fn hours_due(&self) -> [(usize, bool); 5] {
        let stop = caravan::stop_on(self.desert.hours.mornings);
        std::array::from_fn(|i| match i {
            4 => (BY_NIGHT, !self.sun_up()),
            camp => (CAMPS + camp, camp == stop),
        })
    }

    pub(super) fn settle_hours(&mut self) {
        let before = self.flags;
        for (flag, up) in self.hours_due() {
            self.flags[flag] = up;
        }
        self.desert.hours.settled = Some(self.map);
        // Nobody sits down on top of the player.
        if self.here(self.map, self.x, self.y).is_some_and(|ent| self.present(ent)) {
            self.flags = before;
        }
    }

    /// Whether what is on the map isn't what the hour says any more, because the player has been here to see it.
    pub(super) fn hours_overdue(&self) -> bool {
        self.hours_due().iter().any(|(flag, up)| self.flags[*flag] != *up)
    }

    fn settle_out_of_sight(&mut self) {
        if in_the_desert(self.map) && self.hours_overdue() && !self.would_be_seen() {
            self.settle_hours();
        }
    }

    /// Whether somebody near enough to be seen would come or go.
    fn would_be_seen(&self) -> bool {
        let mut after = self.flags;
        for (flag, up) in self.hours_due() {
            after[flag] = up;
        }
        let changes = |x: i32, y: i32| match self.this_map().ent(x, y) {
            Some(If(when, ..)) => when.holds(&self.flags) != when.holds(&after),
            _ => false,
        };
        (-SIGHT.1..=SIGHT.1).any(|dy| (-SIGHT.0..=SIGHT.0).any(|dx| changes(self.x + dx, self.y + dy)))
    }
}

/// The four big maps of the great desert.
pub(super) fn in_the_desert(map: usize) -> bool {
    [SANDS, RIVERBED, NOONING, REDSTAIRS].contains(&map)
}

/// Whether this very thing lies or stands here.
pub(super) fn lies_here(g: &Game, x: i32, y: i32, thing: &'static maps::Thing) -> bool {
    matches!(g.this_map().ent(x, y), Some(Thing(here)) if std::ptr::eq(*here, thing))
}

// ---------------------------------------------------------------- hot stone, and ice

pub(super) static GRIDDLE: maps::Thing = maps::Thing {
    solid: false,
    draw: desert_art::griddle,
    act: |g, _| {
        g.say(if g.sun_up() {
            "The Griddle: black stone, as flat as a pan and as hot as one. You can feel it through your shoes from here. Somebody has dropped an egg \
            on it, and somebody else has eaten it, with toast.\n\
            It'll be cool enough to walk on once the sun is off it."
        } else {
            "The Griddle. It's only pleasantly warm now, like a doorstep where a cat has been. You can walk right over it, until the sun comes back."
        })
    },
};

pub(super) static FROST: maps::Thing = maps::Thing {
    solid: false,
    draw: desert_art::frost,
    act: |g, _| {
        g.say(if g.sun_up() {
            "Steps, cut into the rock, and a little damp. They dry off by noon. After dark it all freezes."
        } else {
            "Steps, cut into the rock, with ice on every one of them. You put one foot on the lowest, and it comes straight back to you.\n\
            They'll have thawed by the time the sun is up."
        })
    },
};

impl Game {
    fn too_hot(&self, x: i32, y: i32) -> bool {
        self.sun_up() && lies_here(self, x, y, &GRIDDLE) && !lies_here(self, self.x, self.y, &GRIDDLE)
    }

    fn too_icy(&self, x: i32, y: i32) -> bool {
        !self.sun_up() && lies_here(self, x, y, &FROST) && !lies_here(self, self.x, self.y, &FROST)
    }
}

// ---------------------------------------------------------------- a rest

/// A mat in the shade. Everybody looks after them, and nobody owns one.
pub(super) static AWNING: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::awning,
    act: |g, _| {
        g.offer_a_rest("An awning, with a mat, a blanket, and a jug of water. Whoever was here last has left it tidy.");
    },
};

impl Game {
    /// Says what there is to lie down on, and asks. Nobody is sent to sleep without having said yes.
    pub(super) fn offer_a_rest(&mut self, words: &str) {
        self.say(words);
        self.events.push_back(Event::Offer(
            if self.sun_up() {
                "Rest here until nightfall?"
            } else {
                "Rest here until the morning?"
            }
            .into(),
            vec![Event::Do(rest)],
        ));
    }
}

/// Half a day goes by in the dark of a fade, and whoever comes and goes by the hour does it then.
fn rest(g: &mut Game) {
    let slept = g.sun_up();
    g.skip_to(if slept { Part::Night } else { Part::Day });
    g.mend_all();
    g.synth.sfx(Sfx::Heal);
    g.desert.hours.settled = None;
    let (map, x, y, dir) = (g.map, g.x, g.y, g.dir);
    g.events.push_back(Event::Go(map, x, y, dir));
    g.say(if slept {
        "You lie down with your hat over your face. When you lift it, there are stars, and everybody has woken up a good deal better."
    } else {
        "You pull the blanket up, and your kin pull it back again. In the end it's morning, and everybody has slept."
    });
}

// ---------------------------------------------------------------- flowers that wait for the dark

pub(super) static NIGHT_BUD: maps::Thing =
    maps::Thing { solid: true, draw: desert_art::night_bud, act: |g, _| g.look_at_the_bud() };

/// The number of the bud on this map.
pub(super) fn bud_here(map: usize) -> Option<usize> {
    [
        (SANDS, nooks::SANDS_BUD),
        (RIVERBED, nooks::RIVERBED_BUD),
        (NOONING, nooks::NOONING_BUD),
        (REDSTAIRS, nooks::STAIRS_BUD),
    ]
    .iter()
    .find(|bud| bud.0 == map)
    .map(|bud| bud.1)
}

impl Game {
    fn look_at_the_bud(&mut self) {
        let Some(bud) = bud_here(self.map) else { return };
        if self.sun_up() {
            return self.say(
                "A fat green bud, shut tight, on a very short stalk. It's asleep. There's a label on a stick beside it: MOONCUP. OPENS AFTER DARK. PLEASE \
                DON'T KNOCK.",
            );
        }
        if self.cleared[bud] {
            return self
                .say("A mooncup, wide open. It has nothing left to give you, but it's glad that you came to look.");
        }
        self.cleared[bud] = true;
        self.say("The mooncup has opened. It's as big as a washing-up bowl, and it shines. Somebody has been keeping things in it.");
        self.events.extend(mooncup_holds(self.map));
    }
}

fn mooncup_holds(map: usize) -> [Event; 2] {
    use crate::data::{BALM, BRIGHT, DAYHEART, DEW, NIGHTHEART, RILLHEART};
    match map {
        SANDS => [Event::Give(BRIGHT, 6), Event::Give(DEW, 5)],
        RIVERBED => [Event::Give(RILLHEART, 1), Event::Give(BRIGHT, 4)],
        NOONING => [Event::Give(DAYHEART, 1), Event::Give(BALM, 4)],
        _ => [Event::Give(NIGHTHEART, 1), Event::Give(BRIGHT, 6)],
    }
}
