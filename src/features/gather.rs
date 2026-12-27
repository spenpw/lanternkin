//! Gatherings: now and then a light nobody can explain draws one kind of kin to one open place for a while.
//! Which kin, where and when follow from the save alone: from its seed, the steps walked and the places visited so far.
//! The choice is made once, as a gathering begins, and then kept, so neither loading nor exploring changes it.
use crate::battle::{Kin, Rng};
use crate::data::*;
use crate::engine::gfx::*;
use crate::features::Feature;
use crate::game::Game;
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{hash, P};

pub static FEATURE: Feature = Feature {
    save: |g| g.gathering.to_save(),
    load: |g, key, n| {
        if key == "gather" {
            g.gathering.load(n);
        }
    },
    time: |g, _| g.gather(),
    news: Game::gather_news,
    wild: Game::flock,
    chat: |g, x, y| {
        if let Some(words) = g.gossip().filter(|_| g.hears_gossip(x, y)) {
            g.say(&words);
        }
    },
    floor: Game::draw_gathering,
    ..Feature::PLAIN
};

/// Market days from the start of one gathering to the next, and how many of them it lasts.
const EVERY: i32 = 5;
const LASTS: i32 = 3;
/// How many wild kin met there are of the gathered kind, in a hundred, and one in how many of those is gilded.
const SHARE: u32 = 60;
const GILDED: u32 = 40;
/// One tile of grass in this many has somebody in it who looks out: how often, and for how long, in frames.
const ONE_IN: u32 = 24;
const PEEP: (i32, i32) = (900, 220);

/// The latest gathering: which one it was, where, and who came. There is nothing to see once its days are over.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Gathering {
    round: i32,
    at: Option<(usize, usize)>,
}

impl Gathering {
    pub fn to_save(self) -> String {
        match self.at {
            Some((m, kind)) => format!("gather {} {m} {kind}\n", self.round),
            None => format!("gather {}\n", self.round),
        }
    }

    /// Anything that makes no sense any more, such as a kin that has moved away, counts as nobody having come.
    pub fn load(&mut self, n: &[i32]) {
        let Some(&round) = n.first() else { return };
        let at = if let [_, m, kind, ..] = *n {
            Some((m as usize, kind as usize))
                .filter(|&(m, kind)| m < MAPS.len() && open(m) && MAPS[m].wild.iter().any(|w| w.0 as usize == kind))
        } else {
            None
        };
        *self = Gathering { round: round.max(0), at };
    }
}

/// Open country with wild kin in it. The lights don't lead anybody across the sea.
fn open(m: usize) -> bool {
    !MAPS[m].wild.is_empty()
        && !in_solmark(m)
        && !MAPS[m].dark
        && !matches!(MAPS[m].biome, Biome::Indoor | Biome::Cave | Biome::Deep | Biome::Tower)
}

impl Game {
    /// Called whenever time has passed, and when a game is picked up again. A new gathering is chosen once, on its
    /// first day.
    pub(crate) fn gather(&mut self) {
        // Rounds are counted from 1; 0 is a save that has never seen one.
        let (day, seed) = (self.village.day(), self.village.seed());
        let round = day / EVERY + 1;
        if self.gathering.round == round || !self.flags[F_START] {
            return;
        }
        let last = self.gathering.at;
        let mut r = Rng((seed as u64 + 3).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (round as u64) << 9 | 1);
        for _ in 0..4 {
            r.next();
        }
        let mut places: Vec<usize> = (0..MAPS.len()).filter(|&m| self.been[m] && open(m)).collect();
        if places.len() > 1 {
            places.retain(|&m| last.is_none_or(|l| l.0 != m));
        }
        let at = (!places.is_empty()).then(|| {
            let m = places[r.below(places.len() as u32) as usize];
            // The rarer half of those who live there come more often: a gathering is a chance to meet them.
            let mut kin: Vec<(usize, u32)> = MAPS[m].wild.iter().map(|w| (w.0 as usize, w.1)).collect();
            kin.sort_by_key(|k| (k.1, k.0));
            let n = if r.pct(75) { kin.len().div_ceil(2) } else { kin.len() };
            (m, kin[r.below(n as u32) as usize].0)
        });
        self.gathering = Gathering { round, at };
    }

    /// The gathering going on now: map and species.
    pub fn gathered(&self) -> Option<(usize, usize)> {
        let day = self.village.day();
        self.gathering.at.filter(|_| self.gathering.round == day / EVERY + 1 && day % EVERY < LASTS)
    }

    /// A wild kin about to step out of the grass. Where kin are gathering it is usually one of them.
    pub(crate) fn flock(&mut self, k: Kin) -> Kin {
        let Some((m, kind)) = self.gathered() else { return k };
        if m != self.map || !self.rng.pct(SHARE) {
            return k;
        }
        let mut k = Kin::wild(kind as _, k.level, &mut self.rng);
        if !k.gild && self.rng.below(GILDED) == 0 {
            k.gild = true;
            for g in &mut k.gift {
                *g = 10 + self.rng.below(6) as u8;
            }
            k.hp = k.max_hp();
        }
        k
    }

