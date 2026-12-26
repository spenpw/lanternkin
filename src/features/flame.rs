//! Reading a kin's flame: what it was born with, which nothing ever changes, shown as four flames and put into kind
//! words. The lantern folder in Wickhollow reads them from the start; from the Kiln Light on, players can do it
//! themselves.
use crate::battle::Kin;
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::features::names::Who;
use crate::features::rekindle::flame;
use crate::features::Feature;
pub use crate::flags::flame::*;
use crate::game::{Event, Game, Pad};
use crate::kin;
use crate::world::maps::*;

pub static FEATURE: Feature = Feature { chat: |g, _, _| g.folder(), ..Feature::PLAIN };

/// Lit once players can read flames themselves.
pub const F_ABLE: usize = F_BEACON + 1;
pub const ABLE: &str = "By the light of the kiln, you can see it: a small flame in every kin, each one burning its \
    own way.\n\
    You can read flames yourself now! Open a kin's page and choose its Temper, or look when you name a new friend.";

const STATS: [&str; 4] = ["HP", "Attack", "Guard", "Speed"];
const WORDS: [&str; 4] = ["low", "steady", "bright", "brilliant"];
const TINTS: [Rgb; 4] = [0xe09a78, 0xffc14d, 0xffe27a, 0xfffbe0];
/// How a gift burns: 0 low, 1 steady, 2 bright, 3 brilliant. The steps follow what gifts do: from 9 up they help, below
/// 5 they hold back.
pub fn grade(gift: u8) -> usize {
    match gift {
        0..=3 => 0,
        4..=8 => 1,
        9..=12 => 2,
        _ => 3,
    }
}

/// The whole flame in a sentence, and what this kin does best. Every one of them is good news.
pub fn verdict(kin: &Kin) -> (&'static str, &'static str) {
    let sum: i32 = kin.gift.iter().map(|g| *g as i32).sum();
    let (least, most) = (*kin.gift.iter().min().unwrap(), *kin.gift.iter().max().unwrap());
    let all = match sum {
        46.. => "What a blaze! People will be telling stories about this flame for years.",
        36..=45 => "A strong, glad flame. The whole room is brighter for it.",
        24..=35 => "A good, true flame. You could walk home by it on any night.",
        _ => "A small flame, held close, and the warmest kind there is. It burns for you.",
    };
    let best = if most - least <= 1 {
        "Nothing outshines the rest: it does a little of everything, and does it well."
    } else {
        [
            "It burns longest. When others tire, this one will still be on its feet.",
            "Its heart is in its Attack. It means every blow.",
            "Its heart is in its Guard. It would stand in front of you in any storm.",
            "Its heart is in its Speed. It's always first to the door.",
        ][kin.gift.iter().position(|g| *g == most).unwrap()]
    };
    (all, best)
}

/// What a temper raises and lowers.
pub fn temper(kin: &Kin) -> String {
    match TEMPERS[kin.temper as usize % TEMPERS.len()] {
        (n, up, down) if up < 3 && down < 3 => {
            format!("{n} temper: {} a tenth higher, {} a tenth lower.", STAT[up], STAT[down])
        }
        (n, ..) => format!("{n} temper: nothing raised and nothing lowered."),
    }
}

/// Which kin have been read, as one bit each: the party, then the lodge.
pub fn to_save(party: &[Kin], lodge: &[Kin]) -> String {
    let bits = |v: &[Kin]| {
        if v.is_empty() {
            "-".into()
        } else {
            v.iter().map(|k| if k.read { '1' } else { '0' }).collect::<String>()
        }
    };
    format!("flames {} {}\n", bits(party), bits(lodge))
}

pub fn load(s: &str, party: &mut [Kin], lodge: &mut [Kin]) {
    let Some(l) = s.lines().filter_map(|l| l.strip_prefix("flames ")).next_back() else {
        return;
    };
    for (list, bits) in [party, lodge].into_iter().zip(l.split(' ')) {
        for (k, b) in list.iter_mut().zip(bits.chars()) {
            k.read = b == '1';
        }
    }
}

impl Game {
    pub fn reads_flames(&self) -> bool {
        self.flags[F_ABLE]
    }

