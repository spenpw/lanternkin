//! Catching wishes: at a festival, small lights drift down out of the evening, and the player runs about underneath with
//! a basket. White wishes are worth one, golden ones three, and a puff of the Hush snuffs two of them out again.
use super::*;
use crate::world::tiles::hash;

/// Frames in a round, and how long before the end nothing new comes down.
const ROUND: i32 = 2100;
const LAST: i32 = 200;
/// Rounds that are paid for in one market day.
const PURSES: i32 = 3;
/// The most coins one round pays.
const MOST: i32 = 90;
/// What a really good round brings in: enough for the festival scarf.
pub const FINE_ROUND: i32 = 38;

/// Where the player runs, how fast, and where a light counts as caught.
const LEFT: f32 = 14.0;
const RIGHT: f32 = 306.0;
const SPEED: f32 = 2.5;
const BASKET: f32 = 178.0;
const REACH: f32 = 15.0;
const GROUND: f32 = 206.0;

/// What is remembered about it.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Record {
    pub best: i32,
    day: i32,
    paid: i32,
}

impl Village {
    pub(super) fn wishes_to_save(&self) -> String {
        match self.wishes {
            r if r == Record::default() => String::new(),
            r => format!("vwishes {} {} {}\n", r.best, r.day, r.paid),
        }
    }

    pub(super) fn wishes_load(&mut self, numbers: &[i32]) {
        if let [best, day, paid] = *numbers {
            self.wishes = Record { best: best.clamp(0, 999), day: day.max(0), paid: paid.clamp(0, PURSES) };
        }
    }

