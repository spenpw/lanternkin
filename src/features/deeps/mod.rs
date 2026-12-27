//! Under the Long Sound. An old diver there has a bell with a hole in it, and a copper kettle would mend that. From then
//! on, dark water leads down to the Lamp Road, whose drowned lamps want lighting again. When all five burn, the Race
//! runs calm, and the way on over the water is open.
//!
//! Air lasts for `BREATH` steps. Springs of bubbles fill the bell again, and a test makes sure that one is always near
//! enough. Without any left, the diver hauls the player up, and nothing is lost.
mod art;

use super::Feature;
use crate::data::{look, Keeper, Look, Prize, BRIGHT};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::Thing::Find;
use crate::flags::{deeps::*, nooks::deeps as nooks};
use crate::game::{Event, Game, Go};
use crate::story::Duel;
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[ROAD_MAP, HALL_MAP],
    duels: &[Duel { late: true, ..Duel::new(NETTIE, GILL_NETTIE, (55, 92)) }],
    enter: |g, _| {
        let under = under(g.map);
        if under && !g.deeps.under {
            g.deeps.air = BREATH;
        }
        g.deeps.under = under;
    },
    step: Game::breathe,
    poke: Game::at_the_dark_water,
    beckons: |g, x, y| g.bell_can_be_mended(x, y),
    floor: art::floor,
    paint: art::water,
    light: art::lamps,
    signs: art::air,
    ..Feature::PLAIN
};

/// How many steps a bell full of air lasts.
const BREATH: i32 = 50;
const N_LAMPS: usize = 5;

/// How the player is doing for air. Never saved: whoever loads down here starts with a full bell.
#[derive(Default)]
pub(crate) struct Deeps {
    air: i32,
    under: bool,
}

/// Whether this place is at the bottom of the sea.
pub fn under(map: usize) -> bool {
    matches!(map, LAMPROAD | SUNKEN)
}

const GILL_NETTIE: Keeper = Keeper {
    name: "Gill Nettie",
    look: NETTIE_LOOK,
    intro: "Mind my hose! Quart Marrable had these lamps put out so that no boat would find the harbour without asking the price. \
            You want them lit? Then you'll have to go through me.",
    beaten: "Glub. That's a professional opinion.",
    after: "Go on, light your lamp. I'm paid by the hour, and nobody down here has a clock.",
    pay: 760,
    skill: 66,
    team: &[(UMBRELLOW, 24), (IRONCLAM, 24), (INKUBUS, 24), (WRECKTOPUS, 25)],
    beacon: None,
};
const NETTIE_LOOK: Look = look::wear(look::HOOD, [0xb07a3a, 0x3a5a6a, 0xe0b090, 0x2a3444]);
const UMBRELLOW: u16 = 190;
const IRONCLAM: u16 = 239;
const WRECKTOPUS: u16 = 265;
const INKUBUS: u16 = 195;

