//! The journal's gold leaf: as the journal fills, its pages turn gold, and there is a prize to take at each step.
//! Prizes are taken from the journal itself, so a save from before all this finds whatever it has already earned.
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::features::Feature;
use crate::game::{Event, Game, Pad};

pub static FEATURE: Feature = Feature {
    news: |g| {
        if g.toast.0 == 0 {
            g.leaf_news();
        }
    },
    befriended: Game::leaf_news,
    ..Feature::PLAIN
};

pub const N: usize = 8;
/// The kin who live wild, grow from those who do, or belong to the first story. Legends that come later in the list
/// are extra: they never count here, so nobody needs them to finish.
const COUNTED: usize = 256;
pub fn total() -> usize {
    SPECIES.len().min(COUNTED)
}

enum Gift {
    Coins(i32),
    Items(&'static [(usize, i32)]),
    Charm(u8),
    Brush,
}

use Gift::*;

struct Step {
    at: usize,
    name: &'static str,
    gift: Gift,
}

/// Friends needed, in order. The last step is the whole journal, whatever number stands here.
const STEPS: [Step; N] = [
    Step { at: 12, name: "5 Paper Lanterns", gift: Items(&[(LANTERN, 5)]) },
    Step { at: 25, name: "3 Glass Lanterns", gift: Items(&[(BRIGHT, 3)]) },
    Step { at: 50, name: "A Glow Locket", gift: Charm(LOCKET) },
    Step {
        at: 90,
        name: "A picnic for the road",
        gift: Items(&[(HONEY, 8), (EMBERSEED, 4)]),
    },
    Step {
        at: 130,
        name: "A Night Heart and a Day Heart",
        gift: Items(&[(NIGHTHEART, 1), (DAYHEART, 1)]),
    },
    Step { at: 170, name: "4000 coins, from the archive", gift: Coins(4000) },
    Step {
        at: 215,
        name: "One of every heartstone",
        gift: Items(&[
            (FERNHEART, 1),
            (COALHEART, 1),
            (RILLHEART, 1),
            (GALEHEART, 1),
            (CRAGHEART, 1),
            (BOLTHEART, 1),
            (NIGHTHEART, 1),
            (DAYHEART, 1),
        ]),
    },
    Step { at: 0, name: "The Gilder's Brush", gift: Brush },
];

pub fn needs(i: usize) -> usize {
    if i + 1 == N {
        total()
    } else {
        STEPS[i].at
    }
}

const LINES: [&str; N] = [
    "A dozen friends! The first page has gold edges.",
    "Somebody has drawn little lamps in the margins.",
    "Fifty names, and every one of them came to your light.",
    "The pages smell of honey. Someone has been reading.",
    "Half of all kin know you. The rest have heard of you.",
    "The archivists have asked for a copy. They've paid in advance.",
    "The gold has nearly reached the last page.",
    "Every page full. Something is waiting between the last two.",
];

impl Game {
    /// Friends who count towards the gold leaf.
    pub fn pages(&self) -> usize {
        self.friend.iter().take(total()).filter(|f| **f).count()
    }

    /// Steps reached whose prize has not been taken.
    pub fn leaves_waiting(&self) -> usize {
        (0..N).filter(|&i| !self.leaf[i] && self.pages() >= needs(i)).count()
    }

    /// Whether the brush that gilds is theirs: the prize for the whole journal.
    pub fn has_brush(&self) -> bool {
        self.leaf[N - 1]
    }
    pub(crate) fn leaf_news(&mut self) {
        if self.leaves_waiting() > 0 {
            self.toast = (150, "Gold leaf in your journal!".into());
        }
    }

