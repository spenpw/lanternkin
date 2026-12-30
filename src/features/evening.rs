//! Lamplighting hour: the day turns to dusk and night as the player walks. Lamps and windows light up, some kin only
//! come out in the dark, and anyone who can't wait may sit by a hearth until the light changes.
//!
//! The hour follows from the steps walked, so the save only keeps how far sitting by the fire has moved it on.
use super::Feature;
use crate::engine::gfx::*;
use crate::features::village::DAY;
use crate::game::{Event, Game};
use crate::kin::Kin;
use crate::world::houses;
use crate::world::maps::{
    Biome, Entity, ASH, CIDER, DOWNS, FELL, FERN, FIRSTSTAR, FLATS, FROSTLIGHT, MARSH, NOONING, REDSTAIRS, RIME,
    RIVERBED, SANDS, SHORE, WHISPER, WICK,
};
use crate::world::tiles::hash;

pub static FEATURE: Feature = Feature {
    save: |g| match g.evening.sat {
        0 => String::new(),
        sat => format!("evening {sat}\n"),
    },
    load: |g, key, numbers| {
        if let ("evening", [sat]) = (key, numbers) {
            g.evening.sat = sat.rem_euclid(DAY);
        }
    },
    forget: |g| g.evening = Evening::default(),
    arrive: Game::look_about,
    tick: |g| {
        g.watch_the_sky();
        g.find_lights();
    },
    wild: Game::night_kin,
    touch: |g, x, y| {
        let hearth = g.this_map().biome == Biome::Indoor && g.tile(g.map, x, y) == 'h';
        if hearth {
            g.sit_by_the_fire();
        }
        hearth
    },
    chat: |g, x, y| {
        if g.open_sky() && g.part_of_day() == Part::Night && hash(x, y).is_multiple_of(3) {
            g.say(GOSSIP[hash(y, x) as usize % GOSSIP.len()]);
        }
    },
    light: |g, c, _| {
        let Some(shade) = g.shade() else { return };
        c.tint(shade);
        g.draw_lights(c, darkness(shade));
    },
    ..Feature::PLAIN
};

/// Steps into the day at which dusk, night and dawn begin. Morning comes with the new market day.
const DUSK: i32 = 340;
const NIGHTFALL: i32 = 400;
const DAWN: i32 = 555;

/// The colour of the air at these steps into the day, and evenly between them.
const AIR: [(i32, Rgb); 8] = [
    (0, 0xffffff),
    (DUSK, 0xffffff),
    (DUSK + 25, 0xffc8a0),
    (DUSK + 45, 0xa88cc0),
    (NIGHTFALL, DARK),
    (DAWN, DARK),
    (DAWN + 25, 0xe0b0c0),
    (DAY, 0xffffff),
];
const DARK: Rgb = 0x5a64a0;
/// Where the beacon is out, nothing holds the night back.
const DARKER: Rgb = 0x343c74;
/// Has hardly any blue in it: the night has plenty.
const LAMPLIGHT: Rgb = 0xffa020;

/// How often somebody out of the dark comes instead, in per cent.
const SHARE: u32 = 45;

/// Who comes out at night, and where. None of them is about in the same place by day.
static NIGHT_KIN: &[(usize, &[u16])] = &[
    (FERN, &[72, 23]),        // Shadowlynx and Hushling
    (DOWNS, &[72, 197]),      // Shadowlynx and Beamling
    (SHORE, &[195, 190]),     // Inkubus and Umbrellow
    (MARSH, &[206, 232]),     // Moonmoth and Bellarose
    (WHISPER, &[206, 95]),    // Moonmoth and Fumelet
    (FELL, &[196, 243]),      // Wraithorn and Cometkin
    (RIME, &[236, 243]),      // Sleepwalkrus and Cometkin
    (CIDER, &[234, 233]),     // Foxgloam and Nocturnip
    (FLATS, &[229, 248]),     // Copperhood and Voidle
    (ASH, &[96, 84]),         // Smokestray and Duskdrake
    (SANDS, &[305, 313]),     // Fennecho and Carrionette
    (RIVERBED, &[316, 313]),  // Chinchilly and Carrionette
    (NOONING, &[305]),        // Fennecho
    (REDSTAIRS, &[306, 316]), // Gramofennec and Chinchilly
];