    fn wishes_paid(&self) -> i32 {
        if self.wishes.day == self.day() {
            self.wishes.paid
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Light {
    Wish,
    Gold,
    Puff,
}

struct Falling {
    light: Light,
    x: f32,
    y: f32,
    speed: f32,
    seed: i32,
}

impl Falling {
    /// Lights sway as they come down.
    fn at(&self) -> f32 {
        self.x + ((self.y * 0.045) + self.seed as f32).sin() * 9.0
    }
}

pub(super) enum Evening {
    Start,
    Catch,
    Card(bool, String),
}

pub(super) struct Wishes {
    pub(super) state: Evening,
    x: f32,
    facing_left: bool,
    walking: bool,
    lights: Vec<Falling>,
    /// Words that rise from where something was caught: where, how long ago, and how much it was worth.
    pops: Vec<(f32, i32, i32)>,
    caught: i32,
    t: i32,
    next: i32,
    gentle: bool,
}

impl Wishes {
    pub(super) fn new(gentle: bool) -> Wishes {
        Wishes {
            state: Evening::Start,
            x: 160.0,
            facing_left: false,
            walking: false,
            lights: vec![],
            pops: vec![],
            caught: 0,
            t: 0,
            next: 0,
            gentle,
        }
    }

    pub(super) fn tick(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        if !matches!(self.state, Evening::Catch) {
            if pad.hit(Pad::A) {
                synth.sfx(Sfx::Ok);
                *self = Wishes { state: Evening::Catch, x: self.x, next: 20, ..Wishes::new(self.gentle) };
            }
            return vec![];
        }
        self.run(pad);
        self.next -= 1;
        if self.next <= 0 && self.t < ROUND - LAST {
            self.let_go(rng);
        }
        self.fall(synth);
        if self.t >= ROUND {
            return self.finish(village, synth);
        }
        vec![]
    }

    fn run(&mut self, pad: &Pad) {
        let by = pad.held(Pad::RIGHT) as i32 - pad.held(Pad::LEFT) as i32;
        self.walking = by != 0;
        if by != 0 {
            self.facing_left = by < 0;
        }
        self.x = (self.x + by as f32 * SPEED).clamp(LEFT, RIGHT);
    }

    /// One more light starts on its way down. They come faster as the evening goes on.
    fn let_go(&mut self, rng: &mut Rng) {
        let late = self.t * 100 / ROUND;
        self.next = 34 - late / 7 + rng.below(10) as i32;
        let puffs = if self.gentle { 8 } else { 14 } + late as u32 / 10;
        let (light, speed) = match rng.below(100) {
            n if n < puffs => (Light::Puff, 0.9),
            n if n < puffs + 13 => (Light::Gold, 1.5),
            _ => (Light::Wish, 1.0),
        };
        let slower = if self.gentle { 0.8 } else { 1.0 };
        self.lights.push(Falling {
            light,
            x: 26.0 + rng.below(268) as f32,
            y: -8.0,
            speed: (speed + rng.below(30) as f32 / 100.0) * slower,
            seed: rng.below(628) as i32,
        });
    }

    fn fall(&mut self, synth: &mut Synth) {
        let x = self.x;
        let mut worth = 0;
        self.lights.retain_mut(|light| {
            light.y += light.speed;
            let near = (light.at() - x).abs() < REACH && (light.y - BASKET).abs() < 7.0;
            if near {
                worth += match light.light {
                    Light::Wish => 1,
                    Light::Gold => 3,
                    Light::Puff => -2,
                };
            }
            !near && light.y < GROUND
        });
        self.pops.retain_mut(|pop| {
            pop.1 += 1;
            pop.1 < 40
        });
        if worth != 0 {
            self.caught = (self.caught + worth).max(0);
            self.pops.push((x, 0, worth));
            synth.sfx(match worth {
                3.. => Sfx::Coin,
                1.. => Sfx::Flicker,
                _ => Sfx::Puff,
            });
        }
    }

    /// The evening is over: the wishes are counted and let go again, and the first rounds of the day are paid for.
    fn finish(&mut self, village: &mut Village, synth: &mut Synth) -> Vec<Gain> {
        let record = self.caught > village.wishes.best;
        let paid = village.wishes_paid() < PURSES;
        village.wishes = Record {
            best: village.wishes.best.max(self.caught),
            day: village.day(),
            paid: village.wishes_paid() + paid as i32,
        };
        let coins = (self.caught * 3 / 2).min(MOST);
        synth.sfx(if record { Sfx::Catch } else { Sfx::Coin });
        self.state = Evening::Card(record, purse(paid, coins, None));
        let mut gains = vec![Gain::Save];
        if paid {
            gains.insert(0, Gain::Coins(coins));
        }
        gains
    }

    /// Runs for the best light that can still be reached, and steps out from under a puff.
    pub(super) fn coach(&self) -> u16 {
        match self.state {
            Evening::Start => return if self.t % 60 < 4 { Pad::A } else { 0 },
            Evening::Card(..) => return 0,
            Evening::Catch => {}
        }
        let toward = |x: f32| match x - self.x {
            by if by > 5.0 => Pad::RIGHT,
            by if by < -5.0 => Pad::LEFT,
            _ => 0,
        };
        let falling = |puff: bool| self.lights.iter().filter(move |l| (l.light == Light::Puff) == puff && l.y < BASKET);
        if let Some(puff) = falling(true).find(|l| l.y > BASKET - 30.0 && (l.at() - self.x).abs() < REACH + 6.0) {
            return if puff.at() > self.x && self.x > LEFT + 20.0 { Pad::LEFT } else { Pad::RIGHT };
        }
        falling(false)
            .filter(|l| (l.at() - self.x).abs() / SPEED < (BASKET - l.y) / l.speed + 6.0)
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .map_or(0, |l| toward(l.at()))
    }

    pub(super) fn draw(&self, c: &mut Canvas, village: &Village, hero: &Sprite, t: i32) {
        draw_evening(c, t);
        for light in &self.lights {
            draw_light(c, light, t);
        }
        self.draw_runner(c, hero, t);
        for &(x, age, worth) in &self.pops {
            let words = if worth > 0 { format!("+{worth}") } else { worth.to_string() };
            let colour = if worth > 2 {
                AMBER
            } else if worth > 0 {
                CREAM
            } else {
                0xb8a8d8
            };
            c.text_center(x as i32, 152 - age / 2, &words, colour);
        }
        match &self.state {
            Evening::Catch => {
                c.text(10, 8, &format!("Wishes {}", self.caught), AMBER);
                c.bar(210, 11, 100, (ROUND - self.t) as f32 / ROUND as f32, AMBER);
            }
            Evening::Start => {
                c.panel(30, 56, 260, 104);
                c.text_center(160, 66, "Catching wishes", AMBER);
                c.text_center(160, 84, "Left and Right: run with the basket.", CREAM);
                c.text_center(160, 100, "Golden ones count three. Mind the grey puffs!", CREAM);
                let line = format!("Best {}   Paid today {}/{PURSES}", village.wishes.best, village.wishes_paid());
                c.text_center(160, 120, &line, AMBER);
                c.text_center(160, 140, "A: begin   B: back", DIM);
            }
            Evening::Card(record, purse) => {
                c.panel(40, 60, 240, 88);
                c.text_center(160, 72, &format!("{} wishes caught", self.caught), AMBER);
                let words = if *record {
                    "Your best evening yet!"
                } else {
                    "And all let go again, so they come true."
                };
                c.text_center(160, 90, words, CREAM);
                c.text_center(160, 106, purse, CREAM);
                c.text_center(160, 128, "A: once more   B: back", DIM);
            }
        }
    }

    fn draw_runner(&self, c: &mut Canvas, hero: &Sprite, t: i32) {
        let hop = if self.walking { (t / 5) % 2 } else { 0 };
        let (x, y) = (self.x as i32, GROUND as i32 - hop);
        c.ellipse(x, GROUND as i32 + 1, 9, 3, INK, 0.35);
        c.blit(hero, x - hero.w / (2 * RES), y - hero.h / RES + 1, self.facing_left);
        // The basket, held up high, glows with what is in it.
        let top = BASKET as i32 - hop;
        c.ellipse(x, top, 16, 9, 0xffe9a0, (self.caught as f32 / 80.0).min(0.4));
        c.rect(x - 12, top - 1, 24, 8, INK);
        c.rect(x - 11, top, 22, 6, 0xb0783c);
        for i in 0..5 {
            c.rect(x - 10 + i * 4 + 1, top + 1, 2, 2, 0xe0ac68);
            c.rect(x - 9 + i * 4 + 1, top + 4, 2, 1, 0x7a5030);
        }
        c.rect(x - 13, top - 2, 26, 2, 0xe8bc78);
    }
}

/// Dusk over the rooftops, with a string of lamps.
fn draw_evening(c: &mut Canvas, t: i32) {
    for y in 0..H {
        let k = y as f32 / 200.0;
        c.rect(0, y, W, 1, mix(0x1e1a48, 0xb8688a, (k * k).min(1.0)));
    }
    for i in 0..46 {
        let (x, y) = (hash(i, 3) as i32 % W, hash(i, 7) as i32 % 110);
        let (x, y) = (x.abs(), y.abs());
        if (t / 20 + i) % 9 != 0 {
            c.fine(x * 2, y * 2, 2, 2, mix(0x8a80b8, CREAM, (i % 4) as f32 / 4.0));
        }
    }
    for i in 0..9 {
        let (x, w, h) = (i * 38 - 6, 40, 26 + (hash(i, 11) % 22) as i32);
        let top = 200 - h;
        for row in 0..16 {
            c.rect(x + 16 - row * 5 / 4, top - 16 + row, 8 + row * 5 / 2, 1, 0x2c2350);
        }
        c.rect(x, top, w, h, 0x342a5c);
        for (k, dx) in [8, 23].into_iter().enumerate() {
            if !hash(i, k as i32).is_multiple_of(3) {
                c.rect(x + dx, top + 8, 6, 7, 0xffd27a);
                c.rect(x + dx + 3, top + 8, 1, 7, 0xb07a4a);
            }
        }
    }
    c.rect(0, 200, W, 40, 0x2f4a48);
    c.rect(0, 200, W, 2, 0x5a8a68);
    for i in 0..60 {
        let (x, y) = ((hash(i, 21) % 320) as i32, 204 + (hash(i, 22) % 34) as i32);
        c.rect(x, y, 1, 2, 0x4a7058);
    }
    for i in 0..=W {
        let sag = ((i % 80) * (80 - i % 80)) / 130;
        c.rect(i, 28 + sag, 1, 1, INK);
        if i % 20 == 10 {
            let glow = 0.22 + 0.06 * ((t + i * 5) as f32 * 0.06).sin();
            let colour = [0xffd070, 0xf09090, 0x90d0e0, 0xb0e090][(i / 20) as usize % 4];
            c.ellipse(i, 33 + sag, 9, 9, colour, glow);
            c.ellipse(i, 33 + sag, 3, 4, colour, 1.0);
        }
    }
}

fn draw_light(c: &mut Canvas, light: &Falling, t: i32) {
    let (x, y) = (light.at() as i32, light.y as i32);
    let throb = ((t + light.seed) as f32 * 0.12).sin();
    match light.light {
        Light::Puff => {
            for (dx, dy, r) in [(-4, 1, 5), (4, 1, 5), (0, -2, 6), (0, 3, 5)] {
                c.ellipse(x + dx, y + dy, r + 1, r, 0x3a3358, 0.8);
            }
            for (dx, dy, r) in [(-4, 0, 4), (4, 0, 4), (0, -3, 5)] {
                c.ellipse(x + dx, y + dy, r, r - 1, 0x8d86a8, 0.9);
            }
        }
        kind => {
            let (colour, r) = if kind == Light::Gold { (0xffc840, 5) } else { (0xe8f4ff, 4) };
            c.ellipse(x, y, r * 3, r * 3, colour, 0.16 + 0.05 * throb);
            c.ellipse(x, y, r * 2, r * 2, colour, 0.22);
            c.ellipse(x, y, r, r, colour, 1.0);
            c.ellipse(x - 1, y - 1, r / 2, r / 2, 0xffffff, 1.0);
            if kind == Light::Gold {
                c.rect(x - 9, y, 4, 1, colour);
                c.rect(x + 6, y, 4, 1, colour);
                c.rect(x, y - 9, 1, 4, colour);
                c.rect(x, y + 6, 1, 4, colour);
            }
        }
    }
}