    /// The lantern folder at home, after whatever else she says.
    pub(crate) fn folder(&mut self) {
        if self.map != COTTAGE || self.party.is_empty() {
            return;
        }
        if !self.flags[F_TOLD] {
            self.say(
                "Do you know why I fold them so thin? Hold one up to a kin and its own flame shines through. No two \
                burn alike, and they burn that way from the day they're born.",
            );
            self.events.push_back(Event::Flag(F_TOLD));
        } else if self.reads_flames() {
            self.say("You've the eye for flames yourself now, dear. But two pairs are nicer than one.");
        }
        self.events.push_back(Event::Ask(
            "Shall I fold a lantern for one of yours, and read its flame?".into(),
            vec![Event::Flame],
        ));
    }

    /// Opens a reading, which also marks the kin as read from now on.
    pub(crate) fn read_flame(&mut self, who: Who) -> Option<Reading> {
        let k = self.whose_mut(who)?;
        let first = !std::mem::replace(&mut k.read, true);
        self.synth.sfx(Sfx::Flicker);
        if first {
            self.autosave();
        }
        Some(Reading { who: Some(who), cur: 0, t: 0 })
    }

    /// One frame of a reading. True once it is over.
    pub(crate) fn reading(&mut self, r: &mut Reading, pad: &Pad) -> bool {
        let Some(_) = r.who else {
            let n = self.party.len().max(1);
            let old = r.cur;
            if pad.hit(Pad::DOWN) {
                r.cur = (r.cur + 1) % n;
            }
            if pad.hit(Pad::UP) {
                r.cur = (r.cur + n - 1) % n;
            }
            if r.cur != old {
                self.synth.sfx(Sfx::Blip);
            }
            if pad.hit(Pad::A) {
                match self.read_flame((false, r.cur)) {
                    Some(new) => *r = new,
                    None => return true,
                }
            }
            return pad.hit(Pad::B);
        };
        r.t += 1;
        if (0..4).any(|i| r.t == START + i * EACH) {
            self.synth.sfx(Sfx::Flicker);
        }
        if !pad.hit(Pad::A | Pad::B) {
            return false;
        }
        if r.t < DONE {
            r.t = DONE;
            false
        } else {
            true
        }
    }
}

/// Choosing whose flame to read, and then reading it.
pub struct Reading {
    pub who: Option<Who>,
    pub cur: usize,
    t: i32,
}

const START: i32 = 24;
const EACH: i32 = 26;
const DONE: i32 = START + EACH * 4 + 10;
impl Reading {
    pub fn choose() -> Self {
        Reading { who: None, cur: 0, t: 0 }
    }