const ROAD_MAP: Map = Map {
    name: "The Lamp Road",
    biome: Biome::Deep,
    tune: Tune::Grotto,
    roof: 0,
    lit_by: CALM,
    dark: false,
    wild: &[(258, 14), (260, 14), (262, 10), (263, 8), (264, 6)],
    lvls: (20, 24),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%o%%%%%%%%",
        "%%%%%%%ooaoo%%%%%%%%%%%%%%%%%%%%%oooo2o\"\"\"%%%%",
        "%%%%%oooooo\"\"\"%%%%%%%%%%%%%%%%%%oooooo\"\"\"\"\"%%%",
        "%%%%oooooo\"\"\"\"\"%%%%%%%%%%%%%%%%oooooooo\"\"\"oo%%",
        "%%%%ooooooo\"\"\"ooo%%%%%%\"%%%%%%%ooooooooooooo%%",
        "%%%ooAooooooooooooooo\"\"\"\"\"\"\"%%%ooooo::oooooo%%",
        "%%%%::::::::oooooovoooo\"\"\"ooooooo:::o:oovoo%%%",
        "%%%%oooooooo:::oooooooWooooooo:::oooo:oooo%%%%",
        "%%%%%ooooooooo%::::::oooooB:::ooo%%%%o:o%%%%%%",
        "%%%%%%%ooooo%%%oooooo:::::oooooo%%%%%o:o%%%%%%",
        "%%%%%%%oooo%%%%%oooooooooooooooo%%%%%o:o%%%%%%",
        "%%%%%ooooo%%%%%%oooooooooooooooooo%%oo:oo%3%%%",
        "%%%o\"\"\"\"\"ooo%%ooooo\"\"\"\"\"\"\"ooooovoooooo:oooo%%%",
        "%%%\"\"\"\"\"\"\"ooooooooo\"\"\"\"\"\"\"oo%%oooooooo:::::o%%",
        "%%oo\"\"\"\"\"oovoooooo%%%%ooo%%%%%%%ooooCooooooo%%",
        "%%oooooooooooooo%%%%%%ooo%%%%%%%o\"\"\"\"\"ooooooo%",
        "%%oooooooooooo%%%%%%ooooooo%%%%%%\"\"\"\"\"\"ooooo%%",
        "%%%oooo1oooo%%%%%%%ooooooooo%%oo\"\"\"\"\"\"\"ooooo%%",
        "%%%ooooooooo%%%%%%ooovoooooooo%%%%\"\"\"\"ooooo%%%",
        "%%%%%ooooo%%%%%%%%%ooooooobo%%%%%%%%ooooo%%%%%",
        "%%%%%%%%%%%%%%%%%%%%ooooooo%%%%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'o', Warp(SOUND, 'U', DOWN)),
        ('2', 'o', Warp(SOUND, 'O', DOWN)),
        ('3', 'V', Warp(SUNKEN, '1', UP)),
        ('v', 'o', Thing(&SPRING)),
        ('A', 'o', Thing(&LAMP)),
        ('B', 'o', Thing(&LAMP)),
        ('C', 'o', Thing(&LAMP)),
        (
            'W',
            'o',
            Sign("THE LAMP ROAD\nLanternquay, two miles.\nBoats overhead are asked to follow the lights underfoot."),
        ),
        ('a', 'o', Nook(nooks::KELP, Find(&[Prize::Item(BRIGHT, 2)]))),
        ('b', 'o', Nook(nooks::COVE, Find(&[Prize::Charm(10)]))),
    ],
};

const HALL_MAP: Map = Map {
    name: "The Lampwrights' Hall",
    biome: Biome::Deep,
    tune: Tune::Grotto,
    roof: 0,
    lit_by: CALM,
    dark: false,
    wild: &[(258, 10), (260, 10), (263, 10), (264, 8), (265, 4)],
    lvls: (22, 25),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%qqqqqqqq%%%%%%%%%%",
        "%%%%%%%%%qqq%qq%qqq%%%%%%%%%",
        "%%%%%%%%%qqqqEqqqqq%%%%%%%%%",
        "%%%%%%%%%qqqqqqqqqq%%%%%%%%%",
        "%%%%%%%%%%%%%qN%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%q%%%%%%%%%%%%%%",
        "%%qqqqq%%qqqqqqqqqq%%ooooo%%",
        "%qqqDqqqqqq%qqqq%qqqqo\"\"\"oo%",
        "%qqqqqqqqqqqqvqqqqqqoo\"\"\"oo%",
        "%%qcqqq%%qq%qqqq%qq%%oo\"odo%",
        "%%%%%%%%%qqqqqqqqqq%%%%ooo%%",
        "%%%%%%%%%%%qqqqqq%%%%%%%%%%%",
        "%%%%%%%%%%%%%qq%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%qqq%%%%%%%%%%%%",
        "%%%%%%%%%%%oooooo%%%%%%%%%%%",
        "%%%%%%%%%%%oouooo%%%%%%%%%%%",
        "%%%%%%%%%%%%%1%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'o', Warp(LAMPROAD, '3', DOWN)),
        ('v', 'q', Thing(&SPRING)),
        ('D', 'q', Thing(&LAMP)),
        ('E', 'q', Thing(&LAMP)),
        ('N', 'q', Keeper(NETTIE, LEFT)),
        ('c', 'q', Nook(nooks::BENCH, Find(&[Prize::Item(BRIGHT, 3)]))),
        ('d', 'o', Nook(nooks::STORE, Find(&[Prize::Charm(8)]))),
    ],
};

static SPRING: maps::Thing = maps::Thing { solid: false, draw: art::spring, act: |_, _| {} };
static LAMP: maps::Thing = maps::Thing { solid: true, draw: art::lamp, act: |g, (x, y)| g.light_lamp(x, y) };

