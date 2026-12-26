//! Fishing: cast, wait for the bite, and reel in without snapping the line.
use super::*;

// ---------------------------------------------------------------------------- fishing
pub struct Catch {
    pub name: &'static str,
    mm: (i32, i32),
    coins: i32,
    weight: u32,
    depth: f32,
    vigour: f32,
    col: [u32; 2],
    shape: u8,
}

pub(super) const fn f(
    name: &'static str,
    mm: (i32, i32),
    coins: i32,
    weight: u32,
    depth: f32,
    vigour: f32,
    col: [u32; 2],
    shape: u8,
) -> Catch {
    Catch { name, mm, coins, weight, depth, vigour, col, shape }
}

/// Five to a place, commonest first. Shapes: 0 slim, 1 round, 2 long, 3 flat.
#[rustfmt::skip]
pub const CATCHES: [Catch; 15] = [
    f("Wick Minnow", (40, 90), 4, 34, 0.15, 0.3, [0xf0c060, 0xfff0b0], 0),
    f("Button Carp", (120, 260), 5, 28, 0.4, 0.5, [0xd08a50, 0xf4c890], 1),
    f("Mudwhisker", (200, 420), 7, 20, 0.85, 0.7, [0x7a6a58, 0xb8a080], 2),
    f("Willow Tench", (180, 380), 7, 14, 0.6, 0.7, [0x5f9a68, 0xb0d890], 1),
    f("The Mayor", (520, 780), 16, 5, 0.9, 1.3, [0x4a5a88, 0xf0d070], 1),
    f("Tin Herring", (150, 290), 9, 34, 0.2, 0.5, [0x98b4c8, 0xe8f4fc], 0),
    f("Bellfish", (180, 340), 10, 26, 0.45, 0.6, [0xe0a848, 0xfff0a0], 1),
    f("Rope Eel", (500, 980), 13, 20, 0.8, 0.9, [0x8a6a50, 0xd8b088], 2),
    f("Moonplaice", (240, 460), 14, 14, 0.95, 0.8, [0xb0a8d8, 0xf4f0ff], 3),
    f("Lantern Cod", (600, 1150), 28, 5, 0.75, 1.4, [0x3f7a80, 0xffe08a], 1),
    f("Sailback", (260, 480), 15, 34, 0.15, 0.7, [0x4a88c8, 0xb8e0f8], 0),
    f("Quilt Ray", (400, 820), 17, 24, 0.9, 0.9, [0xb06a88, 0xf0c0c8], 3),
    f("Kettle Puffer", (180, 360), 17, 22, 0.5, 0.8, [0xd87848, 0xffe0b0], 1),
    f("Glass Pike", (560, 1080), 22, 14, 0.65, 1.2, [0x78c8b8, 0xe0fff4], 2),
    f("Old Fathom", (1400, 2300), 45, 5, 0.95, 1.6, [0x3a3f78, 0xa0d8ff], 1),
];

pub(super) struct Water {
    name: &'static str,
    kin: &'static [u16],
    lvls: (u8, u8),
    sea: [u32; 3],
}

pub(super) const WATERS: [Water; 3] = [
    Water {
        name: "Wickhollow pond",
        kin: &[10, 59, 110],
        lvls: (3, 5),
        sea: [0x5aa8c8, 0x2f6f90, 0x8a7a50],
    },
    Water {
        name: "Saltspire pier",
        kin: &[20, 149, 144, 153],
        lvls: (13, 16),
        sea: [0x4a90c8, 0x20508a, 0xd8b880],
    },
    Water {
        name: "Low Harbour jetty",
        kin: &[152, 151, 81],
        lvls: (24, 27),
        sea: [0x3f78b0, 0x1a3568, 0x9a88a0],
    },
];

/// Marks a swimmer that is a wild kin rather than a fish.
const KIN: usize = 5;
const HOOK_X: f32 = 166.0;
const TOP: f32 = 96.0;
const DEEP: f32 = 182.0;

struct Swim {
    kind: usize,
    mm: i32,
    x: f32,
    y: f32,
    v: f32,
    heed: i32,
    shy: i32,
}

