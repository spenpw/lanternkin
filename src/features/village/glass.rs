//! Glassblowing: turn and blow a lantern into the shape that was ordered.
use super::*;

// ---------------------------------------------------------------------------- glassblowing
/// Lanterns to order: how wide the shoulder, middle and foot should be.
pub const SHAPES: [(&str, [f32; 3]); 9] = [
    ("Pear", [16., 26., 38.]),
    ("Acorn", [36., 30., 16.]),
    ("Bell", [20., 26., 40.]),
    ("Moon", [27., 40., 27.]),
    ("Hourglass", [34., 16., 34.]),
    ("Barrel", [31., 36., 31.]),
    ("Tulip", [38., 24., 22.]),
    ("Beehive", [22., 34., 38.]),
    ("Gourd", [22., 15., 40.]),
];

const TINTS: [(&str, u32); 5] =
    [("sea", 0x6fc4d8), ("rose", 0xe88aa8), ("leaf", 0x8fd078), ("plum", 0xa888d8), ("honey", 0xf0c050)];
pub(super) const START: f32 = 9.0;
pub(super) enum Blow {
    Bench,
    Work,
    Show(i32),
    Card(bool, String),
}

pub(super) struct Glass {
    pub(super) state: Blow,
    jobs: Vec<(usize, usize)>,
    marks: Vec<i32>,
    part: usize,
    r: [f32; 3],
    v: [f32; 3],
    heat: f32,
    fire: bool,
    puff: bool,
    t: i32,
}

/// A single lantern's marks out of 100. Within a hair of the line counts as on it.
pub fn marks(r: &[f32; 3], want: &[f32; 3]) -> i32 {
    (100.0 - r.iter().zip(want).map(|(a, b)| ((a - b).abs() - 0.8).max(0.0) * 3.2).sum::<f32>()).clamp(0.0, 100.0)
        as i32
}

impl Glass {
    pub(super) fn new() -> Self {
        Glass {
            state: Blow::Bench,
            jobs: vec![],
            marks: vec![],
            part: 0,
            r: [START; 3],
            v: [0.0; 3],
            heat: 60.0,
            fire: false,
            puff: false,
            t: 0,
        }
    }

    pub(super) fn tick(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        match &mut self.state {
            Blow::Bench | Blow::Card(..) => {
                if pad.hit(Pad::A) {
                    self.take_orders(rng);
                    synth.sfx(Sfx::Ok);
                }
            }
            Blow::Work => self.work(pad, synth),
            Blow::Show(left) => {
                *left -= 1;
                if *left > 0 && !(pad.hit(Pad::A) && *left < 90) {
                    return vec![];
                }
                if self.marks.len() < 3 {
                    self.fresh();
                } else {
                    return self.hand_over(village, synth);
                }
            }
        }
        vec![]
    }

    /// Three shapes to make, all different, each in some tint.
    fn take_orders(&mut self, rng: &mut Rng) {
        let mut pool: Vec<usize> = (0..SHAPES.len()).collect();
        let mut order = |_| {
            let shape = pool.remove(rng.below(pool.len() as u32) as usize);
            (shape, rng.below(TINTS.len() as u32) as usize)
        };
        self.jobs = (0..3).map(&mut order).collect();
        self.marks.clear();
        self.fresh();
    }

    /// Up and down choose a part, left heats the glass, and A blows into it. On the fourth row A finishes it.
    fn work(&mut self, pad: &Pad, synth: &mut Synth) {
        if pad.hit(Pad::DOWN) {
            self.part = (self.part + 1) % 4;
            synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::UP) {
            self.part = (self.part + 3) % 4;
            synth.sfx(Sfx::Blip);
        }
        self.fire = pad.held(Pad::LEFT);
        self.heat = (self.heat + if self.fire { 0.8 } else { -0.07 }).clamp(0.0, 100.0);
        if self.fire && self.t % 20 == 0 {
            synth.sfx(Sfx::Flicker);
        }
        self.puff = pad.held(Pad::A) && !self.fire && self.part < 3 && self.heat > 15.0;
        if self.puff {
            self.v[self.part] += 0.0145 * self.heat / 100.0;
            if self.t % 14 == 0 {
                synth.sfx(Sfx::Puff);
            }
        }
        // Soft glass goes on swelling a little after you stop.
        for (radius, swelling) in self.r.iter_mut().zip(&mut self.v) {
            *swelling *= 0.95;
            if self.heat <= 15.0 {
                *swelling = 0.0;
            }
            *radius = (*radius + *swelling).min(46.0);
        }
        if self.part == 3 && pad.hit(Pad::A) {
            let (shape, _) = self.jobs[self.marks.len()];
            let mark = marks(&self.r, &SHAPES[shape].1);
            self.marks.push(mark);
            synth.sfx(if mark >= 90 { Sfx::Catch } else { Sfx::Level });
            self.state = Blow::Show(120);
        }
    }

