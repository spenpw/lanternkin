//! The kin that wander about the cottage: the first few of those resting at the lodge.
use super::DOORSTEP;
use crate::engine::audio::Sfx;
use crate::engine::rng::Rng;
use crate::features::friendship;
use crate::game::{Figure, Game};
use crate::world::maps::{delta, DOWN, MAPS, MYHOUSE};

pub(super) const MOST: usize = 5;
/// Frames that one step takes.
const STEP: i32 = 30;

pub(super) struct Roamer {
    /// Its place in the lodge.
    pub place: usize,
    pub at: (i32, i32),
    from: (i32, i32),
    dir: u8,
    /// Frames since it left the last tile, up to `STEP`.
    gone: i32,
    /// Frames until it thinks of somewhere else to be.
    rest: i32,
    petted: bool,
    rng: Rng,
}

const FOND: [&str; 6] = [
    "leans against your leg and hums.",
    "shows you its favourite corner. It's this one.",
    "has been minding the house. Everything is in order.",
    "rolls over. This is an invitation.",
    "was asleep, and pretends it wasn't.",
    "follows you to the hearth and back again.",
];

impl Game {
    /// As the player comes in, somebody is already there.
    pub(super) fn let_kin_in(&mut self) {
        self.cottage.roamers.clear();
        if self.map != MYHOUSE || !self.cottage.bought {
            return;
        }
        let seed = self.village.steps() as u64 * 2 + 0x9e37;
        let mut rng = Rng(seed);
        let resting = self.lodge.iter().enumerate().filter(|(_, kin)| !kin.by_fire).map(|(place, _)| place);
        for place in resting.take(MOST).collect::<Vec<_>>() {
            let free: Vec<_> = self.free_floor().collect();
            if free.is_empty() {
                return;
            }
            let at = free[rng.below(free.len() as u32) as usize];
            let rest = 30 + rng.below(150) as i32;
            let own = Rng(rng.next() as u64 + 1);
            self.cottage.roamers.push(Roamer {
                place,
                at,
                from: at,
                dir: DOWN,
                gone: STEP,
                rest,
                petted: false,
                rng: own,
            });
        }
    }

    fn free_floor(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        let m = &MAPS[MYHOUSE];
        (0..m.h()).flat_map(|y| (0..m.w()).map(move |x| (x, y))).filter(|spot| self.can_roam(*spot))
    }

    /// Nobody and nothing is on this tile, and it doesn't shut the player in.
    fn can_roam(&self, spot: (i32, i32)) -> bool {
        self.is_floor(spot)
            && spot != DOORSTEP
            && spot != (self.x, self.y)
            && spot != self.from
            && spot != (self.tail.0, self.tail.1)
            && self.standing(spot).is_none()
            && self.roamer_at(spot).is_none()
    }

    pub(super) fn roamer_at(&self, spot: (i32, i32)) -> Option<usize> {
        self.cottage.roamers.iter().position(|r| r.at == spot)
    }

    /// One frame of wandering.
    pub(super) fn let_kin_roam(&mut self) {
        for i in 0..self.cottage.roamers.len() {
            let roamer = &mut self.cottage.roamers[i];
            if roamer.gone < STEP {
                roamer.gone += 1;
                continue;
            }
            roamer.rest -= 1;
            if roamer.rest > 0 {
                continue;
            }
            // Mostly it goes on for a few tiles before it sits down again.
            roamer.rest = if roamer.rng.pct(60) { 1 } else { 60 + roamer.rng.below(200) as i32 };
            if roamer.rng.pct(40) {
                roamer.dir = roamer.rng.below(4) as u8;
            }
            let ((x, y), (dx, dy)) = (roamer.at, delta(roamer.dir));
            if self.can_roam((x + dx, y + dy)) {
                let roamer = &mut self.cottage.roamers[i];
                (roamer.from, roamer.at, roamer.gone) = ((x, y), (x + dx, y + dy), 0);
            } else {
                let roamer = &mut self.cottage.roamers[i];
                roamer.dir = roamer.rng.below(4) as u8;
            }
        }
    }

    pub(super) fn pet_roamer(&mut self, spot: (i32, i32)) -> bool {
        let Some(i) = self.roamer_at(spot) else { return false };
        let turn = self.village.steps() as usize + i;
        let roamer = &mut self.cottage.roamers[i];
        // It turns to the player, and stays for a moment.
        (roamer.dir, roamer.rest) = (self.dir ^ 1, 90);
        let first = !std::mem::replace(&mut roamer.petted, true);
        let Some(kin) = self.lodge.get_mut(roamer.place) else { return false };
        if first {
            friendship::warm(kin, 1);
        }
        let words = format!("{} {}", kin.name(), FOND[turn % FOND.len()]);
        self.synth.sfx(Sfx::Ting);
        self.say(&words);
        true
    }

    pub(super) fn show_roamers(&self, figures: &mut Vec<Figure>) {
        for roamer in &self.cottage.roamers {
            if let Some(kin) = self.lodge.get(roamer.place) {
                figures.push(Figure::kin(kin, (roamer.from, roamer.at), roamer.gone * 48 / STEP, roamer.dir));
            }
        }
    }
}