pub(super) enum Cast {
    Book,
    Lure,
    /// The swimmer at the hook, and how long until it bites or loses interest.
    Nibble(usize, i32),
    Bite(usize, i32),
    Reel {
        kind: usize,
        mm: i32,
        far: f32,
        tense: f32,
        hot: i32,
        beat: i32,
    },
    /// Landed: fish, size, whether it is a record, and what it earned.
    Card(usize, i32, bool, String),
    Slip(i32),
    Meet(Kin),
}

pub(super) struct Fishing {
    place: usize,
    wild: bool,
    gentle: bool,
    /// Which of `POLES` is in use.
    pole: usize,
    hook: f32,
    shoal: Vec<Swim>,
    pub(super) state: Cast,
    t: i32,
}

/// Beats of a pull: calm, then a warning, then the tug itself.
const WARN: i32 = 50;

fn tug(kind: usize, beat: i32, vigour: f32) -> (bool, bool) {
    let (calm, pull) = (150 - (vigour * 30.0) as i32 + kind as i32 * 3, 40 + (vigour * 30.0) as i32);
    let b = beat % (calm + WARN + pull);
    ((calm..calm + WARN).contains(&b), b >= calm + WARN)
}

impl Fishing {
    pub(super) fn new(place: usize, wild: bool, gentle: bool) -> Self {
        Fishing {
            place,
            wild,
            gentle,
            pole: 0,
            hook: TOP + 20.0,
            shoal: vec![],
            state: Cast::Book,
            t: 0,
        }
    }