    /// Takes a prize. False if it isn't earned, is already taken, or won't fit in the bag.
    pub fn leaf_take(&mut self, i: usize) -> bool {
        if self.leaf[i] || self.pages() < needs(i) {
            return false;
        }
        match STEPS[i].gift {
            Coins(n) => self.coins += n,
            Items(v) => {
                if v.iter().any(|&(it, n)| self.bag[it] + n > 99) {
                    return false;
                }
                for &(it, n) in v {
                    self.bag[it] += n;
                }
            }
            Charm(c) => {
                if self.charms[c as usize] >= 99 {
                    return false;
                }
                self.charms[c as usize] += 1;
            }
            Brush => self.events.push_back(Event::Say(
                "The last page turns gold, and the gold runs together like honey. Out from between the pages slips a \
                brush with bristles made of light.\n\
                You have the Gilder's Brush! There is only one, and nobody has been able to say who made it.\n\
                Choose Gild in the Kin menu to turn any kin you travel with to gold, or back again, as often as you \
                both like."
                    .into(),
            )),
        }
        self.leaf[i] = true;
        self.synth.sfx(if i + 1 == N { Sfx::Beacon } else { Sfx::Level });
        self.autosave();
        true
    }

    /// The brush changes how a kin looks, and nothing else about it.
    pub(crate) fn gild(&mut self, i: usize) {
        if !self.has_brush() {
            return;
        }
        let Some(k) = self.party.get_mut(i) else { return };
        k.gild = !k.gild;
        self.toast = (
            110,
            if k.gild {
                format!("{} shines like gold!", k.name())
            } else {
                format!("{} is its old self again.", k.name())
            },
        );
        self.synth.sfx(Sfx::Catch);
        self.autosave();
    }

    /// One frame of the gold leaf page. The answers: the cursor moved, and the page should close, menus and all.
    pub(crate) fn leaf_page(&mut self, cur: &mut usize, pad: &Pad) -> (bool, bool) {
        let old = *cur;
        if pad.hit(Pad::DOWN) {
            *cur = (*cur + 1) % N;
        }
        if pad.hit(Pad::UP) {
            *cur = (*cur + N - 1) % N;
        }
        let took = pad.hit(Pad::A) && self.leaf_take(*cur);
        if pad.hit(Pad::A) && !took {
            self.synth.sfx(Sfx::Bump);
        }
        (old != *cur, took && *cur + 1 == N)
    }
}

/// The step to look at first: one with a prize waiting, or else the next to reach.
pub fn first(g: &Game) -> usize {
    (0..N).find(|&i| !g.leaf[i]).unwrap_or(N - 1)
}

pub struct View {
    pub pages: usize,
    pub taken: [bool; N],
    pub bag: [i32; N_ITEMS],
}

pub fn draw(c: &mut Canvas, v: &View, cur: usize, t: i32) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 8, "The journal's gold leaf", AMBER);
    c.text_right(308, 8, &format!("Friends {}/{}", v.pages, total()), CREAM);
    // A tall page that turns gold from the foot up as friends are made.
    c.panel(8, 24, 62, 158);
    let (x, y, w, h) = (15 * RES, 31 * RES, 48 * RES, 144 * RES);
    let full = v.pages as f32 / total() as f32;
    let edge = y + h - (h as f32 * full) as i32;
    for yy in y..y + h {
        let gold = yy + ((yy as f32 * 0.4).sin() * 2.0) as i32 >= edge;
        for xx in x..x + w {
            let n = crate::world::tiles::hash(xx / 3, yy / 3) % 16;
            let shine = ((xx * 2 + yy - t * 2).rem_euclid(420) - 14).abs() < 14;
            c.dot(
                xx,
                yy,
                if gold {
                    mix(mix(0xe8a93a, 0xffd86a, n as f32 / 16.0), 0xfff8dc, if shine { 0.55 } else { 0.0 })
                } else {
                    mix(0xf2e2b8, 0xe2cc98, n as f32 / 20.0)
                },
            );
        }
    }
    for i in 0..9 {
        let yy = y + 26 + i * 28;
        c.fine(x + 12, yy, w - 24 - i % 3 * 14, 2, if yy > edge { 0xa86a20 } else { 0xb9a070 });
    }
    for i in 0..N {
        let yy = y + h - (h * needs(i) as i32 / total() as i32).min(h - 2);
        c.fine(x + w - 9, yy, 9, 2, if v.taken[i] { 0x8a4a34 } else { INK });
    }

    c.panel(74, 24, 238, 158);
    for (i, s) in STEPS.iter().enumerate() {
        let y = 32 + i as i32 * 18;
        let (got, due) = (v.taken[i], v.pages >= needs(i));
        if i == cur {
            c.select(78, y - 3, 230, 17);
        }
        c.text_right(106, y, &needs(i).to_string(), if due { AMBER } else { DIM });
        c.text(
            116,
            y,
            if i + 1 == N && !due { "Something only you will have" } else { s.name },
            if got {
                DIM
            } else if due {
                CREAM
            } else {
                0x8f86ac
            },
        );
        if got {
            tick(c, 294 * RES, (y + 1) * RES);
        } else if due {
            let g = if t / 16 % 2 == 0 { 0xffe9a0 } else { AMBER };
            c.pip(298, y + 5, g);
        }
    }
    c.panel(8, 186, 304, 32);
    let (got, need) = (v.taken[cur], needs(cur));
    let s = if got || v.pages >= need {
        LINES[cur].to_string()
    } else {
        let n = need - v.pages;
        format!("{n} more friend{} to go.", if n == 1 { "" } else { "s" })
    };
    c.text(18, 198, &s, if got { DIM } else { CREAM });
    let room = match STEPS[cur].gift {
        Items(l) => l.iter().all(|&(it, n)| v.bag[it] + n <= 99),
        _ => true,
    };
    c.text(
        12,
        224,
        if got || v.pages < need {
            "B: back to the journal"
        } else if room {
            "A: take it   B: back to the journal"
        } else {
            "Your bag is too full to take this   B: back"
        },
        DIM,
    );
}

