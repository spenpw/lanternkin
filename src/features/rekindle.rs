//! Rekindled rivals: a keeper you have beaten rests a few days, then relights their lantern and would like another go.
//! Nobody steps out in front of you for it. A rematch changes nothing but coins, glow and when the next one is.
//! A day here is a market day in the village, so time passes by doing things and never by waiting or loading.
use crate::battle::{Foe, Kin};
use crate::data::*;
use crate::engine::gfx::*;
use crate::features::village::Village;
use crate::features::{hooks, Feature};
pub use crate::flags::rekindle::*;
use crate::game::Figure;
use crate::game::{Event, Game};
use crate::story::{ceiling, second_best, HOME_TOP};
use crate::world::maps::*;

pub static FEATURE: Feature = Feature {
    save: |g| g.embers.to_save(),
    load: |g, key, n| {
        if key == "embers" {
            g.embers.load(n);
        }
    },
    mend: |g| g.embers.settle(&g.flags, g.village.day()),
    news: Game::relit_news,
    greet: |g, who| matches!(who, Entity::Keeper(k, _) if g.rematch_ask(*k)),
    ready: |g, battle| battle.edge += g.rematch_edge(battle.foe),
    beaten: |g, keeper, first| {
        if first {
            g.embers.beaten(keeper, g.village.day());
        } else {
            g.rematch_won(keeper);
        }
    },
    stand: |g, figures| {
        for (mark, _, ent) in g.this_map().entities {
            let Entity::Keeper(keeper, _) = ent.core() else { continue };
            let Some((x, y)) = g.this_map().find(*mark).filter(|_| g.relit(*keeper)) else {
                continue;
            };
            // Something new to say comes first, and one mark is enough.
            if g.here(g.map, x, y).is_some() && !hooks::beckons(g, x, y) {
                figures.push(Figure::above(x, y, |g, t| draw_mark(&mut g.canvas, t)));
            }
        }
    },
    ..Feature::PLAIN
};

/// Days a keeper rests: after the first battle, and how many more after each rematch, up to five times.
const REST: i32 = 4;
const LONGER: i32 = 2;

/// For each keeper: rematches won, and the day their lantern is lit again (0 until they are first beaten).
#[derive(Clone, Debug, PartialEq)]
pub struct Embers(Vec<(i32, i32)>);
impl Default for Embers {
    fn default() -> Self {
        Embers(vec![(0, 0); KEEPERS.len()])
    }
}

impl Embers {
    pub fn to_save(&self) -> String {
        format!("embers {}\n", self.0.iter().map(|e| format!("{} {}", e.0, e.1)).collect::<Vec<_>>().join(" "))
    }

    pub fn load(&mut self, n: &[i32]) {
        for (e, v) in self.0.iter_mut().zip(n.chunks_exact(2)) {
            *e = (v[0].clamp(0, 9999), v[1].clamp(0, 999_999));
        }
    }

    /// After loading: someone beaten before there were rematches is given a day, not all of them the same one.
    /// Nobody is ever left waiting longer than the longest rest.
    pub fn settle(&mut self, flags: &[bool], today: i32) {
        for (k, e) in self.0.iter_mut().enumerate().filter(|(k, _)| flags[*k]) {
            if e.1 == 0 {
                e.1 = today + 1 + k as i32 % 5;
            }
            e.1 = e.1.min(today + rest(5));
        }
    }

    /// The first defeat, which the story is about.
    pub fn beaten(&mut self, k: usize, today: i32) {
        if let Some(e) = self.0.get_mut(k) {
            *e = (0, today + REST);
        }
    }

    pub fn wins(&self, k: usize) -> i32 {
        self.0.get(k).map_or(0, |e| e.0)
    }
}

fn rest(wins: i32) -> i32 {
    REST + LONGER * wins.min(5)
}

fn warden(k: usize) -> bool {
    KEEPERS[k].name.starts_with("Warden")
}

/// How far a rematch may grow at each step of the story: level, team size and skill, by beacons lit plus the ending.
/// After that the level goes on rising with a player past `HOME_TOP`.
const TOP: [u8; 5] = [12, 18, 24, 42, HOME_TOP];
const TEAM: [usize; 5] = [2, 3, 4, 4, 5];
const SKILL: [u32; 5] = [30, 45, 58, 68, 78];

const ASKS: [&str; 6] = [
    "You again! Good. I relit my lantern this morning, and it's been leaning your way ever since.",
    "I've thought about our battle every night. I have a plan now. It's mostly 'win'.",
    "See that flame? You put it out last time. Look at it now!",
    "My kin have been practising. They made me hold the stopwatch.",
    "I was hoping you'd come by. My lantern burns better when there's somebody to beat.",
    "No hard feelings about last time. Plenty of soft ones. Shall we settle them?",
];

