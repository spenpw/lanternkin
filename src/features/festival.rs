//! Festivals: for the last two market days in every seven, one of the villages stays up late. Lanterns drift over the
//! roofs, somebody is there with baskets for catching wishes, and a guest gets a small present once each time.
//!
//! When and where follows from the steps walked and the beacons lit, so the save only keeps which present was taken.
use super::Feature;
use crate::data::{look, Look, BRIGHT, DEW, EMBERSEED, HONEY};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::features::village::WISHES;
use crate::game::{Event, Figure, Game};
use crate::world::maps::{Biome, DOWN, F_BEACON, F_START, KILN, MAPS, MOSS, SALT, WICK};
use crate::world::tiles::hash;

pub static FEATURE: Feature = Feature {
    save: |g| match g.festival.present {
        0 => String::new(),
        round => format!("festival {round}\n"),
    },
    load: |g, key, numbers| {
        if let ("festival", [round]) = (key, numbers) {
            g.festival.present = (*round).max(0);
        }
    },
    forget: |g| g.festival = Calendar::default(),
    news: Game::festival_news,
    poke: |g, x, y| {
        let host = g.hosting((x, y));
        if let Some(festival) = host {
            g.join_festival(festival);
        }
        host.is_some()
    },
    chat: |g, x, y| {
        if let Some(festival) = g.festive().filter(|_| hash(x, y).is_multiple_of(2)) {
            g.say(festival.gossip);
        }
    },
    blocks: |g, x, y| g.hosting((x, y)).is_some(),
    beckons: |g, x, y| g.hosting((x, y)).is_some() && g.festival.present != g.festival_round(),
    stand: |g, figures| {
        if let Some(festival) = g.festive() {
            let ((x, y), colours) = (festival.host, festival.colours);
            figures.push(Figure::own(x, y, move |g, t| draw_stand(&mut g.canvas, colours, t)));
            figures.push(Figure::person(x, y, festival.look, DOWN));
        }
    },
    paint: |g, c, _| {
        if g.festive().is_some() {
            c.fade(0x2a2060, 0.26);
        }
    },
    light: |g, c, t| {
        if let Some(festival) = g.festive() {
            draw_sky(g, c, festival.colours, t);
        }
    },
    ..Feature::PLAIN
};

/// Market days from one festival to the next, and how many of them it lasts.
const EVERY: i32 = 7;
const LASTS: i32 = 2;

pub(crate) struct Festival {
    /// As it stands in a sentence.
    name: &'static str,
    map: usize,
    /// Nobody celebrates in the dark.
    after: usize,
    host: (i32, i32),
    look: Look,
    welcome: &'static str,
    gossip: &'static str,
    /// What the host gives to a guest, and how many.
    present: (usize, i32),
    colours: [Rgb; 3],
}

static FESTIVALS: [Festival; 4] = [
    Festival {
        name: "Lamp Night",
        map: WICK,
        after: F_START,
        host: (13, 10),
        look: look::ROSE,
        welcome: "Happy Lamp Night! We light every lamp in the village at once, and then nobody can find their own.",
        gossip: "And happy Lamp Night! That one up there is mine. Or that one.",
        present: (HONEY, 2),
        colours: [0xffd070, 0xffb050, 0xfff0b0],
    },
    Festival {
        name: "the Frog Fair",
        map: MOSS,
        after: F_BEACON,
        host: (10, 10),
        look: look::MOSS,
        welcome: "Welcome to the Frog Fair! Every frog on the lake sings tonight. We only bring the lanterns.",
        gossip: "Listen to those frogs! It's the Fair. They practise all week.",
        present: (DEW, 4),
        colours: [0xa8e878, 0x70d0a0, 0xf0f8a0],
    },
    Festival {
        name: "Ember Evening",
        map: KILN,
        after: F_BEACON + 1,
        host: (10, 9),
        look: look::MINER,
        welcome: "It's Ember Evening! The kilns are let go cold, just for tonight, and we send the last sparks up.",
        gossip: "It's Ember Evening, so I'm not allowed to work. It's awful. Have you had a bun?",
        present: (EMBERSEED, 1),
        colours: [0xff9050, 0xffc060, 0xff7060],
    },
    Festival {
        name: "Tide Day",
        map: SALT,
        after: F_BEACON + 2,
        host: (9, 6),
        look: look::SAILOR,
        welcome: "Happy Tide Day! We send a lantern up for every boat, so that they all know the way back.",
        gossip: "And a happy Tide Day to you. The blue lanterns are for the boats.",
        present: (BRIGHT, 2),
        colours: [0x80d0ff, 0xb0f0f0, 0xf0f8ff],
    },
];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Calendar {
    /// The last festival that gave the player a present, counted from 1.
    present: i32,
    /// The last one they heard about. Not saved.
    heard: i32,
}

impl Game {
    /// Which festival is next, or on now, counted from 1.
    fn festival_round(&self) -> i32 {
        self.village.day() / EVERY + 1
    }