    pub fn draw(&self, c: &mut Canvas, k: &Kin, t: i32) {
        c.clear(0x1f1a3a);
        for r in (0..5).rev() {
            c.ellipse(60, 76, 60 + r * 30, 50 + r * 22, 0xffb050, 0.05);
        }
        c.text(12, 8, &format!("{}'s flame", k.name()), AMBER);
        c.text_right(308, 8, &format!("Lv{}", k.level), CREAM);
        // The kin, seen through a folded lantern.
        let (cx, cy) = (60 * RES, 77 * RES);
        let lit = (self.t as f32 / 50.0).min(1.0);
        c.rounded(cx - 40, cy - 106, 80, 16, 5, INK);
        c.rounded(cx - 37, cy - 103, 74, 10, 4, 0x8a4a34);
        for (g, col) in [
            (0, INK),
            (3, mix(0x8a5a4a, 0xe88a4a, lit)),
            (9, mix(0xb08a68, 0xffc860, lit)),
            (18, mix(0xc8b090, 0xffe9b0, lit)),
        ] {
            c.rounded(cx - 96 + g, cy - 92 + g, 192 - g * 2, 184 - g * 2, 56 - g / 2, col);
        }
        for i in -3..=3i32 {
            let w = 84 - i.abs() * i.abs() * 2;
            c.fine(cx - w, cy + i * 24, w * 2, 1, mix(0xa89070, 0xf0c078, lit));
        }
        c.rounded(cx - 40, cy + 90, 80, 16, 5, INK);
        c.rounded(cx - 37, cy + 93, 74, 10, 4, 0x8a4a34);
        c.blit_fx(&kin::art::finish(k.kind as usize, 72, k.gild), 24, 40, false, 0x7a3a2a, 0.75 * (1.0 - lit), 72);

        c.panel(114, 24, 198, 106);
        for (i, g) in k.gift.iter().enumerate() {
            let (x, w) = (138 + i as i32 * 49, grade(*g));
            let up = ((self.t - START - i as i32 * EACH) as f32 / EACH as f32).clamp(0.0, 1.0);
            c.rounded(x * RES - 9, 92 * RES, 18, 14, 3, INK);
            c.rounded(x * RES - 7, 92 * RES + 1, 14, 11, 2, 0xf2e2c0);
            if up > 0.0 {
                let h = ([26, 46, 72, 100][w] as f32 * up * (2.0 - up)) as i32;
                if w > 1 {
                    c.ellipse(x, 90 - h / 4, 10 + w as i32 * 3, h / 4 + 6, 0xffc860, 0.10 * w as f32 * up);
                }
                let (edge, heart) =
                    [(0xb8502e, 0xf09a50), (0xf07a3c, 0xffd86a), (0xff9a3c, 0xffe27a), (0xffc14d, 0xfff6c0)][w];
                flame(c, x * RES, 92 * RES, h, t + i as i32 * 31, edge, heart);
                if w == 3 && up == 1.0 {
                    for s in 0..4 {
                        let a = (t + s * 23) % 92;
                        let (sx, sy) =
                            (x * RES + ((a as f32 * 0.1 + s as f32 * 2.0).sin() * 16.0) as i32, 92 * RES - 40 - a);
                        if sy > 34 * RES {
                            c.fine(sx, sy, 3, 3, mix(0xffe48a, 0x2a2350, a as f32 / 92.0));
                        }
                    }
                }
            }
            c.text_center(x, 102, STATS[i], CREAM);
            if up == 1.0 {
                c.text_center(x, 115, WORDS[w], TINTS[w]);
            }
        }
        c.panel(8, 136, 304, 82);
        if self.t >= DONE {
            let (all, best) = verdict(k);
            let mut y = 144;
            for (s, col) in [(all, CREAM), (best, AMBER)] {
                for l in wrap(s, 284) {
                    c.text(18, y, &l, col);
                    y += 13;
                }
            }
            c.text(18, 200, &temper(k), DIM);
        } else {
            c.text(18, 144, ["Hold still a moment...", "There. Do you see it?"][(self.t > START) as usize], DIM);
        }
        c.text(12, 224, "A flame never changes. It can only be fed.", DIM);
    }
}

/// Next to a stat on a kin's page: a small flame as tall as its gift. (x, y) is the left of its foot, in screen units.
pub fn small(c: &mut Canvas, x: i32, y: i32, gift: u8, t: i32) {
    let w = grade(gift);
    let (edge, heart) = [(0xb8502e, 0xf09a50), (0xf07a3c, 0xffd86a), (0xff9a3c, 0xffe27a), (0xffc14d, 0xfff6c0)][w];
    flame(c, x * RES + 5, y * RES, [8, 12, 17, 23][w], t, edge, heart);
}

#[cfg(test)]
#[test]
fn every_reading_is_kind_and_fits() {
    let mut r = crate::battle::Rng(5);
    let mut seen = std::collections::HashSet::new();
    let mut test = |k: &Kin| {
        let (a, b) = verdict(k);
        assert!(wrap(a, 284).len() + wrap(b, 284).len() <= 4 && text_w(&temper(k)) <= 284, "{a} {b}");
        assert!(a.chars().chain(b.chars()).chain(temper(k).chars()).all(has_glyph));
        // It praises the strongest gift, or none in particular when they are all alike.
        let top = *k.gift.iter().max().unwrap();
        if let Some(i) = (1..4).find(|&i| b.contains(STATS[i])) {
            assert_eq!(k.gift[i], top);
        }
        seen.insert(a);
    };
    for i in 0..4000 {
        let mut k = Kin::wild((i % 256) as _, 20, &mut r);
        test(&k);
        k.gift = [(i % 16) as u8; 4];
        test(&k);
    }
    assert_eq!(seen.len(), 4);
    for l in ABLE.split('\n') {
        assert!(wrap(l, 292).len() <= 3);
    }
}