const WARDEN_ASKS: [&str; 3] = [
    "The beacon can mind itself for an hour. I'd like to see how your light has grown.",
    "A Warden shouldn't get rusty. Neither should a lamplighter. Show me what the road has taught you.",
    "I've relit my own lantern, just for this. No Hush, no duty. Only the two of us and our kin.",
];

const BEATEN: [&str; 4] = [
    "Out it goes again! You've grown. So have I, if you squint.",
    "Beaten fair and bright. I'll need a few days and a lot of lamp oil.",
    "That was even better than the first time!",
    "Ha! One day. Not today, but one day.",
];

impl Game {
    /// Whether this keeper's lantern is lit again. Never before they are beaten, and Wardens keep to their posts until
    /// the story is over.
    pub fn relit(&self, k: usize) -> bool {
        k < KEEPERS.len()
            && self.flags[k]
            && self.flags[F_BEACON]
            && (!warden(k) || self.flags[F_END])
            && self.embers.0[k].1 > 0
            && self.village.day() >= self.embers.0[k].1
    }

    /// The team they bring this time: their own kin, grown up, and friends they have made since.
    /// It follows from the save, so asking twice changes nothing.
    pub fn rematch_team(&self, k: usize) -> Vec<Kin> {
        let (own, tier) = (KEEPERS[k].team, Village::tier(&self.flags) as usize);
        let was = own.iter().map(|t| t.1).max().unwrap_or(5) as i32;
        // Matched to your second strongest anywhere, so leaving the strong ones at the lodge gains nothing.
        let you = second_best(self.party.iter().chain(&self.lodge).map(|k| k.level)).unwrap_or(5);
        let most = if TOP[tier] == HOME_TOP { ceiling(you) } else { TOP[tier] } as i32;
        let least = was + 2;
        let top = (you as i32 + self.embers.wins(k).min(2)).clamp(least, most.max(least));
        let mut team: Vec<(usize, i32)> = own.iter().map(|t| (t.0 as usize, top - (was - t.1 as i32).min(3))).collect();
        // Newcomers share a type with somebody already on the team and live wild where kin are no stronger than this.
        let size = TEAM[tier].min(self.party.len()).max(own.len());
        let kinds: Vec<Ty> = own.iter().flat_map(|t| SPECIES[t.0 as usize].types()).collect();
        let mut pool: Vec<usize> = MAPS
            .iter()
            .enumerate()
            // Friends are made at home.
            .filter(|(map, m)| (m.lvls.0 as i32) <= top && !in_solmark(*map))
            .flat_map(|(_, m)| m.wild.iter().map(|w| w.0 as usize))
            // Nobody up here has a kin of the deep.
            .filter(|&s| s < N_COMMON && SPECIES[s].types().iter().any(|t| kinds.contains(t)))
            .collect();
        pool.sort();
        pool.dedup();
        for i in 0..size - own.len() {
            pool.retain(|s| !team.iter().any(|t| grown(t.0, t.1) == grown(*s, top - 1)));
            if pool.is_empty() {
                break;
            }
            // One of the sturdier few, and somebody else next time.
            pool.sort_by_key(|&s| (-SPECIES[grown(s, top - 1)].base.iter().sum::<i32>(), s));
            let few = pool.len().min(10);
            team.insert(0, (pool[(k * 31 + i * 17 + self.embers.wins(k) as usize * 7) % few], top - 1));
        }
        team.into_iter()
            .map(|(kind, l)| {
                let l = (l + self.difficulty as i32 * 2 - 2).clamp(2, ceiling(you) as i32);
                let mut k = Kin::new(grown(kind, l) as _, l as u8);
                if self.difficulty == 2 {
                    k.gift = [11; 4];
                    k.hp = k.max_hp();
                }
                k
            })
            .collect()
    }

    /// Coins for a rematch: a fair purse the first time, and two thirds of it from then on.
    pub fn rematch_pay(&self, k: usize) -> i32 {
        let top =
            self.rematch_team(k).iter().map(|k| k.level as i32).max().unwrap_or(5) - (self.difficulty as i32 * 2 - 2);
        let full = top * if warden(k) { 22 } else { 12 };
        (if self.embers.wins(k) == 0 { full } else { full * 2 / 3 }) / 10 * 10
    }

    /// Extra skill for a keeper met again, on top of what they had the first time.
    pub(crate) fn rematch_edge(&self, foe: Foe) -> i32 {
        match foe {
            Foe::Keeper(k) if k < KEEPERS.len() && self.flags[k] => {
                (SKILL[Village::tier(&self.flags) as usize] as i32 - KEEPERS[k].skill as i32).max(0)
            }
            _ => 0,
        }
    }