    /// The same, for tests.
    pub fn debug_flock(&mut self, kin: Kin) -> Kin {
        self.flock(kin)
    }

    /// What people in the villages are saying about it.
    pub fn gossip(&self) -> Option<String> {
        let (m, kind) = self.gathered()?;
        let (n, at) = (SPECIES[kind].name, MAPS[m].name);
        let left = LASTS - self.village.day() % EVERY;
        let end = if left > 1 {
            "They'll stay a day or two yet."
        } else {
            "They'll be off again by tomorrow."
        };
        Some(match (kind + m) % 3 {
            0 => format!("Have you heard? {n} are gathering at {at}, round a light nobody can explain. {end}"),
            1 => format!("There's a strange glow over {at}, and every {n} for miles has gone to look. {end}"),
            _ => format!("Somebody saw a whole crowd of {n} at {at}. Even a gilded one, they swear! {end}"),
        })
    }

    /// Hearth keepers always pass it on, and so do some of the people about the villages.
    pub(crate) fn hears_gossip(&self, x: i32, y: i32) -> bool {
        self.this_map().wild.is_empty()
            && self.map != LODGE
            && !self.this_map().dark
            && hash(x + self.gathering.round, y).is_multiple_of(3)
    }
    pub(crate) fn gather_news(&mut self) {
        if let Some((m, kind)) = self.gathered() {
            if m == self.map && self.toast.0 == 0 {
                self.toast = (170, format!("{} are gathering here!", SPECIES[kind].name));
            }
        }
    }

    /// Lights drifting over the grass, and a few of them peeping out of it until you come close.
    pub(crate) fn draw_gathering(&self, c: &mut Canvas, t: i32) {
        let Some((m, kind)) = self.gathered() else { return };
        if m != self.map {
            return;
        }
        let map = &MAPS[m];
        let (org, me) = (c.org, (self.x, self.y));
        let (cx, cy) = (-org.0, -org.1);
        for ty in cy / P - 1..=(cy + PH) / P + 1 {
            for tx in cx / P - 1..=(cx + PW) / P + 1 {
                if !wild_tile(map.tile(tx, ty)) || map.ent(tx, ty).is_some() {
                    continue;
                }
                let n = hash(tx * 7 + 3, ty * 5 + self.gathering.round);
                if n.is_multiple_of(ONE_IN) && (tx - me.0).abs().max((ty - me.1).abs()) > 2 {
                    // Now and then one looks out over the blades for a while, and settles down again.
                    let k = (t + (n >> 4) as i32 % PEEP.0) % PEEP.0;
                    let up = (k.min(PEEP.1 - k) / 4).clamp(0, 14);
                    if up > 0 {
                        c.org = (tx * P - cx, ty * P - cy);
                        let s = kin::art::finish(kind, 22, false);
                        c.blit_fx(&s, -3, 12 - up, n >> 7 & 1 == 0, INK, 0.0, up);
                    }
                }
            }
        }
        c.org = org;
        for ty in cy / P - 1..=(cy + PH) / P + 1 {
            for tx in cx / P - 1..=(cx + PW) / P + 1 {
                let n = hash(tx * 3 + 11, ty * 13 + self.gathering.round) as i32;
                if !wild_tile(map.tile(tx, ty)) || n % 4 != 0 {
                    continue;
                }
                let a = t as f32 * 0.021 + (n % 628) as f32 * 0.01;
                let (x, y) = (tx * P + P / 2 + (a.sin() * 13.0) as i32, ty * P + 2 + ((a * 1.7).cos() * 9.0) as i32);
                let k = 0.55 + 0.45 * (a * 2.3).sin();
                mote(c, x, y, k);
            }
        }
    }
}

fn mote(c: &mut Canvas, x: i32, y: i32, k: f32) {
    for dy in -9..=9i32 {
        for dx in -9..=9i32 {
            let d = dx * dx + dy * dy;
            if d <= 81 {
                c.blend_dot(x + dx, y + dy, 0xffe48a, ((81 - d) as f32 * 1.7 * k) as u32);
            }
        }
    }
    c.fine(x - 1, y - 2, 3, 5, 0xfff6c8);
    c.fine(x - 2, y - 1, 5, 3, 0xfff6c8);
}

/// The mark on the map screen: one of them, in a ring of light. (x, y) is its middle in real pixels.
pub fn draw_mark(c: &mut Canvas, x: i32, y: i32, kind: usize, t: i32) {
    for i in 0..6 {
        let a = t as f32 * 0.03 + i as f32 * 1.047;
        mote(c, x + (a.cos() * 25.0) as i32, y + (a.sin() * 25.0) as i32, 0.8);
    }
    for (r, col) in [(21, INK), (19, 0xffd86a), (16, 0x4a3f7c)] {
        c.rounded(x - r, y - r, r * 2, r * 2, r, col);
    }
    let s = kin::art::finish(kind, 14, false);
    let org = c.org;
    c.org = (org.0 + x - s.w / 2, org.1 + y - s.h / 2);
    c.blit(&s, 0, 0, false);
    c.org = org;
}