const GOSSIP: [&str; 4] = [
    "You're out late! Mind the long grass. Different kin come out once the sun is down.",
    "I only stay up to see the windows light. Then I'm off to bed.",
    "If you'd rather not walk in the dark, sit by a hearth for a while. Morning always turns up.",
    "Nights are darker where the beacon is out. You can hardly see your own feet.",
];

/// Whether this kin turns up on this map at night.
pub(crate) fn comes_out(map: usize, kind: usize) -> bool {
    NIGHT_KIN.iter().any(|(m, kinds)| *m == map && kinds.contains(&(kind as u16)))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Part {
    Day,
    Dusk,
    Night,
    Dawn,
}

#[derive(Default)]
pub struct Evening {
    /// Steps that went by beside a fire. They move the sun, but not the market.
    sat: i32,
    /// What the player last saw of the sky. Not saved.
    seen: Option<Part>,
    /// The day and the part of it when the player came to this map: who has set up here is settled then, so that
    /// nobody appears out of thin air beside them. Not saved.
    came: Option<(usize, i32, Part)>,
    /// The lights on the map with this number, once its beacon's state was this. Not saved.
    lights: (usize, bool, Vec<Light>),
}

/// Something that shines at night: where it is, how far it reaches, and how strongly.
type Light = (i32, i32, i32, f32);

impl Game {
    /// Steps into the day.
    fn hour(&self) -> i32 {
        (self.village.steps() + self.evening.sat) % DAY
    }

    /// How much of the day has gone by, from 0 to 1.
    pub(crate) fn sun(&self) -> f32 {
        self.hour() as f32 / DAY as f32
    }

    /// What a clock says.
    pub(crate) fn clock_words(&self) -> String {
        let (next, at) = match self.hour() {
            hour @ ..NIGHTFALL => ("nightfall", NIGHTFALL - hour),
            hour => ("morning", DAY - hour),
        };
        format!("Tick, tock. It's {at} step{} until {next}.", if at == 1 { "" } else { "s" })
    }

    pub(crate) fn part_of_day(&self) -> Part {
        match self.hour() {
            ..DUSK => Part::Day,
            DUSK..NIGHTFALL => Part::Dusk,
            NIGHTFALL..DAWN => Part::Night,
            _ => Part::Dawn,
        }
    }

    /// The player has come to this map just now, or has loaded a game here.
    fn look_about(&mut self) {
        self.evening.came = Some((self.map, self.village.day(), self.part_of_day()));
    }

    /// The day and the part of it to go by for whoever sets up in the villages now and then.
    pub(crate) fn since_arriving(&self) -> (i32, Part) {
        match self.evening.came {
            Some((map, day, part)) if map == self.map => (day, part),
            _ => (self.village.day(), self.part_of_day()),
        }
    }

    /// Whether day and night can be told apart here. Some places have a sky of their own.
    fn open_sky(&self) -> bool {
        use Biome::*;
        let legend = (FROSTLIGHT..=FIRSTSTAR).contains(&self.map);
        !legend
            && matches!(
                self.this_map().biome,
                Meadow
                    | Shore
                    | Strand
                    | River
                    | Jungle
                    | Desert
                    | Marsh
                    | Forest
                    | Fell
                    | Snow
                    | Ash
                    | Flats
                    | Orchard
            )
    }

    /// The colour of the air, if it isn't plain daylight. A festival keeps the evening going all day long.
    pub(crate) fn shade(&self) -> Option<Rgb> {
        if !self.open_sky() {
            return None;
        }
        let mut hour = self.hour();
        if self.festive().is_some() && !(NIGHTFALL..DAWN).contains(&hour) {
            hour = DUSK + 45;
        }
        let after = AIR.iter().position(|(at, _)| *at > hour)?;
        let ((from, a), (to, b)) = (AIR[after - 1], AIR[after]);
        let dark = |c| if c == DARK && !self.flags[self.this_map().lit_by] { DARKER } else { c };
        let air = mix(dark(a), dark(b), (hour - from) as f32 / (to - from) as f32);
        (air != 0xffffff).then_some(air)
    }

    /// Says so when the light changes.
    fn watch_the_sky(&mut self) {
        let part = self.part_of_day();
        if self.evening.seen == Some(part) || self.toast.0 > 0 || !self.open_sky() {
            return;
        }
        if self.evening.seen.replace(part).is_some() {
            let words = match part {
                Part::Day => "It's morning.",
                Part::Dusk => "The light is going.",
                Part::Night => "Night has fallen.",
                Part::Dawn => "The sky is turning pale.",
            };
            self.toast = (150, words.into());
        }
    }

    /// Whoever steps out of the grass at night may be somebody who sleeps all day.
    fn night_kin(&mut self, kin: Kin) -> Kin {
        let at_home = self.this_map().wild.iter().any(|(kind, _)| *kind == kin.kind);
        let Some((_, kinds)) = NIGHT_KIN.iter().find(|(map, _)| *map == self.map) else {
            return kin;
        };
        if !at_home || self.part_of_day() != Part::Night || !self.rng.pct(SHARE) {
            return kin;
        }
        Kin::wild(kinds[self.rng.below(kinds.len() as u32) as usize], kin.level, &mut self.rng)
    }

    fn sit_by_the_fire(&mut self) {
        self.say("The hearth is warm. You and your kin rest a while.");
        self.events.push_back(Event::Heal);
        let late = matches!(self.part_of_day(), Part::Dusk | Part::Night);
        let question = if late {
            "Stay by the fire until morning?"
        } else {
            "Stay by the fire until nightfall?"
        };
        self.events.push_back(Event::Offer(question.into(), vec![Event::Do(Game::doze)]));
    }

    /// Moves the sun on until this part of the day begins, and leaves the market where it is.
    pub(crate) fn skip_to(&mut self, part: Part) {
        let until = match part {
            Part::Day => DAY,
            Part::Dusk => DUSK,
            Part::Night => NIGHTFALL,
            Part::Dawn => DAWN,
        };
        self.evening.sat = (self.evening.sat + (until - self.hour()).rem_euclid(DAY)) % DAY;
        self.evening.seen = Some(part);
    }

    /// Until morning if it is late, and until nightfall if it isn't.
    fn doze(&mut self) {
        let late = matches!(self.part_of_day(), Part::Dusk | Part::Night);
        self.skip_to(if late { Part::Day } else { Part::Night });
        self.say(if late {
            "The fire burns low, and somebody puts a blanket round you. When you wake, it's morning."
        } else {
            "You watch the flames and lose track of the time. When you look up, the windows are dark."
        });
    }

    /// Looks for everything that shines, once for each map and again when its beacon is lit.
    fn find_lights(&mut self) {
        let lit = self.flags[self.this_map().lit_by] || self.map == WICK;
        if (self.evening.lights.0, self.evening.lights.1) == (self.map, lit) && !self.evening.lights.2.is_empty() {
            return;
        }
        let m = self.this_map();
        // The player's own lantern goes first. It is moved to wherever they are.
        let mut lights = vec![(0, 0, 44, 0.8)];
        for (x, y) in houses::windows(m) {
            lights.push((x, y, 20, if lit { 1.0 } else { 0.5 }));
        }
        if lit {
            for y in 0..m.h() {
                for x in (0..m.w()).filter(|x| m.tile(*x, y) == 'L') {
                    lights.push((x * 16 + 8, y * 16 - 2, 46, 1.0));
                }
            }
            for y in 0..m.h() {
                for x in (0..m.w()).filter(|x| matches!(m.ent(*x, y).map(Entity::core), Some(Entity::Beacon(_)))) {
                    lights.push((x * 16 + 8, y * 16 - 8, 80, 1.0));
                }
            }
        }
        self.evening.lights = (self.map, lit, lights);
    }

    fn draw_lights(&self, c: &mut Canvas, darkness: f32) {
        for (i, &(x, y, reach, strength)) in self.evening.lights.2.iter().enumerate() {
            let (x, y) = if i == 0 { self.lantern_at() } else { (x, y) };
            c.glow(x, y, reach, LAMPLIGHT, strength * darkness);
        }
    }
}

/// From 0 in daylight to 1 at night.
fn darkness(air: Rgb) -> f32 {
    let red = |c: Rgb| (c >> 16 & 255) as f32;
    ((255.0 - red(air)) / (255.0 - red(DARK))).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{FIRST_OF_SOLMARK, N_COMMON, SPECIES};
    use crate::world::maps::{in_solmark, F_BEACON, F_START, LODGE, MAPS, MOSS};

    fn at(map: usize, hour: i32) -> Game {
        let mut g = Game::new(5, None);
        g.flags[F_START] = true;
        g.map = map;
        g.village.pass(hour);
        g
    }

    #[test]
    fn the_light_changes_smoothly_and_comes_back() {
        assert_eq!(at(FERN, 0).shade(), None);
        assert_eq!(at(LODGE, 450).shade(), None);
        let mut g = at(FERN, 0);
        g.flags[g.this_map().lit_by] = true;
        let mut last = 0xffffff;
        for _ in 0..DAY {
            g.village.pass(1);
            let air = g.shade().unwrap_or(0xffffff);
            for s in [16, 8, 0] {
                assert!(((air >> s & 255) as i32 - (last >> s & 255) as i32).abs() < 12, "a jump at {}", g.hour());
            }
            last = air;
        }
        assert_eq!((last, g.part_of_day()), (0xffffff, Part::Day));
    }

    #[test]
    fn nights_are_darker_without_the_beacon() {
        let mut g = at(MOSS, 450);
        g.find_lights();
        let out = (g.shade(), g.evening.lights.2.len());
        g.flags[F_BEACON] = true;
        g.find_lights();
        assert_eq!((out.0, g.shade()), (Some(DARKER), Some(DARK)));
        assert!(g.evening.lights.2.len() > out.1, "the lamps and the beacon should shine");
    }

    #[test]
    fn some_kin_only_come_out_at_night() {
        for (map, kinds) in NIGHT_KIN {
            let by_day = |kind: u16| MAPS[*map].wild.iter().any(|(k, _)| *k == kind);
            for &kind in *kinds {
                let (kin, level) = (&SPECIES[kind as usize], MAPS[*map].lvls.1);
                // In Solmark they are of Solmark, as everything that is wild over there.
                let ours = if in_solmark(*map) { FIRST_OF_SOLMARK..SPECIES.len() } else { 0..N_COMMON };
                assert!(ours.contains(&(kind as usize)) && !by_day(kind), "{} on {}", kin.name, MAPS[*map].name);
                assert!(kin.evo.is_none_or(|(at, _)| at > level), "{} is too old for its shape", kin.name);
            }
            for (hour, some) in [(100, false), (450, true)] {
                let mut g = at(*map, hour);
                let usual = Kin::new(MAPS[*map].wild[0].0, 9);
                let met: Vec<Kin> = (0..80).map(|_| g.night_kin(usual.clone())).collect();
                assert_eq!(kinds.iter().all(|kind| met.iter().any(|kin| kin.kind == *kind)), some);
                assert!(met.iter().any(|kin| kin.kind == usual.kind) && met.iter().all(|kin| kin.level == 9));
                assert!(some || met.iter().all(|kin| kin.kind == usual.kind));
            }
        }
    }

    #[test]
    fn sitting_by_the_fire_moves_the_sun_but_not_the_market() {
        let mut g = at(LODGE, DAY * 3 + 100);
        assert_eq!(g.to_save().matches("\nevening ").count(), 0);
        for part in [Part::Night, Part::Day, Part::Night, Part::Day] {
            g.doze();
            assert_eq!((g.part_of_day(), g.village.day()), (part, 3));
            let h = Game::new(2, Some(&g.to_save()));
            assert_eq!(h.hour(), g.hour());
        }
        GOSSIP.iter().for_each(|words| assert!(words.chars().all(has_glyph), "{words}"));
    }
}