    /// The festival that is on now, wherever it is.
    pub(crate) fn festival_on(&self) -> Option<&'static Festival> {
        let day = self.village.day();
        if day % EVERY < EVERY - LASTS || !self.flags[F_START] {
            return None;
        }
        let turn = &FESTIVALS[(day / EVERY) as usize % FESTIVALS.len()];
        Some(if self.flags[turn.after] { turn } else { &FESTIVALS[0] })
    }

    /// The same, if the player is there.
    fn festive(&self) -> Option<&'static Festival> {
        self.festival_on().filter(|festival| festival.map == self.map)
    }

    /// Whoever runs the festival stands here.
    fn hosting(&self, spot: (i32, i32)) -> Option<&'static Festival> {
        self.festive().filter(|festival| festival.host == spot)
    }

    /// Word gets about, once for each festival.
    fn festival_news(&mut self) {
        let Some(festival) = self.festival_on() else { return };
        if self.toast.0 > 0 || self.festival.heard == self.festival_round() {
            return;
        }
        if matches!(self.this_map().biome, Biome::Indoor | Biome::Cave | Biome::Tower) {
            return;
        }
        self.festival.heard = self.festival_round();
        let mut name = festival.name.to_string();
        name[..1].make_ascii_uppercase();
        self.toast = (240, format!("{name}, tonight in {}!", MAPS[festival.map].name));
        self.synth.sfx(Sfx::Level);
    }

    fn join_festival(&mut self, festival: &'static Festival) {
        self.say(festival.welcome);
        let round = self.festival_round();
        if self.festival.present != round {
            self.festival.present = round;
            let (item, count) = festival.present;
            self.say("Everybody who comes gets something. It wouldn't be a festival otherwise.");
            self.events.push_back(Event::Give(item, count));
        }
        if self.village.wishes.best == 0 {
            self.say(
                "The lanterns drop wishes on their way up. Catch some in a basket, and then let them go. That's how \
                they come true.",
            );
        }
        self.events.push_back(Event::Ask("Will you catch some wishes?".into(), vec![Event::Play(WISHES)]));
    }
}

/// Two tall poles with lanterns, and baskets at the host's feet. The canvas starts at the host's tile.
fn draw_stand(c: &mut Canvas, colours: [Rgb; 3], t: i32) {
    for (i, x) in [-7, 21].into_iter().enumerate() {
        c.rect(x - 1, -20, 4, 36, INK);
        c.rect(x, -19, 2, 34, 0x9a6a48);
        for (k, y) in [-17, -6].into_iter().enumerate() {
            let colour = colours[(i + k) % 3];
            let sway = ((t + i as i32 * 40 + k as i32 * 25) as f32 * 0.05).sin() as i32;
            c.ellipse(x + 1 + sway, y + 4, 11, 11, colour, 0.22);
            c.ellipse(x + 1 + sway, y + 4, 5, 6, INK, 1.0);
            c.ellipse(x + 1 + sway, y + 4, 4, 5, colour, 1.0);
            c.ellipse(x + sway, y + 3, 2, 2, 0xffffff, 0.7);
        }
    }
    for x in [-3, 15] {
        c.ellipse(x, 14, 5, 4, INK, 1.0);
        c.ellipse(x, 14, 4, 3, 0xb0783c, 1.0);
        c.rect(x - 4, 12, 9, 1, 0xe8bc78);
    }
}

/// Paper lanterns that drift up over the village for as long as the festival lasts.
fn draw_sky(g: &Game, c: &mut Canvas, colours: [Rgb; 3], t: i32) {
    let map = &MAPS[g.map];
    let (w, h) = (map.w() * 16, map.h() * 16);
    for i in 0..w * h / 9000 {
        let near = i % 3;
        let rise = (t * (2 + near) / 8 + (hash(i, 31) % 4096) as i32) % (h + 60);
        let x = (hash(i, 32) % w as u32) as i32 + ((t as f32 * 0.012 + i as f32).sin() * 12.0) as i32;
        let (y, r) = (h + 20 - rise, 3 + near);
        let colour = colours[i as usize % 3];
        c.ellipse(x, y, r * 3, r * 3, colour, 0.16);
        c.ellipse(x, y, r + 1, r + 2, mix(colour, INK, 0.55), 1.0);
        c.ellipse(x, y, r, r + 1, colour, 1.0);
        c.ellipse(x, y + r / 2, r / 2, r / 2, 0xffffff, 0.75);
        c.rect(x - r / 2, y + r + 1, r, 1, mix(colour, INK, 0.7));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::village::DAY;
    use crate::world::maps::LODGE;

    fn on_day(day: i32) -> Game {
        let mut g = Game::new(1, None);
        g.flags[F_START] = true;
        g.village.pass(day * DAY);
        g
    }

    #[test]
    fn they_come_round_and_only_to_places_with_light() {
        for day in 0..EVERY * 8 {
            let mut g = on_day(day);
            let on = day % EVERY >= EVERY - LASTS;
            assert_eq!(g.festival_on().map(|f| f.map), on.then_some(WICK), "day {day}");
            (0..3).for_each(|i| g.flags[F_BEACON + i] = true);
            let turn = [WICK, MOSS, KILN, SALT][(day / EVERY) as usize % 4];
            assert_eq!(g.festival_on().map(|f| f.map), on.then_some(turn), "day {day}");
        }
    }

    #[test]
    fn hosts_stand_on_open_ground_and_give_one_present() {
        for (i, festival) in FESTIVALS.iter().enumerate() {
            let mut g = on_day(i as i32 * EVERY + EVERY - LASTS);
            (0..3).for_each(|i| g.flags[F_BEACON + i] = true);
            let (x, y) = festival.host;
            g.map = LODGE;
            assert!(!g.blocked(festival.map, x, y), "{} has no room for its host", festival.name);
            g.map = festival.map;
            assert!(g.blocked(festival.map, x, y) && g.hosting((x, y)).is_some());
            let (item, count) = festival.present;
            let had = g.bag[item];
            g.join_festival(festival);
            g.join_festival(festival);
            let h = Game::new(2, Some(&g.to_save()));
            assert_eq!((h.bag[item], h.festival.present), (had + count, g.festival_round()));
            for words in [festival.name, festival.welcome, festival.gossip] {
                assert!(words.chars().all(has_glyph), "{words}");
            }
        }
    }
}