/// On the sandbar in the Long Sound until somebody picks it up.
pub(super) static KETTLE_ASHORE: maps::Thing = maps::Thing {
    solid: true,
    draw: art::kettle,
    act: |g, _| {
        g.flags[KETTLE] = true;
        g.synth.sfx(Sfx::Clunk);
        g.say("A copper kettle, washed up on the sand. It has seen some weather, but there isn't a hole in it. You take it along.");
    },
};

/// Which lamp stands here, from its letter on the map.
fn lamp_at(map: usize, x: i32, y: i32) -> Option<usize> {
    let letter = MAPS[map].raw(x, y);
    (under(map) && ('A'..='E').contains(&letter)).then(|| letter as usize - 'A' as usize)
}

impl Game {
    fn bell_can_be_mended(&self, x: i32, y: i32) -> bool {
        self.map == SOUND && self.this_map().raw(x, y) == 'D' && self.flags[KETTLE] && !self.flags[DIVE]
    }

    /// The diver with a kettle to mend the bell, and the dark water for whoever has no bell.
    fn at_the_dark_water(&mut self, x: i32, y: i32) -> bool {
        if self.bell_can_be_mended(x, y) {
            self.say(
                "Is that a kettle? That's good copper, that is! Hold still. Tap, tap, tap... There. Not a drop gets in.\n\
                Here's the bell. Put it over your head, swim onto a dark patch, and down you go. Kin don't mind. They hold \
                their breath for longer than we'd credit.\n\
                Watch your air! Springs down there will fill the bell again. And if you run out, I'll have you up on the rope \
                before you can say glub.",
            );
            self.events.push_back(Event::Do(|g| {
                g.flags[DIVE] = true;
                g.synth.sfx(Sfx::Level);
                g.say("You can dive now! Swim onto dark water to go down.");
            }));
            return true;
        }
        let dark = self.map == SOUND && matches!(self.this_map().raw(x, y), 'O' | 'U') && !self.flags[DIVE];
        if dark {
            self.say("The water is dark here. It goes down, and then it goes down some more. Something glimmers at the bottom.");
        }
        dark
    }

    fn breathe(&mut self) -> bool {
        if !under(self.map) {
            return false;
        }
        if self.this_map().raw(self.x, self.y) == 'v' {
            if self.deeps.air < BREATH - 4 {
                self.synth.sfx(Sfx::Puff);
            }
            self.deeps.air = BREATH;
            return false;
        }
        self.deeps.air -= 1;
        if self.deeps.air > 0 {
            return false;
        }
        self.synth.sfx(Sfx::Splash);
        self.say("The bell is out of air! Three tugs on the rope, and up you go...");
        self.events.push_back(Event::Do(|g| {
            let (x, y) = MAPS[SOUND].find('D').expect("the diver never leaves");
            g.fade_to(Go::Warp(SOUND, x, y + 1, UP));
        }));
        true
    }