    /// Talking to a beaten keeper. False if they have nothing to ask.
    pub(crate) fn rematch_ask(&mut self, k: usize) -> bool {
        if !self.relit(k) {
            return false;
        }
        let n = k + self.embers.wins(k) as usize;
        self.say(&format!("{}: {}", KEEPERS[k].name, if warden(k) { WARDEN_ASKS[n % 3] } else { ASKS[n % 6] }));
        if !self.flags[F_TOLD] {
            self.say(
                "Keepers you've beaten relight their lanterns after a few days, and their teams grow along with you. \
                Look for the flame above their heads.",
            );
            self.events.push_back(Event::Flag(F_TOLD));
        }
        if !self.party.iter().any(|k| k.alive()) {
            self.say("Your kin are worn out, though. The flame will keep until you're back.");
            return true;
        }
        let team = self.rematch_team(k);
        self.events.push_back(Event::Ask(
            format!(
                "{} kin, the strongest at level {}. The purse is {} coins. Battle again?",
                team.len(),
                team.iter().map(|k| k.level).max().unwrap_or(0),
                self.rematch_pay(k)
            ),
            vec![Event::Fight(Foe::Keeper(k), team)],
        ));
        true
    }

    /// Won again. Only the purse and the next rest: no flags, no beacons, no gifts.
    pub(crate) fn rematch_won(&mut self, k: usize) {
        let (Some(kp), true) = (KEEPERS.get(k), self.relit(k)) else { return };
        let pay = self.rematch_pay(k);
        let e = &mut self.embers.0[k];
        e.0 = (e.0 + 1).min(9999);
        e.1 = self.village.day() + rest(e.0);
        self.synth.play(crate::engine::audio::Tune::Win);
        self.say(&format!("{}: {}", kp.name, BEATEN[(k + self.embers.wins(k) as usize) % 4]));
        self.events.push_back(Event::Pay(pay));
    }

    /// Everyone waiting for a rematch on a map.
    pub fn relit_on(&self, m: usize) -> impl Iterator<Item = &'static str> + '_ {
        MAPS[m].entities.iter().filter_map(|e| {
            if let Entity::Keeper(k, _) = e.2 {
                self.relit(k).then(|| KEEPERS[k].name)
            } else {
                None
            }
        })
    }

    /// Said on arrival.
    pub(crate) fn relit_news(&mut self) {
        let n = self.relit_on(self.map).count();
        if n > 0 && self.toast.0 == 0 {
            self.toast = (
                150,
                if n == 1 {
                    "A rival has relit their lantern".into()
                } else {
                    format!("{n} rivals have relit their lanterns")
                },
            );
        }
    }
}

fn grown(mut kind: usize, level: i32) -> usize {
    while let Some((at, to)) = SPECIES[kind].evo {
        if level < at as i32 {
            break;
        }
        kind = to as usize;
    }
    kind
}

/// A small flame in a bubble, above someone who wants a rematch. Laid out from the tile's corner.
pub fn draw_mark(c: &mut Canvas, t: i32) {
    let (x, y) = (2 * RES, (-25 - (t / 16) % 2) * RES);
    c.rounded(x - 2, y - 2, 28, 28, 9, INK);
    for i in 0..6 {
        c.fine(x + 6 + i, y + 25 + i, 12 - i * 2, 2, INK);
    }
    c.rounded(x, y, 24, 24, 8, 0x4a3f7c);
    for i in 0..4 {
        c.fine(x + 8 + i, y + 23 + i, 8 - i * 2, 2, 0x4a3f7c);
    }
    flame(c, x + 12, y + 21, 18, t, 0xf07a3c, 0xffd86a);
}

/// A flickering flame standing on (x, y), in real pixels.
pub fn flame(c: &mut Canvas, x: i32, y: i32, h: i32, t: i32, edge: Rgb, heart: Rgb) {
    let h = h.max(3);
    let sway = |k: f32| ((t as f32 * 0.13 + k * 2.4).sin() * k * k * h as f32 * 0.13) as i32;
    for (scale, col) in [(1.0f32, edge), (0.6, heart), (0.28, 0xfffbe0)] {
        let hh = (h as f32 * scale) as i32;
        for i in 0..hh {
            // Round at the foot, widest a third of the way up, then drawn to a point.
            let k = i as f32 / hh as f32;
            let w = if k < 0.3 {
                (1.0 - ((0.3 - k) / 0.3).powi(2) * 0.6).sqrt()
            } else {
                (1.0 - (k - 0.3) / 0.7).powf(0.85)
            };
            let half = (w * hh as f32 * 0.31).round() as i32;
            c.fine(x - half + sway(i as f32 / h as f32), y - i - 1, half * 2 + 1, 1, col);
        }
    }
}

#[cfg(test)]
#[test]
fn everything_said_can_be_drawn() {
    for s in ASKS.iter().chain(&WARDEN_ASKS).chain(&BEATEN) {
        assert!(s.chars().all(has_glyph) && wrap(&format!("Archivist Nerith: {s}"), 292).len() <= 3, "{s}");
    }
    assert!(KEEPERS.iter().enumerate().filter(|(k, _)| warden(*k)).count() == 6);
}
