//! Drowsy wicks: burned in the player's lantern, they smell so sleepy that wild kin weaker than the lead kin stay in bed.
//! There are three sorts, and the dearer ones burn for longer. Hearth shops sell more of them as the beacons are lit.
//!
//! They aren't in `ITEMS`, because Lanternkin Lite shares that list and its saves count on its length.
use super::Feature;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::game::{Event, Game};
use crate::world::maps::{F_BEACON, F_START};

pub struct Wick {
    pub name: &'static str,
    pub price: i32,
    /// How many steps it burns for.
    pub steps: i32,
    /// Shops have it once this has happened.
    after: usize,
}

pub const N: usize = 3;

/// A save remembers them by number: a new one goes at the end.
pub const WICKS: [Wick; N] = [
    Wick { name: "Drowsy Wick", price: 100, steps: 100, after: F_START },
    Wick { name: "Drowsier Wick", price: 180, steps: 200, after: F_BEACON + 1 },
    Wick { name: "Drowsiest Wick", price: 250, steps: 300, after: F_BEACON + 2 },
];

const MOST: i32 = 99;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Wicks {
    pub have: [i32; N],
    /// Steps until the one in the lantern has burnt down, and which it is.
    left: i32,
    lit: usize,
}

pub static FEATURE: Feature = Feature {
    save: |g| match &g.wicks {
        none if *none == Wicks::default() => String::new(),
        Wicks { have: [a, b, c], left, lit } => format!("wicks {a} {b} {c} {left} {lit}\n"),
    },
    load: |g, key, numbers| {
        if let ("wicks", [a, b, c, left, lit]) = (key, numbers) {
            let lit = (*lit).clamp(0, N as i32 - 1) as usize;
            let have = [a, b, c].map(|count| (*count).clamp(0, MOST));
            g.wicks = Wicks { have, left: (*left).clamp(0, WICKS[lit].steps), lit };
        }
    },
    forget: |g| g.wicks = Wicks::default(),
    // Only steps burn it down. A battle takes no light from the lantern.
    time: |g, steps| {
        if steps == 1 {
            g.burn_down();
        }
    },
    shy: |g, kin| g.wicks.left > 0 && g.party.iter().find(|own| own.alive()).is_some_and(|lead| kin.level < lead.level),
    signs: |g, c| {
        if g.wicks.left > 0 {
            draw_candle(c, g.wicks.left, g.ticks as i32);
        }
    },
    ..Feature::PLAIN
};

/// What the shops have by now.
pub fn on_sale(g: &Game) -> impl Iterator<Item = usize> + '_ {
    (0..N).filter(|&wick| g.flags[WICKS[wick].after])
}

/// What one of them does.
pub fn about(wick: usize) -> String {
    let steps = WICKS[wick].steps;
    format!("Burns in your lantern for {steps} steps. Wild kin weaker than the first in your party doze off.")
}

impl Game {
    /// What the bag says about one of them, which may be burning.
    pub(crate) fn wick_in_hand(&self, wick: usize) -> String {
        if self.wicks.left > 0 && self.wicks.lit == wick {
            format!("Burning in your lantern, for {} more steps.", self.wicks.left)
        } else {
            about(wick)
        }
    }

    /// Buys one, if there is money and room for it.
    pub(crate) fn buy_wick(&mut self, wick: usize) -> bool {
        let sold = self.coins >= WICKS[wick].price && self.wicks.have[wick] < MOST;
        if sold {
            self.coins -= WICKS[wick].price;
            self.wicks.have[wick] += 1;
        }
        sold
    }

    /// Puts one in the lantern. False if there is none, or one is burning already.
    pub(crate) fn light_wick(&mut self, wick: usize) -> bool {
        if self.wicks.have[wick] == 0 || self.wicks.left > 0 {
            return false;
        }
        self.wicks.have[wick] -= 1;
        (self.wicks.left, self.wicks.lit) = (WICKS[wick].steps, wick);
        self.synth.sfx(Sfx::Flicker);
        self.toast = (150, format!("{} lit: {} steps", WICKS[wick].name, WICKS[wick].steps));
        true
    }

    /// Another of the sort that `lit` names.
    fn light_next(&mut self) {
        self.light_wick(self.wicks.lit);
    }