    /// All three are done. The first set of the day is paid for, and the first good one ever earns a lantern.
    fn hand_over(&mut self, village: &mut Village, synth: &mut Synth) -> Vec<Gain> {
        let total: i32 = self.marks.iter().sum();
        let record = total > village.glass;
        village.glass = village.glass.max(total);
        let first = village.paid(GLASS) == 0;
        let paid = village.claim(GLASS);
        let coins = total / 12;
        let extra = match total {
            270.. if first => Some(BRIGHT),
            180.. if first => Some(LANTERN),
            _ => None,
        };
        let mut gains = vec![];
        if paid {
            gains.push(Gain::Coins(coins));
        }
        gains.extend(extra.map(Gain::Item));
        gains.push(Gain::Save);
        synth.sfx(if record { Sfx::Catch } else { Sfx::Coin });
        self.state = Blow::Card(record, purse(paid, coins, extra.map(|item| a(ITEMS[item].name)).as_deref()));
        gains
    }

    fn fresh(&mut self) {
        (self.state, self.part, self.r, self.v, self.heat, self.fire, self.puff) =
            (Blow::Work, 0, [START; 3], [0.0; 3], 60.0, false, false);
    }

    pub(super) fn coach(&self) -> u16 {
        let tap = |b: u16| if self.t % 60 < 4 { b } else { 0 };
        match self.state {
            Blow::Work => {
                let want = SHAPES[self.jobs[self.marks.len()].0].1;
                if self.part == 3 {
                    return tap(Pad::A);
                }
                if self.heat < 34.0 || self.fire && self.heat < 60.0 {
                    return Pad::LEFT;
                }
                let gap = want[self.part] - self.r[self.part] - self.v[self.part] * 19.0;
                // Long breaths for the bulk of it, then short ones.
                if gap < 0.7 {
                    tap(Pad::DOWN)
                } else if gap > 8.0 || self.t % 60 < 8 {
                    Pad::A
                } else {
                    0
                }
            }
            Blow::Card(..) => 0,
            _ => tap(Pad::A),
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, village: &Village, t: i32) {
        self.draw_workshop(c, t);
        c.panel(2, 164, W - 4, 74);
        if let Blow::Bench | Blow::Card(..) = self.state {
            self.draw_offer(c, village);
            return;
        }
        let show = matches!(self.state, Blow::Show(_));
        let job = self.jobs[if show { self.marks.len() - 1 } else { self.marks.len() }];
        let (shape, tint) = (&SHAPES[job.0], TINTS[job.1]);
        let (gx, gy) = if self.fire { (62, 62) } else { (186, 50) };
        if show {
            for r in [60, 44] {
                c.ellipse(gx, gy + 48, r, r, mix(tint.1, 0xfff0a0, 0.5), 0.2);
            }
        }
        if !self.fire {
            c.rect(gx - 2, 22, 4, 30, INK);
            c.rect(gx - 1, 20, 2, 32, 0xb8b0c0);
        }
        vessel(c, gx, gy, 96, 1.0, &self.r, tint.1, if show { 0.0 } else { self.heat / 100.0 }, show);
        if !show && !self.fire {
            self.draw_order(c, gx, gy);
        }
        if show {
            self.draw_mark(c);
        }
        self.draw_words(c, show, shape.0, tint.0);
    }

    /// Workshop wall, shelf, kiln and bench.
    fn draw_workshop(&self, c: &mut Canvas, t: i32) {
        c.clear(0x4a3444);
        for r in 0..10 {
            for i in 0..9 {
                let x = i * 40 - (r % 2) * 20;
                c.rect(x + 1, r * 16 + 1, 38, 14, if (i * 3 + r * 5) % 4 == 0 { 0x6a4a50 } else { 0x5f424a });
            }
        }
        c.rect(0, 160, W, 80, 0x3a2a38);
        c.rect(196, 40, 116, 5, 0x9a6a48);
        c.rect(196, 40, 116, 1, 0xc89468);
        for (i, m) in self.marks.iter().enumerate() {
            let (shape, tint) = self.jobs[i];
            vessel(
                c,
                216 + i as i32 * 36,
                9,
                30,
                0.36,
                &SHAPES[shape].1.map(|r| r * if *m > 80 { 1.0 } else { 0.9 }),
                TINTS[tint].1,
                0.0,
                true,
            );
        }
        let glow = ((t as f32 * 0.11).sin() * 4.0) as i32;
        c.ellipse(52, 116, 62 + glow / 2, 62 + glow / 2, 0xff9a40, 0.12);
        c.ellipse(50, 112, 48, 54, INK, 1.0);
        c.ellipse(50, 112, 46, 52, 0x8f6058, 1.0);
        c.rect(2, 112, 96, 52, INK);
        c.rect(4, 112, 92, 52, 0x8f6058);
        for r in 0..6 {
            for i in 0..5 {
                c.rect(6 + i * 19 - (r % 2) * 4, 114 + r * 8, 16, 1, 0x6a4448);
            }
        }
        c.ellipse(50, 122, 32, 32, INK, 1.0);
        c.ellipse(50, 122, 29, 29, 0x7a2a20, 1.0);
        c.rect(21, 122, 58, 28, 0x7a2a20);
        for i in 0..19 {
            let h = 14 + (crate::world::tiles::hash(i, t / 6) % 22) as i32 + if self.fire { 8 } else { 0 };
            c.rect(22 + i * 3, 150 - h, 3, h, 0xf0703a);
            c.rect(22 + i * 3, 150 - h * 2 / 3, 3, h * 2 / 3, 0xffb040);
            c.rect(22 + i * 3, 150 - h / 3, 3, h / 3, 0xfff0a0);
        }
        c.rect(110, 150, 206, 12, 0x5f4030);
        c.rect(110, 150, 206, 10, 0xb0825a);
        c.rect(110, 150, 206, 2, 0xd8ae80);
    }

    /// Before and after a batch: what there is to do, and how it went.
    fn draw_offer(&self, c: &mut Canvas, village: &Village) {
        c.text(
            14,
            172,
            if let Blow::Card(..) = self.state {
                "The lanterns cool on the shelf."
            } else {
                "Three lanterns to order. No hurry at all."
            },
            CREAM,
        );
        c.text(14, 188, "Hot glass swells fast, cooler glass slowly.", CREAM);
        c.text(
            14,
            204,
            &format!("Best batch {}/300   Paid today {}/{}", village.glass, village.paid(GLASS), PAID[GLASS]),
            AMBER,
        );
        c.text(14, 220, "A: light the furnace   B: home", DIM);
        if let Blow::Card(new, s) = &self.state {
            c.panel(56, 60, 208, 84);
            c.text_center(160, 70, &format!("{} out of 300", self.marks.iter().sum::<i32>()), AMBER);
            c.text_center(
                160,
                88,
                &format!(
                    "{}, {} and {}{}",
                    self.marks[0],
                    self.marks[1],
                    self.marks[2],
                    if *new { "   New best!" } else { "" }
                ),
                CREAM,
            );
            c.text_center(160, 104, s, CREAM);
            c.text_center(160, 124, "A: another batch   B: home", DIM);
        }
    }

    /// The order, as a dotted line, and the three parts to blow.
    fn draw_order(&self, c: &mut Canvas, gx: i32, gy: i32) {
        let shape = &SHAPES[self.jobs[self.marks.len()].0];
        for y in (0..192).step_by(6) {
            let r = (profile(&shape.1, y as f32 / 192.0) * 2.0) as i32;
            for x in [gx * RES - r - 1, gx * RES + r - 1] {
                c.fine(x - 1, gy * RES + y - 1, 5, 5, INK);
                c.fine(x, gy * RES + y, 3, 3, 0xffffff);
            }
        }
        for i in 0..3 {
            let y = gy + 18 + i as i32 * 28;
            if i == self.part {
                c.select(244, y - 3, 68, 16);
                for d in 0..5 {
                    c.fine(238 * RES - d * 2, (y + 4) * RES - 4 + d, 2, 9 - d * 2, AMBER);
                }
            }
            c.text(250, y, ["Shoulder", "Middle", "Foot"][i], if i == self.part { AMBER } else { DIM });
        }
        if self.part == 3 {
            c.select(244, 136, 68, 16);
        }
        c.text(250, 139, "Finish", if self.part == 3 { AMBER } else { DIM });
    }

    /// What the finished lantern is worth.
    fn draw_mark(&self, c: &mut Canvas) {
        let m = self.marks[self.marks.len() - 1];
        c.text_center(
            275,
            72,
            if m >= 95 {
                "Perfect!"
            } else if m >= 85 {
                "Lovely!"
            } else if m >= 65 {
                "Handsome."
            } else {
                "A bit wonky."
            },
            AMBER,
        );
        c.text_big(275, 90, &m.to_string(), 3, CREAM);
    }

    /// The panel below: what is being made, how hot it is and what to do.
    fn draw_words(&self, c: &mut Canvas, show: bool, shape: &str, tint: &str) {
        c.text(
            14,
            172,
            &format!(
                "Lantern {} of 3: {} in {} glass",
                if show { self.marks.len() } else { self.marks.len() + 1 },
                shape,
                tint
            ),
            AMBER,
        );
        c.text(14, 189, "Heat", CREAM);
        c.bar(50, 191, 120, self.heat / 100.0, mix(0xc04a50, 0xffd860, self.heat / 100.0));
        c.text(
            184,
            189,
            if self.heat <= 15.0 {
                "Too cool to blow"
            } else if self.heat > 70.0 {
                "Very soft"
            } else if self.heat > 35.0 {
                "Soft"
            } else {
                "Stiff"
            },
            if self.heat <= 15.0 { 0x8fb8ff } else { CREAM },
        );
        c.text(
            14,
            205,
            if show {
                "Lit and ready."
            } else if self.part == 3 {
                "A: finish this lantern"
            } else {
                "Hold A: blow   Hold Left: into the fire"
            },
            CREAM,
        );
        c.text(14, 220, if show { "" } else { "Up, Down: choose a part   B: pack up" }, DIM);
    }
}

/// Radius of a vessel at height `u` (0 neck, 1 base), smooth through its three parts.
fn profile(r: &[f32; 3], u: f32) -> f32 {
    let k = [(0.0, 7.0), (0.22, r[0]), (0.52, r[1]), (0.82, r[2]), (1.0, r[2] * 0.55 + 2.0)];
    let i = (0..3).find(|&i| u < k[i + 1].0).unwrap_or(3);
    let f = ((u - k[i].0) / (k[i + 1].0 - k[i].0)).clamp(0.0, 1.0);
    k[i].1 + (k[i + 1].1 - k[i].1) * f * f * (3.0 - 2.0 * f)
}

#[allow(clippy::too_many_arguments)]
fn vessel(c: &mut Canvas, x: i32, y: i32, h: i32, scale: f32, r: &[f32; 3], tint: u32, heat: f32, lit: bool) {
    let hot = mix(0xe8583a, 0xffd070, (heat * 1.3 - 0.3).clamp(0.0, 1.0));
    let col = mix(tint, hot, (heat * 1.8).min(0.92));
    let ph = h * RES;
    for i in 0..ph {
        let u = i as f32 / ph as f32;
        let w = (profile(r, u) * 2.0 * scale) as i32;
        let (px, py) = (x * RES, y * RES + i);
        c.fine(px - w - 2, py, w * 2 + 4, 1, INK);
        if i == 0 || i >= ph - 2 {
            continue;
        }
        c.fine(px - w, py, w * 2, 1, ramp(col, 1));
        c.fine(px - w + w / 8, py, w * 3 / 2, 1, col);
        c.fine(px - w * 3 / 4, py, w / 3, 1, ramp(col, 3));
        if (0.12..0.5).contains(&u) {
            c.fine(px - w * 3 / 4, py, (w / 9).max(1), 1, 0xffffff);
        }
        if lit {
            let f = ((u - 0.62) * 3.2).abs();
            if f < 1.0 {
                let q = (w as f32 * 0.42 * (1.0 - f)) as i32;
                c.fine(px - q, py, q * 2, 1, 0xffe890);
                c.fine(px - q / 2, py, q, 1, 0xfffbe8);
            }
        }
    }
    c.fine(x * RES - (18.0 * scale) as i32, y * RES - 3, (36.0 * scale) as i32, 6, INK);
    c.fine(
        x * RES - (16.0 * scale) as i32,
        y * RES - 2,
        (32.0 * scale) as i32,
        3,
        if lit { 0xc89c5a } else { ramp(col, 3) },
    );
}