fn tick(c: &mut Canvas, x: i32, y: i32) {
    for (o, col) in [(1, INK), (0, 0x8fe08a)] {
        for i in 0..5 {
            c.fine(x + i + o, y + 8 + i + o, 3, 4, col);
        }
        for i in 0..10 {
            c.fine(x + 4 + i + o, y + 12 - i + o, 3, 4, col);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::maps::*;
    #[test]
    fn steps_climb_to_the_whole_journal_and_fit() {
        for i in 1..N {
            assert!(needs(i) > needs(i - 1));
        }
        assert_eq!(needs(N - 1), total());
        for (s, l) in STEPS.iter().zip(LINES) {
            assert!(text_w(s.name) <= 172 && text_w(l) <= 284, "{} / {l}", s.name);
            assert!(s.name.chars().chain(l.chars()).all(has_glyph));
        }
    }

    /// One save can befriend all of them, whichever kin it began with.
    #[test]
    fn the_journal_can_be_filled_from_any_start() {
        for start in [0usize, 2, 4] {
            let mut got = vec![false; SPECIES.len()];
            for i in [start, 24, 25] {
                got[i] = true;
            }
            for (n, m) in MAPS.iter().enumerate() {
                for w in m.wild {
                    got[w.0 as usize] = true;
                }
                for (kind, g) in got.iter_mut().enumerate() {
                    *g |= crate::features::skills::lives_in_water(n, kind);
                }
                for e in m.entities {
                    if let Entity::Guardian(kind, ..) = e.2.core() {
                        got[*kind as usize] = true;
                    }
                }
            }
            for _ in 0..5 {
                for (i, s) in SPECIES.iter().enumerate() {
                    if got[i] {
                        for to in s.evo.iter().map(|e| e.1).chain(s.alt.iter().map(|a| a.1)) {
                            got[to as usize] = true;
                        }
                    }
                }
            }
            let missing: Vec<_> = (0..total()).filter(|&i| !got[i]).map(|i| SPECIES[i].name).collect();
            assert!(missing.is_empty(), "starting with {}: no way to befriend {missing:?}", SPECIES[start].name);
        }
    }
}
