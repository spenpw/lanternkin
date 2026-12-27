//! The Shadow Show's stage. Every evening it goes up in one of the villages, another each market day, and it is packed
//! up again before the morning. The show itself is a pastime: see features/village/shadows.rs.
use super::Feature;
use crate::data::{look, Look, LOCKET};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::features::evening::Part;
use crate::features::village::{ENCORE, SHADOWS};
use crate::game::{Event, Figure, Game};
use crate::world::maps::{DOWN, F_BEACON, F_START, KILN, MAPS, MOSS, SALT, WICK};

pub static FEATURE: Feature = Feature {
    news: Game::show_news,
    poke: |g, x, y| {
        let here = g.stage().is_some_and(|spot| spot == (x, y));
        if here {
            g.meet_storyteller();
        }
        here
    },
    blocks: |g, x, y| g.stage().is_some_and(|stage| y == stage.1 && (x - stage.0).abs() <= 1),
    beckons: |g, x, y| g.stage() == Some((x, y)) && g.village.shows.best >= ENCORE && !g.village.shows.thanked,
    stand: |g, figures| {
        if let Some((x, y)) = g.stage() {
            figures.push(Figure::own(x, y, |g, t| draw_screen(&mut g.canvas, t)));
            figures.push(Figure::person(x, y, HOLLIS, DOWN));
        }
    },
    light: |g, c, _| {
        if let Some((x, y)) = g.stage() {
            c.glow(x * 16 + 8, y * 16 - 4, 46, 0xffc870, 0.5);
        }
    },
    ..Feature::PLAIN
};

const HOLLIS: Look = look::wear(look::HOOD, [0x6a2438, 0x8a2f3f, 0xd8a47c, 0x2a1c30]);

/// Each village, what has to be lit there, and the middle of the stage.
const STAGES: [(usize, usize, (i32, i32)); 4] = [
    (WICK, F_START, (6, 8)),
    (MOSS, F_BEACON, (6, 9)),
    (KILN, F_BEACON + 1, (6, 10)),
    (SALT, F_BEACON + 2, (3, 10)),
];

impl Game {
    /// Where the stage stands on this map, if it is up.
    fn stage(&self) -> Option<(i32, i32)> {
        let (day, part) = self.since_arriving();
        let late = matches!(part, Part::Dusk | Part::Night);
        if !late || !self.flags[F_START] {
            return None;
        }
        let turn = &STAGES[day as usize % STAGES.len()];
        let (map, _, spot) = if self.flags[turn.1] { turn } else { &STAGES[0] };
        (*map == self.map).then_some(*spot)
    }

    /// On coming into the village.
    fn show_news(&mut self) {
        if self.toast.0 == 0 && self.stage().is_some() {
            self.toast = (200, format!("Shadow Show tonight in {}!", MAPS[self.map].name));
            self.synth.sfx(Sfx::Flicker);
        }
    }

    fn meet_storyteller(&mut self) {
        if self.village.shows.best >= ENCORE && !self.village.shows.thanked {
            self.village.shows.thanked = true;
            self.say(
                "Hollis: I've told stories for thirty years, and nobody ever threw me an encore before. Take this. You \
                hold a lantern like you mean it.",
            );
            return self.events.push_back(Event::Charm(LOCKET));
        }
        self.say(&format!("Hollis: Gather round! Tonight's story is \"{}\".", self.village.tale()));
        if self.village.shows.best == 0 {
            self.say(
                "All I need is somebody to throw the shadows. Your kin stands behind the paper, you hold the lantern. \
                Never mind how strong it is. Here it's all about how you shine.",
            );
        }
        if !self.can_fight() {
            return self.say("But your kin are asleep on their feet! Come back when they've had a rest.");
        }
        self.events.push_back(Event::Ask("Will you hold the lantern?".into(), vec![Event::Play(SHADOWS)]));
    }
}

/// A paper screen between two poles, lit from behind. The canvas starts at the storyteller's tile, who stands in front.
fn draw_screen(c: &mut Canvas, t: i32) {
    c.ellipse(8, 14, 25, 4, INK, 0.3);
    c.rect(-16, -20, 48, 35, INK);
    c.rect(-15, -19, 46, 26, 0xf4d088);
    let glow = 0.4 + 0.08 * (t as f32 * 0.17).sin();
    c.ellipse(8, -7, 18, 11, 0xfff4cc, glow);
    c.rect(-15, 7, 46, 7, 0x8a2f3f);
    for x in [-15, -7, 1, 9, 17, 25] {
        c.rect(x, 7, 3, 7, 0xa83a48);
    }
    for x in [-19, 32] {
        c.rect(x, -24, 4, 40, INK);
        c.rect(x + 1, -23, 2, 38, 0x9a6a48);
        c.ellipse(x + 1, -25, 3, 3, INK, 1.0);
        c.ellipse(x + 1, -25, 2, 2, 0xffd070, 1.0);
    }
    // Something small hops across the paper while nobody is looking.
    let way = t / 3 % 70;
    if way < 40 {
        let hop = (way as f32 * 0.6).sin().abs() * 4.0;
        c.ellipse(-12 + way, 2 - hop as i32, 4, 3, 0x5a3c40, 0.9);
        c.ellipse(-9 + way, -2 - hop as i32, 2, 3, 0x5a3c40, 0.9);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::village::DAY;
    use crate::world::maps::LODGE;

    fn at(day: i32, steps: i32, map: usize) -> Game {
        let mut g = Game::new(1, None);
        for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2] {
            g.flags[flag] = true;
        }
        g.map = map;
        g.village.pass(day * DAY + steps);
        g
    }

    #[test]
    fn it_goes_up_every_evening_on_open_ground() {
        for (day, (map, _, (x, y))) in STAGES.into_iter().enumerate() {
            let up: Vec<i32> = (0..DAY).step_by(10).filter(|&s| at(day as i32, s, map).stage().is_some()).collect();
            assert!((10..45).contains(&up.len()), "up for {} parts of 60", up.len());
            let mut g = at(day as i32, up[0], map);
            assert!((-1..=1).all(|dx| g.blocked(map, x + dx, y)) && !g.blocked(map, x, y + 1));
            g.map = LODGE;
            for x in x - 1..=x + 1 {
                assert!(!g.blocked(map, x, y), "{} has no room at {x},{y}", MAPS[map].name);
            }
        }
    }

    /// Dusk falls while the player is in the village: the stage is there the next time they come.
    #[test]
    fn it_never_goes_up_before_the_players_eyes() {
        let mut g = at(3, 0, SALT);
        crate::features::hooks::arrive(&mut g);
        let evening = (0..DAY).find(|&steps| at(3, steps, SALT).stage().is_some()).expect("every evening");
        g.village.pass(evening);
        assert!(g.stage().is_none(), "out of thin air");
        crate::features::hooks::arrive(&mut g);
        assert!(g.stage().is_some());
    }

    #[test]
    fn an_encore_earns_one_present() {
        let mut g = at(0, 0, WICK);
        g.village.shows.best = ENCORE;
        let gifts = |g: &Game| g.events.iter().filter(|event| matches!(event, Event::Charm(_))).count();
        g.meet_storyteller();
        g.meet_storyteller();
        assert_eq!(gifts(&g), 1);
    }
}