    /// A step with one burning. When it goes out, the next is offered: the same sort, or else the smallest there is.
    fn burn_down(&mut self) {
        if self.wicks.left == 0 {
            return;
        }
        self.wicks.left -= 1;
        if self.wicks.left > 0 {
            return;
        }
        let lit = self.wicks.lit;
        let next = std::iter::once(lit).chain(0..N).find(|&wick| self.wicks.have[wick] > 0);
        let out = format!("The {} has burnt down.", WICKS[lit].name);
        let Some(next) = next else { return self.say(&out) };
        self.wicks.lit = next;
        let question = format!("{out} Light a {}? You have {}.", WICKS[next].name, self.wicks.have[next]);
        self.events.push_back(Event::Ask(question, vec![Event::Do(Game::light_next)]));
    }
}

/// A small candle in the corner of the screen, and the steps it has left.
fn draw_candle(c: &mut Canvas, left: i32, t: i32) {
    let words = left.to_string();
    c.panel(6, 212, text_w(&words) + 30, 22);
    c.ellipse(17, 219, 5, 5, 0xb090ff, 0.25);
    c.ellipse(17, 219 - (t / 12) % 2, 2, 3, 0xd8c0ff, 1.0);
    c.rect(15, 222, 4, 7, CREAM);
    c.text(26, 218, &words, CREAM);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Mode;
    use crate::kin::Kin;
    use crate::world::maps::{delta, wild_tile, FERN, MAPS, RIGHT};

    /// In the tall grass, with this lead kin.
    fn in_the_grass(level: u8) -> Game {
        let mut g = Game::new(5, None);
        g.party = vec![Kin::new(10, level)];
        g.flags[F_START] = true;
        g.drawing = false;
        g.mode = Mode::World;
        g.map = FERN;
        g.settle_pos();
        g
    }

    /// How many wild kin come out in so many steps on grass.
    fn met(g: &mut Game, steps: i32) -> usize {
        let map = &MAPS[FERN];
        let open = |g: &Game, x, y| wild_tile(map.tile(x, y)) && !g.blocked(FERN, x, y);
        let spots = (0..map.h()).flat_map(|y| (0..map.w()).map(move |x| (x, y)));
        let (x, y) = spots.into_iter().find(|&(x, y)| open(g, x, y) && open(g, x + 1, y)).expect("tall grass");
        let mut count = 0;
        for step in 0..steps {
            (g.x, g.y) = (x + step % 2, y);
            g.grace = -1;
            g.debug_rustle();
            count += g.fade.take().is_some() as usize;
        }
        assert_eq!(delta(RIGHT), (1, 0));
        count
    }

    #[test]
    fn weaker_kin_doze_and_stronger_ones_do_not() {
        assert!(met(&mut in_the_grass(50), 400) > 10);
        for (level, some) in [(50, false), (1, true)] {
            let mut g = in_the_grass(level);
            g.wicks.have[0] = 1;
            assert!(g.light_wick(0));
            assert_eq!(met(&mut g, 400) > 0, some, "level {level}");
        }
    }

    #[test]
    fn each_burns_for_its_steps_and_then_offers_the_next() {
        for wick in 0..N {
            let mut g = in_the_grass(9);
            g.wicks.have[wick] = 2;
            assert!(g.light_wick(wick) && !g.light_wick(wick), "one at a time");
            for _ in 1..WICKS[wick].steps {
                g.burn_down();
            }
            assert!(g.events.is_empty() && g.wicks.left == 1);
            let saved = Game::new(1, Some(&g.to_save()));
            assert_eq!(saved.wicks, g.wicks);
            g.burn_down();
            assert!(matches!(g.events.pop_front(), Some(Event::Ask(..))));
            assert!(g.light_wick(wick) && !g.light_wick(wick));
            g.wicks.left = 1;
            g.burn_down();
            assert!(matches!(g.events.pop_front(), Some(Event::Say(_))), "none left to offer");
        }
    }

    #[test]
    fn shops_have_more_sorts_as_the_beacons_are_lit() {
        let mut g = in_the_grass(9);
        assert_eq!(on_sale(&g).collect::<Vec<_>>(), [0]);
        g.flags[F_BEACON + 1] = true;
        g.flags[F_BEACON + 2] = true;
        assert_eq!(on_sale(&g).count(), N);
        g.coins = WICKS[1].price;
        assert!(g.buy_wick(1) && !g.buy_wick(1) && g.coins == 0 && g.wicks.have == [0, 1, 0]);
    }
}