    fn fish(&self, kind: usize) -> &'static Catch {
        &CATCHES[self.place * 5 + kind.min(4)]
    }

    fn vigour(&self, kind: usize) -> f32 {
        if kind == KIN {
            1.0
        } else {
            self.fish(kind).vigour
        }
    }

    fn spawn(&self, rng: &mut Rng, anywhere: bool) -> Swim {
        let kin = self.wild && !self.shoal.iter().any(|s| s.kind == KIN) && rng.pct(5);
        let mut n = rng.below(CATCHES[self.place * 5..self.place * 5 + 5].iter().map(|c| c.weight).sum());
        let kind = if kin {
            KIN
        } else {
            (0..5)
                .find(|&k| {
                    let w = self.fish(k).weight;
                    if n < w {
                        true
                    } else {
                        n -= w;
                        false
                    }
                })
                .unwrap_or(0)
        };
        let mm = {
            let (a, b) = self.fish(kind).mm;
            let mm = a + (rng.below((b - a) as u32 + 1) + rng.below((b - a) as u32 + 1)) as i32 / 2;
            // Giants only come to a pole that could hold them.
            let giants = POLES[self.pole].giants;
            if giants > 0 && !kin && rng.pct(giants) {
                b + (b - a) / 4 + rng.below((b / 3) as u32) as i32
            } else {
                mm
            }
        };
        let depth = if kin {
            0.2 + rng.below(70) as f32 / 100.0
        } else {
            (self.fish(kind).depth + (rng.below(30) as f32 - 15.0) / 100.0).clamp(0.05, 1.0)
        };
        let v = (0.35 + rng.below(40) as f32 / 100.0) * if rng.pct(50) { 1.0 } else { -1.0 };
        let x = if anywhere {
            rng.below(320) as f32
        } else if v > 0.0 {
            -24.0
        } else {
            344.0
        };
        Swim {
            kind,
            mm,
            x,
            y: TOP + depth * (DEEP - TOP),
            v,
            heed: 0,
            shy: if anywhere { 60 } else { 0 },
        }
    }

    pub(super) fn tick(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        self.pole = village.pole as usize;
        self.swim(rng);
        match &mut self.state {
            Cast::Book => {
                if pad.hit(Pad::A) {
                    self.state = Cast::Lure;
                    synth.sfx(Sfx::Splash);
                }
            }
            Cast::Lure => self.lure(pad, rng, synth),
            Cast::Nibble(fish, left) => {
                let fish = *fish;
                *left -= 1;
                if pad.hit(Pad::A) {
                    self.spook(fish);
                    synth.sfx(Sfx::Splash);
                } else if *left <= 0 {
                    synth.sfx(Sfx::Alert);
                    self.state = Cast::Bite(fish, if self.gentle { 260 } else { 170 });
                }
            }
            Cast::Bite(fish, left) => {
                let fish = *fish;
                *left -= 1;
                if pad.hit(Pad::A) {
                    synth.sfx(Sfx::Splash);
                    let Swim { kind, mm, .. } = self.shoal[fish];
                    self.state = Cast::Reel { kind, mm, far: 100.0, tense: 20.0, hot: 0, beat: 0 };
                } else if *left <= 0 {
                    self.spook(fish);
                    synth.sfx(Sfx::Splash);
                }
            }
            Cast::Reel { .. } => return self.reel(pad, village, rng, synth),
            Cast::Slip(left) => {
                *left -= 1;
                if *left <= 0 {
                    self.state = Cast::Lure;
                }
            }
            Cast::Card(..) => {
                if pad.hit(Pad::A) {
                    self.hook = TOP + 20.0;
                    self.state = Cast::Lure;
                    synth.sfx(Sfx::Splash);
                }
            }
            Cast::Meet(kin) => {
                if pad.hit(Pad::A) {
                    return vec![Gain::Wild(kin.clone())];
                }
            }
        }
        vec![]
    }

    /// Everyone swims on, except whoever is at the hook.
    fn swim(&mut self, rng: &mut Rng) {
        if self.shoal.is_empty() {
            for _ in 0..6 {
                let fish = self.spawn(rng, true);
                self.shoal.push(fish);
            }
        }
        let held = match self.state {
            Cast::Nibble(fish, _) | Cast::Bite(fish, _) => Some(fish),
            _ => None,
        };
        for i in 0..self.shoal.len() {
            let fish = &mut self.shoal[i];
            fish.shy = (fish.shy - 1).max(0);
            if held == Some(i) {
                let mouth = HOOK_X - fish.v.signum() * 13.0;
                fish.x += (mouth - fish.x) * 0.06;
                fish.y += (self.hook - fish.y) * 0.08;
                continue;
            }
            fish.x += fish.v * if fish.shy > 0 { 1.6 } else { 1.0 };
            if !(-30.0..350.0).contains(&fish.x) {
                self.shoal[i] = self.spawn(rng, false);
            }
        }
    }

    /// Up and down move the hook. A fish that has it near for long enough begins to nibble.
    fn lure(&mut self, pad: &Pad, rng: &mut Rng, synth: &mut Synth) {
        if pad.held(Pad::UP) {
            self.hook = (self.hook - 1.0).max(TOP);
        }
        if pad.held(Pad::DOWN) {
            self.hook = (self.hook + 1.0).min(DEEP);
        }
        for (i, fish) in self.shoal.iter_mut().enumerate() {
            if fish.shy > 0 || (fish.x - HOOK_X).abs() > 32.0 || (fish.y - self.hook).abs() > 13.0 {
                fish.heed = 0;
                continue;
            }
            fish.heed += 1;
            if fish.heed > 24 {
                synth.sfx(Sfx::Blip);
                self.state = Cast::Nibble(i, 60 + rng.below(70) as i32);
                break;
            }
        }
    }

    /// Holding A winds the line in and strains it, most of all while the fish pulls.
    fn reel(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        let Cast::Reel { kind, mm, far, tense, hot, beat } = &mut self.state else {
            return vec![];
        };
        let (kind, mm) = (*kind, *mm);
        let vigour = if kind == KIN { 1.0 } else { CATCHES[self.place * 5 + kind].vigour };
        let (warns, pulls) = tug(kind, *beat, vigour);
        *beat += 1;
        if warns && !tug(kind, *beat - 2, vigour).0 {
            synth.sfx(Sfx::Flicker);
        }
        if pad.held(Pad::A) {
            let strain = if self.gentle { 0.65 } else { 1.0 } * POLES[self.pole].strain;
            *far -= if pulls { 0.12 } else { 0.42 };
            *tense += strain * if pulls { 1.3 + vigour * 0.4 } else { 0.45 };
            if *beat % 12 == 0 {
                synth.sfx(Sfx::Reel);
            }
        } else {
            *tense -= 1.1;
            if pulls {
                *far = (*far + 0.06 * vigour).min(100.0);
            }
        }
        *tense = tense.clamp(0.0, 100.0);
        *hot = if *tense >= 100.0 { *hot + 1 } else { 0 };
        let (snaps, lands) = (*hot > 50, *far <= 0.0);
        if snaps {
            synth.sfx(Sfx::Splash);
            self.shoal.retain(|fish| fish.kind != kind || fish.mm != mm);
            let fish = self.spawn(rng, false);
            self.shoal.push(fish);
            self.state = Cast::Slip(110);
        } else if lands {
            self.shoal.clear();
            if kind != KIN {
                return self.land(kind, mm, village, rng, synth);
            }
            let water = &WATERS[self.place];
            let (least, most) = water.lvls;
            synth.sfx(Sfx::Catch);
            let who = water.kin[rng.below(water.kin.len() as u32) as usize];
            let level = least + rng.below((most - least + 1) as u32) as u8;
            self.state = Cast::Meet(Kin::wild(who, level, rng));
        }
        vec![]
    }

    /// A fish is out of the water: it is measured, and the first of the day is paid for.
    fn land(&mut self, kind: usize, mm: i32, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        let best = &mut village.fish[self.place * 5 + kind];
        let record = mm > *best;
        *best = mm.max(*best);
        synth.sfx(if record { Sfx::Catch } else { Sfx::Level });
        let paid = village.claim(FISH);
        let mat = [0, 2, 2][self.place];
        let extra = paid && rng.pct(35);
        let giant = mm > self.fish(kind).mm.1;
        let coins = self.fish(kind).coins * if giant { 2 } else { 1 };
        let mut gains = vec![Gain::Luck];
        if paid {
            gains.push(Gain::Coins(coins));
        }
        if extra {
            gains.push(Gain::Mat(mat));
        }
        gains.push(Gain::Save);
        self.state = Cast::Card(kind, mm, record, purse(paid, coins, extra.then(|| a(MATS[mat])).as_deref()));
        gains
    }

    fn spook(&mut self, i: usize) {
        let f = &mut self.shoal[i];
        f.shy = 200;
        f.heed = 0;
        self.state = Cast::Lure;
    }

    pub(super) fn coach(&self) -> u16 {
        match &self.state {
            Cast::Lure => {
                // Go to the depth of whichever fish is due at the hook soonest.
                let due = |f: &Swim| {
                    let d = (HOOK_X - f.x) * f.v.signum();
                    if d < -20.0 || f.shy > 0 {
                        9999.0
                    } else {
                        d / f.v.abs()
                    }
                };
                let Some(f) = self.shoal.iter().min_by(|a, b| due(a).total_cmp(&due(b))) else {
                    return 0;
                };
                if f.y < self.hook - 5.0 {
                    Pad::UP
                } else if f.y > self.hook + 5.0 {
                    Pad::DOWN
                } else {
                    0
                }
            }
            Cast::Reel { kind, tense, beat, .. } => {
                let (w, p) = tug(*kind, *beat, self.vigour(*kind));
                if !w && !p && *tense < 62.0 {
                    Pad::A
                } else {
                    0
                }
            }
            Cast::Nibble(..) | Cast::Slip(_) => 0,
            Cast::Meet(_) => {
                if self.t % 8 < 4 {
                    Pad::B
                } else {
                    0
                }
            }
            _ => {
                if self.t % 8 < 4 {
                    Pad::A
                } else {
                    0
                }
            }
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, village: &Village, hero: &Sprite, t: i32) {
        if let Cast::Book = self.state {
            self.draw_book(c, village, t);
            return;
        }
        self.draw_water(c, t);
        self.draw_pier(c, hero);
        let hook = self.hook_at(t);
        self.draw_line(c, hook, t);
        self.draw_shoal(c, hook, t);
        self.draw_bite(c, t);
        self.draw_words(c);
        self.draw_card(c, t);
    }

    /// The book of this water: every fish in it, and the longest measured.
    fn draw_book(&self, c: &mut Canvas, village: &Village, t: i32) {
        let w = &WATERS[self.place];
        page(c, w.name);
        c.text_right(308, 8, &format!("Paid today {}/{}", village.paid(FISH), PAID[FISH]), CREAM);
        c.panel(8, 24, 304, 176);
        for k in 0..5 {
            let (fish, y, mm) = (self.fish(k), 34 + k as i32 * 32, village.fish[self.place * 5 + k]);
            c.rounded(20 * RES, y * RES, 52 * RES, 26 * RES, 8, mix(w.sea[0], w.sea[1], 0.6));
            draw_fish(c, 46, y + 13, 34, fish, false, t / 16 + k as i32, if mm > 0 { None } else { Some(0x1c2850) });
            c.text(84, y + 4, if mm > 0 { fish.name } else { "Not measured yet" }, if mm > 0 { CREAM } else { DIM });
            c.text(84, y + 16, ["Often about", "Often about", "Now and then", "Now and then", "Very rare"][k], DIM);
            if mm > 0 {
                c.text_right(298, y + 9, &size(mm), AMBER);
            }
        }
        c.text(
            12,
            210,
            &format!("With {}. They all go back in the water.", POLES[village.pole as usize].name),
            CREAM,
        );
        c.text(12, 224, "A: cast   B: home", DIM);
    }

    /// Sky, far shore, water in bands, and the bed.
    fn draw_water(&self, c: &mut Canvas, t: i32) {
        let w = &WATERS[self.place];
        for i in 0..11 {
            c.rect(0, i * 7, W, 7, mix(0x8fd0ec, 0xfbe8c8, i as f32 / 11.0));
        }
        if self.place == 0 {
            for i in 0..12 {
                c.ellipse(i * 30 + 8, 78, 20, 14 + i * 7 % 9, if i % 2 == 0 { 0x4f9a68 } else { 0x5faa70 }, 1.0);
            }
        } else {
            c.ellipse(250, 80, 60, 16, 0x7a9ab0, 1.0);
            c.ellipse(196, 81, 34, 9, 0x8aa8bc, 1.0);
        }
        c.ellipse(276, 22, 10, 10, 0xfff6d0, 1.0);
        c.ellipse(276, 22, 15, 15, 0xfff6d0, 0.25);
        for i in 0..16 {
            c.rect(0, 78 + i * 8, W, 8, mix(w.sea[0], w.sea[1], i as f32 / 15.0));
        }
        for x in 0..PW / 4 {
            let a = (x as f32 * 0.09 + t as f32 * 0.05).sin() * 2.0;
            c.fine(x * 4, 78 * RES - 1 + a as i32, 4, 4, 0xd8f4f8);
        }
        for i in 0..6 {
            let x = (i * 67 + t / 9) % 360 - 40;
            for k in 0..5 {
                c.fine(
                    (x - k * 4) * RES,
                    (86 + k * 9) * RES,
                    20,
                    18,
                    mix(mix(w.sea[0], w.sea[1], (8 + k * 9) as f32 / 126.0), 0xffffff, 0.07),
                );
            }
        }
        c.ellipse(80, 202, 130, 12, w.sea[2], 1.0);
        c.ellipse(260, 204, 110, 13, mix(w.sea[2], INK, 0.15), 1.0);
        for i in 0..9 {
            let (x, sway) = (i * 41 + 12, ((t + i * 40) as f32 * 0.03).sin());
            for k in 0..14 {
                c.fine(
                    x * RES + (sway * k as f32 * 0.5) as i32,
                    (198 - k * 2) * RES,
                    5 - k / 4,
                    4,
                    if i % 3 == 0 { 0xa85a78 } else { 0x3f8a68 },
                );
            }
        }
        for i in 0..5 {
            let y = 190 - (t / 2 + i * 37) % 105;
            c.ellipse(60 + i * 52 + (t / 14 + i) % 3, y, 1, 1, 0xd8f4f8, 0.7);
        }
    }

    /// The pier with the angler on it.
    fn draw_pier(&self, c: &mut Canvas, hero: &Sprite) {
        for x in [18, 64, 100] {
            c.rect(x, 74, 6, 60, 0x5f4030);
            c.rect(x + 1, 74, 2, 60, 0x8a6048);
        }
        c.rect(0, 66, 112, 9, 0x5f4030);
        c.rect(0, 66, 112, 7, 0xb0825a);
        c.rect(0, 66, 112, 1, 0xd8ae80);
        for x in 0..9 {
            c.rect(x * 13 + 4, 67, 1, 6, 0x7a5540);
        }
        c.ellipse(91, 66, 8, 2, INK, 0.3);
        c.blit(hero, 79, 43, false);
    }

    /// Rod, line, float and hook.
    fn draw_line(&self, c: &mut Canvas, (hx, hy): (i32, i32), t: i32) {
        let (bend, reeling) = if let Cast::Reel { tense, .. } = self.state {
            (tense as i32 / 8, true)
        } else {
            (0, false)
        };
        let tip = (HOOK_X as i32 - 4 - bend / 2, 30 + bend);
        for i in 0..=60 {
            let k = i as f32 / 60.0;
            let (x, y) = (98.0 + (tip.0 - 98) as f32 * k, 58.0 + (tip.1 - 58) as f32 * k.powf(0.8));
            c.fine(
                (x * 2.0) as i32,
                (y * 2.0) as i32,
                4 - i / 25,
                4 - i / 25,
                if i < 14 { 0x6d4a35 } else { 0xc89058 },
            );
        }
        let hot = matches!(self.state, Cast::Reel { tense, .. } if tense > 72.0);
        for i in 0..=80 {
            let k = i as f32 / 80.0;
            c.fine(
                ((tip.0 as f32 + (hx - tip.0) as f32 * k) * 2.0) as i32,
                ((tip.1 as f32 + (hy - tip.1) as f32 * k) * 2.0) as i32,
                2,
                3,
                if hot && t / 6 % 2 == 0 { RED } else { 0xf4f0f8 },
            );
        }
        if !reeling {
            let dip = if matches!(self.state, Cast::Bite(..)) {
                5 + (t / 5) % 3
            } else {
                (t / 24) % 2
            };
            c.ellipse(HOOK_X as i32, 76 + dip, 3, 3, INK, 1.0);
            c.ellipse(HOOK_X as i32, 75 + dip, 2, 2, RED, 1.0);
            c.ellipse(HOOK_X as i32, 77 + dip, 2, 1, CREAM, 1.0);
            c.ellipse(hx, hy + 2, 9, 8, 0xffe08a, 0.22);
            c.ellipse(hx, hy + 2, 3, 3, INK, 1.0);
            c.ellipse(hx, hy + 2, 2, 2, 0xffd86a, 1.0);
        }
    }

    /// Where the hook is, or the fish on it.
    fn hook_at(&self, t: i32) -> (i32, i32) {
        match &self.state {
            Cast::Reel { far, beat, kind, .. } => {
                let (_, pull) = tug(*kind, *beat, self.vigour(*kind));
                let shake = if pull {
                    ((t as f32) * 0.8).sin() * 4.0
                } else {
                    ((t as f32) * 0.1).sin() * 2.0
                };
                ((HOOK_X + shake + far * 0.35) as i32, (84.0 + (self.hook - 84.0) * far / 100.0) as i32)
            }
            Cast::Card(..) | Cast::Meet(_) | Cast::Slip(_) => (HOOK_X as i32, 72),
            _ => (HOOK_X as i32, self.hook as i32),
        }
    }

    /// Every fish about, and the one on the hook.
    fn draw_shoal(&self, c: &mut Canvas, (hx, hy): (i32, i32), t: i32) {
        let w = &WATERS[self.place];
        for f in &self.shoal {
            if let Cast::Reel { kind, mm, .. } = self.state {
                if f.kind == kind && f.mm == mm {
                    continue;
                }
            }
            let deep = mix(w.sea[1], INK, 0.35);
            if f.kind == KIN {
                c.ellipse(f.x as i32, f.y as i32, 15, 10, 0xffe9a0, 0.22 + 0.08 * (t as f32 * 0.08).sin());
            }
            draw_fish(c, f.x as i32, f.y as i32, length(f), self.fish(f.kind), f.v < 0.0, t / 8, Some(deep));
        }
        if let Cast::Reel { kind, mm, .. } = self.state {
            if kind == KIN {
                c.ellipse(hx, hy + 4, 16, 12, 0xffe9a0, 0.4);
            }
            let l = length(&Swim { kind, mm, x: 0.0, y: 0.0, v: 0.0, heed: 0, shy: 0 });
            draw_fish(c, hx, hy + 4, l, self.fish(kind), true, t / 4, Some(mix(w.sea[1], INK, 0.45)));
        }
    }

    /// The bubble over a fish that is interested.
    fn draw_bite(&self, c: &mut Canvas, t: i32) {
        if let Cast::Nibble(..) | Cast::Bite(..) = self.state {
            let bite = matches!(self.state, Cast::Bite(..));
            c.panel(HOOK_X as i32 + 12, 78 - if bite { (t / 5) % 3 } else { 0 }, 22, 20);
            c.text_center(
                HOOK_X as i32 + 23,
                84 - if bite { (t / 5) % 3 } else { 0 },
                if bite { "!" } else { ".." },
                if bite { AMBER } else { CREAM },
            );
        }
    }

    /// The panel below: how the line holds, or what to do.
    fn draw_words(&self, c: &mut Canvas) {
        c.panel(2, 200, W - 4, 38);
    }

    /// What was caught.
    fn draw_card(&self, c: &mut Canvas, t: i32) {
        let w = &WATERS[self.place];
        match &self.state {
            Cast::Reel { far, tense, kind, beat, .. } => {
                let (warn, pull) = tug(*kind, *beat, self.vigour(*kind));
                c.text(12, 208, "Line", CREAM);
                c.bar(
                    52,
                    210,
                    96,
                    tense / 100.0,
                    if *tense > 72.0 {
                        RED
                    } else if *tense > 45.0 {
                        0xf2b63c
                    } else {
                        0x6fcf6a
                    },
                );
                c.text(162, 208, "Reeled in", CREAM);
                c.bar(222, 210, 82, 1.0 - far / 100.0, 0x7fc8f0);
                let (s, col) = if pull {
                    ("It's pulling! Let it run.", RED)
                } else if warn {
                    ("Easy... it's about to pull.", AMBER)
                } else if *tense > 72.0 {
                    ("Let go of A and rest the line.", AMBER)
                } else {
                    ("Hold A to reel.", CREAM)
                };
                c.text(12, 222, s, col);
            }
            st => {
                let (a, b) = match st {
                    Cast::Nibble(..) => ("Something is having a look.", "Wait for the tug..."),
                    Cast::Bite(..) => ("A bite!", "Press A!"),
                    Cast::Slip(_) => ("It slipped off, quite unharmed.", "Rest the line when it turns red."),
                    _ => ("Up and Down: move the hook near a fish.", "B: pack up"),
                };
                c.text(12, 207, a, if matches!(st, Cast::Bite(..)) { AMBER } else { CREAM });
                c.text(12, 222, b, if matches!(st, Cast::Bite(..)) { AMBER } else { DIM });
            }
        }
        match &self.state {
            Cast::Card(k, mm, new, s) => {
                let fish = self.fish(*k);
                c.panel(50, 70, 220, 122);
                c.rounded(110 * RES, 80 * RES, 100 * RES, 40 * RES, 10, mix(w.sea[0], w.sea[1], 0.5));
                draw_fish(c, 160, 100, 72, fish, false, t / 12, None);
                c.text_center(160, 126, fish.name, AMBER);
                c.text_center(160, 141, &format!("{}{}", size(*mm), if *new { "   New best!" } else { "" }), CREAM);
                c.text_center(160, 156, s, CREAM);
                c.text_center(160, 173, "A: cast again   B: home", DIM);
            }
            Cast::Meet(k) => {
                c.panel(50, 66, 220, 126);
                c.blit(&kin::art::finish(k.kind as usize, 60, k.gild), 130, 72 + (t / 20) % 2, false);
                c.text_center(160, 140, &format!("It's {}, a wild kin! Lv{}", k.name(), k.level), AMBER);
                c.text_center(160, 155, "It looks at your lantern.", CREAM);
                c.text_center(160, 172, "A: meet it   B: wave goodbye", DIM);
            }
            _ => {}
        }
    }
}