    fn light_lamp(&mut self, x: i32, y: i32) {
        let Some(lamp) = lamp_at(self.map, x, y) else { return };
        if self.flags[LAMP_LIT + lamp] {
            return self.say("It burns as if it had never been out.");
        }
        self.flags[LAMP_LIT + lamp] = true;
        self.synth.sfx(Sfx::Beacon);
        let left = (0..N_LAMPS).filter(|lamp| !self.flags[LAMP_LIT + lamp]).count();
        match left {
            0 => {
                self.flags[CALM] = true;
                self.say(
                    "You hold your lantern to the glass, and the last lamp of the road takes the light.\n\
                    All along the bottom of the sea they answer one another. Far above, the roar of the Race drops to a \
                    murmur, and then to nothing at all.",
                );
            }
            1 => self.say("You hold your lantern to the glass, and the light goes across. One more lamp to find."),
            _ => self
                .say(&format!("You hold your lantern to the glass, and the light goes across. {left} more to find.")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Mode, Pad};
    use crate::kin::Kin;
    use std::collections::{HashMap, VecDeque};

    fn down(map: usize, x: i32, y: i32) -> Game {
        let mut g = Game::new(3, None);
        g.party = vec![Kin::new(11, 30)];
        (g.map, g.x, g.y, g.from, g.tail, g.drawing) = (map, x, y, (x, y), (x, y, 0), false);
        g.mode = Mode::World;
        g.grace = 9999;
        g.deeps = Deeps { air: BREATH, under: true };
        g
    }

    /// From every breath of air there is another, and from every tile that can be walked on.
    #[test]
    fn air_is_never_far() {
        for map in [LAMPROAD, SUNKEN] {
            let g = down(map, 0, 0);
            let m = &MAPS[map];
            let mut far: HashMap<(i32, i32), i32> = HashMap::new();
            let mut queue = VecDeque::new();
            for y in 0..m.h() {
                for x in 0..m.w() {
                    if matches!(m.raw(x, y), 'v' | '1' | '2') {
                        far.insert((x, y), 0);
                        queue.push_back((x, y));
                    }
                }
            }
            while let Some(at) = queue.pop_front() {
                for d in 0..4 {
                    let on = (at.0 + delta(d).0, at.1 + delta(d).1);
                    if !g.blocked(map, on.0, on.1) && !far.contains_key(&on) {
                        far.insert(on, far[&at] + 1);
                        queue.push_back(on);
                    }
                }
            }
            assert!(far.len() > 100 && far.values().all(|steps| *steps * 2 < BREATH), "{}", m.name);
            for mark in "ABCDEabcd".chars().filter_map(|mark| m.find(mark)) {
                assert!((0..4).any(|d| far.contains_key(&(mark.0 + delta(d).0, mark.1 + delta(d).1))), "{mark:?}");
            }
        }
    }

    #[test]
    fn out_of_air_means_up_the_rope() {
        let (x, y) = MAPS[LAMPROAD].find('1').unwrap();
        let mut g = down(LAMPROAD, x, y + 1);
        g.deeps.air = 2;
        for t in 0..900 {
            let push = if t % 60 < 30 { Pad::LEFT } else { Pad::RIGHT };
            g.tick(if g.map == SOUND || g.dialog.is_some() {
                if t % 8 == 0 {
                    Pad::A
                } else {
                    0
                }
            } else {
                push
            });
        }
        assert_eq!(g.map, SOUND);
        assert!(!g.blocked(SOUND, g.x, g.y) && g.party[0].alive());
    }

    #[test]
    fn five_lamps_calm_the_race() {
        let mut g = down(LAMPROAD, 0, 0);
        let race = (53, 12);
        assert!(g.stream(SOUND, race.0, race.1).is_some());
        for (map, marks) in [(LAMPROAD, "ABC"), (SUNKEN, "DE")] {
            for mark in marks.chars() {
                assert!(!g.flags[CALM]);
                g.map = map;
                let (x, y) = MAPS[map].find(mark).unwrap();
                g.light_lamp(x, y);
            }
        }
        assert!(g.flags[CALM] && g.stream(SOUND, race.0, race.1).is_none());
        assert!(g.stream(SOUND, 20, 3).is_some(), "the other streams run on");
    }

    #[test]
    fn a_kettle_mends_the_bell() {
        let (x, y) = MAPS[SOUND].find('D').unwrap();
        let mut g = down(SOUND, x, y + 1);
        assert!(!g.at_the_dark_water(x, y));
        g.flags[KETTLE] = true;
        assert!(g.at_the_dark_water(x, y));
        (0..900).for_each(|t| g.tick(if t % 8 == 0 { Pad::A } else { 0 }));
        assert!(g.flags[DIVE] && !g.bell_can_be_mended(x, y));
    }

    /// Down through the dark patch and up again, on foot and by swimming alone.
    #[test]
    fn dark_water_leads_down_and_the_rope_leads_up() {
        for (patch, rope) in [('O', '2'), ('U', '1')] {
            let (x, y) = MAPS[SOUND].find(patch).unwrap();
            let mut g = down(SOUND, x, y + 1);
            g.deeps = Deeps::default();
            g.flags[F_BEACON + 2] = true;
            g.flags[DIVE] = true;
            assert!(g.afloat());
            (0..40).for_each(|_| g.tick(Pad::UP));
            (0..120).for_each(|_| g.tick(0));
            let below = MAPS[LAMPROAD].find(rope).unwrap();
            assert_eq!((g.map, g.x, g.y), (LAMPROAD, below.0, below.1 + 1));
            assert_eq!(g.deeps.air, BREATH);
            (0..40).for_each(|_| g.tick(Pad::UP));
            (0..120).for_each(|_| g.tick(0));
            assert_eq!((g.map, g.x, g.y), (SOUND, x, y + 1));
        }
    }
}