fn size(mm: i32) -> String {
    format!("{}.{} cm", mm / 10, mm % 10)
}

fn length(f: &Swim) -> i32 {
    if f.kind == KIN {
        26
    } else {
        (14.0 + (f.mm as f32).sqrt() * 0.75) as i32
    }
}

/// A fish `len` units long, centred. `flat` draws it as a plain shadow.
fn draw_fish(c: &mut Canvas, x: i32, y: i32, len: i32, f: &Catch, left: bool, wag: i32, flat: Option<u32>) {
    let l = len * RES;
    let thick = [0.17, 0.30, 0.10, 0.20][f.shape as usize] * l as f32;
    let (cx, cy) = (x * RES, y * RES);
    let sw = [0, 1, 0, -1][wag.rem_euclid(4) as usize] as f32 * 0.06 * l as f32;
    for pass in 0..2 {
        if pass == 0 && flat.is_some() {
            continue;
        }
        let o = if pass == 0 { 2 } else { 0 };
        for i in -o..l + o {
            let u = i as f32 / l as f32; // 0 at the nose, 1 at the tail
            let (half, off) = if u < 0.76 {
                let k = (u / 0.76).clamp(0.0, 1.0);
                (
                    (thick * (k.powf(0.55) * (1.0 - k).powf(0.7) * 1.75)).max(if u > 0.1 {
                        l as f32 * 0.025
                    } else {
                        0.5
                    }),
                    if f.shape == 2 { (u * 9.0 + wag as f32).sin() * thick * 0.35 } else { 0.0 },
                )
            } else {
                ((u - 0.74).min(0.24) * l as f32 * if f.shape == 2 { 0.4 } else { 0.85 }, sw * (u - 0.76) * 4.0)
            };
            // A back fin for all but the flat ones.
            let fin = if f.shape != 3 && (0.28..0.55).contains(&u) {
                (u - 0.28) * l as f32 * 0.3
            } else {
                0.0
            };
            let (h, up) = (half as i32 + o, (half + fin) as i32 + o);
            let px = if left { cx - l / 2 + i } else { cx + l / 2 - i };
            let top = cy + off as i32 - up;
            if pass == 0 {
                c.fine(px, top, 1, h + up + 1, INK);
                continue;
            }
            if let Some(col) = flat {
                c.fine(px, top, 1, h + up + 1, col);
                continue;
            }
            let base = if u > 0.76 || fin > 0.0 && f.shape == 1 && (i / 3) % 4 == 0 {
                ramp(f.col[0], 1)
            } else {
                f.col[0]
            };
            c.fine(px, top, 1, h + up + 1, base);
            if u < 0.76 {
                c.fine(px, cy + off as i32 + h / 4, 1, h - h / 4 + 1, f.col[1]);
                c.fine(px, cy + off as i32 - half as i32, 1, (half * 0.35) as i32, ramp(f.col[0], 3));
                if (i / (l / 9).max(1)) % 2 == 0 && u > 0.26 {
                    c.fine(px, cy + off as i32 - h / 2, 1, (h / 2).max(1), mix(f.col[0], INK, 0.18));
                }
            }
        }
    }
    let ex = if left { cx - l / 2 + l / 7 } else { cx + l / 2 - l / 7 };
    if flat.is_none() {
        c.rounded(ex - 3, cy - 5, 7, 7, 3, 0xffffff);
        c.fine(ex - 1, cy - 3, 3, 4, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::maps::MAPS;

    /// Kin on the line are ones that live nearby, at much the same level as in the grass there.
    #[test]
    fn hooked_kin_belong_there() {
        for w in WATERS {
            for k in w.kin {
                assert!(
                    MAPS.iter()
                        .any(|m| m.wild.iter().any(|q| q.0 == *k) && m.lvls.0 <= w.lvls.1 && m.lvls.1 + 2 >= w.lvls.0),
                    "{} in {}",
                    SPECIES[*k as usize].name,
                    w.name
                );
                assert!(SPECIES[*k as usize].types().contains(&Ty::Tide));
            }
        }
    }
}
