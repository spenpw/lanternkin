//! The Lily Dash: a kin races two others over ground that suits some feet better than others.
use super::*;

// ---------------------------------------------------------------------------- the Lily Dash
/// Ground: grass, water, reeds, stones, breeze, lamplight, shade.
#[rustfmt::skip]
pub const COURSES: [(&str, [&str; 3], i32); 3] = [
    ("Reed Cup", ["ggwwgrrglggssgbbgg", "ggglllggbbgddddggg", "ggssggbbggwwgrrllg"], 20),
    ("Lily Cup", ["ggwwgssddgbbgrrlgg", "gglgrrgbbwwgddgsgg", "ggbbdgllgssrrgwwgg"], 28),
    ("Moon Cup", ["gwwddbbgssllrrwwgg", "gssrrwwlgbbddssllg", "gbbllssrrwwgbbddrg"], 36),
];

const SEG: f32 = 116.0;

const GROUND: [(char, &str, u32); 7] = [
    ('g', "Grass", 0x7cba5c),
    ('w', "Water", 0x4a90c8),
    ('r', "Reeds", 0x3f8a56),
    ('s', "Stones", 0x9a8f98),
    ('b', "Breeze", 0xa8dcd8),
    ('l', "Lamplight", 0xf0c060),
    ('d', "Shade", 0x5a5088),
];

/// How quickly a kin crosses a kind of ground.
pub fn footing(ty: [Ty; 2], g: char) -> f32 {
    let own = |t: Ty| match t {
        Ty::Tide => 'w',
        Ty::Moss => 'r',
        Ty::Stone => 's',
        Ty::Gale => 'b',
        Ty::Ember | Ty::Spark | Ty::Glow => 'l',
        Ty::Gloom => 'd',
        Ty::Plain => 'g',
    };
    if own(ty[0]) == g || own(ty[1]) == g {
        if g == 'g' {
            1.15
        } else {
            1.24
        }
    } else if g == 'g' {
        1.0
    } else {
        0.74
    }
}

struct Runner {
    kind: usize,
    gild: bool,
    ty: [Ty; 2],
    pace: f32,
    push: f32,
    wind: f32,
    tank: f32,
    x: f32,
    lane: i32,
    y: f32,
    puff: i32,
    sprint: bool,
    seg: i32,
    wit: u32,
    done: i32,
}

/// Speed, sprint and breath from a kin's own stats, weighed against each other so any level can race.
pub fn gait(kin: &Kin) -> (f32, f32, f32) {
    let v = [kin.stat(0) as f32, kin.stat(1) as f32, kin.stat(2) as f32, kin.max_hp() as f32 * 0.6];
    let mean = v.iter().sum::<f32>() / 4.0;
    let q = |x: f32| (x / mean).clamp(0.6, 1.5) - 1.0;
    (1.16 * (1.0 + q(v[2]) * 0.12), 1.34 + q(v[0]) * 0.22, 72.0 * (1.0 + (q(v[1]) + q(v[3])) * 0.45))
}

impl Runner {
    fn new(kin: &Kin, lane: i32, wit: u32, scale: f32) -> Self {
        let (pace, push, wind) = gait(kin);
        Runner {
            kind: kin.kind as usize,
            gild: kin.gild,
            ty: kin.species().types(),
            pace: pace * scale,
            push,
            wind,
            tank: wind,
            x: 0.0,
            lane,
            y: lane as f32,
            puff: 0,
            sprint: false,
            seg: -1,
            wit,
            done: 0,
        }
    }

    fn on(&self, cup: usize) -> char {
        ground(cup, self.lane, self.x)
    }

    fn run(&mut self, cup: usize, t: i32) {
        self.y += (self.lane as f32 - self.y).clamp(-0.08, 0.08);
        if self.done > 0 {
            self.x += self.pace;
            return;
        }
        let foot = footing(self.ty, self.on(cup));
        self.puff = (self.puff - 1).max(0);
        let go = self.sprint && self.puff == 0 && self.tank > 0.0;
        if go {
            self.tank -= if foot > 1.05 {
                0.34
            } else if foot < 0.9 {
                0.85
            } else {
                0.5
            };
            if self.tank <= 0.0 {
                self.puff = 70;
            }
        } else {
            self.tank = (self.tank + 0.13).min(self.wind);
        }
        self.x += self.pace
            * foot
            * if go {
                self.push
            } else if self.puff > 0 {
                0.8
            } else {
                1.0
            };
        if self.x >= finish() {
            self.done = t;
        }
    }

    /// Rivals look one stretch ahead, and don't always choose well.
    fn think(&mut self, cup: usize, rng: &mut Rng) {
        let stretch = ((self.x + 34.0) / SEG) as i32;
        if stretch != self.seg {
            self.seg = stretch;
            if rng.pct(self.wit) {
                let ahead = stretch as f32 * SEG + 1.0;
                let likes =
                    |lane: i32| footing(self.ty, ground(cup, lane, ahead)) - (lane - self.lane).abs() as f32 * 0.01;
                self.lane = (0..3).max_by(|a, b| likes(*a).total_cmp(&likes(*b))).unwrap_or(1);
            }
        }
        let good = footing(self.ty, self.on(cup)) >= 1.0;
        self.sprint = good && if self.sprint { self.tank > 6.0 } else { self.tank > self.wind * 0.55 };
    }
}

pub(super) fn ground(cup: usize, lane: i32, x: f32) -> char {
    let row = COURSES[cup].1[lane.clamp(0, 2) as usize].as_bytes();
    row[((x / SEG).max(0.0) as usize).min(row.len() - 1)] as char
}

pub(super) fn finish() -> f32 {
    (COURSES[0].1[0].len() - 1) as f32 * SEG
}

/// Glow motes sit in the same places every time, so a course can be learned.
fn motes(cup: usize) -> impl Iterator<Item = (i32, f32)> {
    (1..8).map(move |i| ((i * (cup as i32 + 2) + cup as i32) % 3, (i as f32 * 2.0 + 0.55) * SEG))
}

pub(super) enum Heat {
    Pick,
    Count(i32),
    Run,
    Done(i32, bool, String),
}

pub(super) struct Race {
    kin: Vec<Kin>,
    gentle: bool,
    cursor: usize,
    cup: usize,
    pub(super) state: Heat,
    run: Vec<Runner>,
    eaten: u32,
    t: i32,
}

impl Race {
    pub(super) fn new(kin: Vec<Kin>, gentle: bool) -> Self {
        Race { kin, gentle, cursor: 0, cup: 0, state: Heat::Pick, run: vec![], eaten: 0, t: 0 }
    }

    fn start(&mut self, rng: &mut Rng) {
        let me = &self.kin[self.cursor];
        self.run = vec![Runner::new(me, 1, 0, 1.0)];
        let field: [&[u16]; 3] = [&[6, 10, 40, 59, 26], &[110, 22, 41, 60, 20, 68], &[149, 146, 60, 18, 31, 41]];
        let mut pool = field[self.cup].to_vec();
        for i in 0..3 {
            let kind = pool.remove(rng.below(pool.len() as u32) as usize);
            let scale = [0.94, 0.965, 0.935][self.cup]
                * if self.gentle { 0.95 } else { 1.0 }
                * (0.985 + rng.below(31) as f32 / 1000.0);
            self.run.push(Runner::new(&Kin::new(kind, me.level), i, [40, 55, 60][self.cup], scale));
        }
        (self.state, self.eaten, self.t) = (Heat::Count(150), 0, 0);
    }

    fn place(&self) -> usize {
        1 + self.run[1..]
            .iter()
            .filter(|o| {
                if self.run[0].done > 0 {
                    o.done > 0 && o.done < self.run[0].done
                } else {
                    o.x > self.run[0].x
                }
            })
            .count()
    }

    pub(super) fn tick(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        match &mut self.state {
            Heat::Pick => self.pick(pad, village, rng, synth),
            Heat::Count(left) => {
                *left -= 1;
                let left = *left;
                if left % 45 == 15 {
                    synth.sfx(if left < 20 { Sfx::Alert } else { Sfx::Blip });
                }
                self.change_lane(pad);
                for runner in &mut self.run {
                    runner.y += (runner.lane as f32 - runner.y).clamp(-0.08, 0.08);
                }
                if left <= 0 {
                    self.t = 0;
                    self.state = Heat::Run;
                }
            }
            Heat::Run => return self.race(pad, village, rng, synth),
            Heat::Done(..) => {
                for runner in &mut self.run {
                    runner.run(self.cup, self.t);
                }
                if pad.hit(Pad::A) {
                    synth.sfx(Sfx::Ok);
                    self.state = Heat::Pick;
                }
            }
        }
        vec![]
    }

    /// Choosing a runner, and a cup among those that are open.
    fn pick(&mut self, pad: &Pad, village: &Village, rng: &mut Rng, synth: &mut Synth) {
        let count = self.kin.len();
        let old = (self.cursor, self.cup);
        if pad.hit(Pad::DOWN) {
            self.cursor = (self.cursor + 1) % count;
        }
        if pad.hit(Pad::UP) {
            self.cursor = (self.cursor + count - 1) % count;
        }
        let open = (0..3).take_while(|cup| *cup == 0 || village.wins[cup - 1] > 0).count();
        if pad.hit(Pad::RIGHT) {
            if self.cup + 1 < open {
                self.cup += 1;
            } else {
                synth.sfx(Sfx::Bump);
            }
        }
        if pad.hit(Pad::LEFT) && self.cup > 0 {
            self.cup -= 1;
        }
        if old != (self.cursor, self.cup) {
            synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::A) {
            synth.sfx(Sfx::Ok);
            self.start(rng);
        }
    }

    /// Up and down for the player's runner. True if that made a difference.
    fn change_lane(&mut self, pad: &Pad) -> bool {
        let me = &mut self.run[0];
        let old = me.lane;
        if pad.hit(Pad::UP) {
            me.lane = (me.lane - 1).max(0);
        }
        if pad.hit(Pad::DOWN) {
            me.lane = (me.lane + 1).min(2);
        }
        me.lane != old
    }

    fn race(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        if self.change_lane(pad) {
            synth.sfx(Sfx::Blip);
        }
        let me = &mut self.run[0];
        me.sprint = pad.held(Pad::A);
        for (i, (lane, x)) in motes(self.cup).enumerate() {
            if self.eaten >> i & 1 == 0 && lane == me.lane && (x - me.x).abs() < 10.0 {
                self.eaten |= 1 << i;
                me.tank = (me.tank + 26.0).min(me.wind);
                synth.sfx(Sfx::Coin);
            }
        }
        let puffs = me.puff;
        for rival in &mut self.run[1..] {
            rival.think(self.cup, rng);
        }
        for runner in &mut self.run {
            runner.run(self.cup, self.t);
        }
        if self.run[0].puff > puffs {
            synth.sfx(Sfx::Puff);
        }
        if self.run[0].done > 0 {
            return self.finish(village, synth);
        }
        vec![]
    }

    /// The player's runner is home. The first race of the day is paid for.
    fn finish(&mut self, village: &mut Village, synth: &mut Synth) -> Vec<Gain> {
        let (place, cup) = (self.place(), self.cup);
        let record = village.laps[cup] == 0 || self.t < village.laps[cup];
        if record {
            village.laps[cup] = self.t;
        }
        let won = place == 1;
        if won {
            village.wins[cup] = (village.wins[cup] + 1).min(9999);
        }
        synth.sfx(if won { Sfx::Catch } else { Sfx::Level });
        let paid = village.claim(RACE);
        let coins = COURSES[cup].2 * [100, 60, 30, 15][place - 1] / 100;
        let mat = [2, 0, 3][cup];
        let mut gains = vec![];
        if paid {
            gains.push(Gain::Coins(coins));
            if won {
                gains.push(Gain::Mat(mat));
            }
        }
        gains.push(Gain::Save);
        self.state = Heat::Done(place as i32, record, purse(paid, coins, won.then(|| a(MATS[mat])).as_deref()));
        gains
    }

    pub(super) fn coach(&self) -> u16 {
        match self.state {
            Heat::Pick => {
                if self.t % 8 < 4 {
                    Pad::A
                } else {
                    0
                }
            }
            Heat::Done(..) => 0,
            _ => {
                let me = &self.run[0];
                let seg = ((me.x + 60.0) / SEG).floor() * SEG + 1.0;
                let score = |l: i32| {
                    footing(me.ty, ground(self.cup, l, seg)) + footing(me.ty, ground(self.cup, l, seg + SEG)) * 0.4
                        - (l - me.lane).abs() as f32 * 0.05
                };
                let to = (0..3).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(1);
                let steer = if self.t % 16 < 6 {
                    if to < me.lane {
                        Pad::UP
                    } else if to > me.lane {
                        Pad::DOWN
                    } else {
                        0
                    }
                } else {
                    0
                };
                let good = footing(me.ty, me.on(self.cup)) >= 1.0;
                steer
                    | if good && if me.sprint { me.tank > 16.0 } else { me.tank > me.wind * 0.5 } {
                        Pad::A
                    } else {
                        0
                    }
            }
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, village: &Village, t: i32) {
        if let Heat::Pick = self.state {
            return self.draw_pick(c, village, t);
        }
        let me = &self.run[0];
        let cam = me.x - 84.0;
        self.draw_shore(c, cam);
        self.draw_course(c, cam, t);
        self.draw_racers(c, cam, t);
        self.draw_places(c);
        self.draw_breath(c);
        if let Heat::Count(n) = self.state {
            c.text_big(160, 92, ["Go!", "1", "2", "3"][((n + 30) / 45).clamp(0, 3) as usize], 4, AMBER);
        }
        if let Heat::Done(place, new, line) = &self.state {
            self.draw_result(c, *place, *new, line);
        }
    }

    /// Lake and lanterns behind the course.
    fn draw_shore(&self, c: &mut Canvas, cam: f32) {
        for i in 0..8 {
            c.rect(0, i * 6, W, 6, mix(0x6a78b8, 0xf8c898, i as f32 / 8.0));
        }
        for i in 0..9 {
            let x = (i * 53 - (cam * 0.15) as i32).rem_euclid(420) - 50;
            c.ellipse(x, 50, 34, 11 + i * 5 % 8, if i % 2 == 0 { 0x3f7a68 } else { 0x4a8a70 }, 1.0);
        }
        c.rect(0, 46, W, 20, 0x4a8ab8);
        for i in 0..12 {
            let x = (i * 37 - (cam * 0.35) as i32).rem_euclid(380) - 30;
            c.fine(x * RES, (50 + i * 5 % 13) * RES, 26, 2, 0x9ad6ec);
        }
        c.rect(0, 64, W, 4, 0x5a9a58);
    }

    /// The three lanes, the finish arch and the motes nobody has eaten yet.
    fn draw_course(&self, c: &mut Canvas, cam: f32, t: i32) {
        for lane in 0..3 {
            for seg in (cam / SEG).floor() as i32..=((cam + 320.0) / SEG) as i32 {
                let (x, y) = ((seg as f32 * SEG - cam) as i32, 68 + lane * 43);
                stretch(c, x, y, SEG as i32 + 1, 43, ground(self.cup, lane, seg as f32 * SEG + 1.0), seg * 7 + lane, t);
            }
        }
        for l in 1..3 {
            for i in 0..12 {
                let x = (i * 32 - (cam as i32).rem_euclid(32)) * RES;
                c.fine(x, (67 + l * 43) * RES, 34, 4, 0xf4ecd0);
            }
        }
        // Finish arch.
        let fx = (finish() - cam) as i32;
        if (-20..340).contains(&fx) {
            for i in 0..22 {
                for k in 0..2 {
                    c.rect(fx + k * 6, 68 + i * 6, 6, 6, if (i + k) % 2 == 0 { 0xfdf3d8 } else { 0x3a2450 });
                }
            }
        }
        for (i, (lane, x)) in motes(self.cup).enumerate() {
            if self.eaten >> i & 1 == 1 {
                continue;
            }
            let (x, y) = ((x - cam) as i32, 68 + lane * 43 + 18 - (t / 12 + i as i32) % 3);
            if !(-10..330).contains(&x) {
                continue;
            }
            c.ellipse(x, y, 9, 9, 0xfff0a0, 0.35);
            c.ellipse(x, y, 4, 4, INK, 1.0);
            c.ellipse(x, y, 3, 3, 0xffe27a, 1.0);
            c.ellipse(x - 1, y - 1, 1, 1, 0xffffff, 1.0);
        }
    }

    /// Every racer, the furthest lane first.
    fn draw_racers(&self, c: &mut Canvas, cam: f32, t: i32) {
        let mut order: Vec<usize> = (0..self.run.len()).collect();
        order.sort_by(|a, b| {
            (self.run[*a].y + (*a == 0) as i32 as f32 * 0.05)
                .total_cmp(&(self.run[*b].y + (*b == 0) as i32 as f32 * 0.05))
        });
        for i in order {
            let k = &self.run[i];
            let x = (k.x - cam) as i32;
            if !(-30..340).contains(&x) {
                continue;
            }
            let y = 68 + (k.y * 43.0) as i32 + [22, 12, 18, 25][i];
            let hop = if matches!(self.state, Heat::Count(_)) {
                0
            } else {
                (((t + i as i32 * 7) as f32 * if k.sprint { 0.5 } else { 0.32 }).sin().abs() * 5.0) as i32
            };
            c.ellipse(x, y + 9, 10, 3, INK, 0.3);
            if i == 0 {
                c.ellipse(x, y + 9, 14, 5, 0xfff0a0, 0.35);
            }
            if k.sprint && k.puff == 0 && k.tank > 0.0 && k.done == 0 {
                for q in 0..3 {
                    c.fine((x - 20 - q * 7 - t % 5) * RES, (y - 6 + q * 6) * RES, 16, 2, 0xffffff);
                }
            }
            c.blit(&kin::art::finish(k.kind, 30, k.gild), x - 15, y - 20 - hop, false);
            if k.puff > 0 {
                c.text(x + 8, y - 28, "..", CREAM);
            }
            if i == 0 {
                for d in 0..4 {
                    c.fine(x * RES - 6 + d * 2, (y - 32) * RES + d * 2 + (t / 16 % 2) * 2, 12 - d * 4, 2, AMBER);
                }
            }
        }
    }

    /// Where everyone is, along the top, and the time.
    fn draw_places(&self, c: &mut Canvas) {
        let me = &self.run[0];
        c.panel(2, 2, W - 4, 22);
        c.text(12, 8, COURSES[self.cup].0, AMBER);
        c.rounded(76 * RES, 11 * RES, 172 * RES, 8, 4, 0x4a3f70);
        for (i, k) in self.run.iter().enumerate().rev() {
            let x = 78 + ((k.x / finish()).min(1.0) * 164.0) as i32;
            c.ellipse(x, 13, 4, 4, INK, 1.0);
            c.ellipse(x, 13, 3, 3, if i == 0 { AMBER } else { [0x8fb8ff, 0xf08fb0, 0x8fd488][i - 1] }, 1.0);
        }
        c.text_right(
            308,
            8,
            &secs(if me.done > 0 {
                me.done
            } else if matches!(self.state, Heat::Run) {
                self.t
            } else {
                0
            }),
            CREAM,
        );
    }

    /// The panel below: breath, and how the ground suits your kin.
    fn draw_breath(&self, c: &mut Canvas) {
        let me = &self.run[0];
        c.panel(2, 199, W - 4, 39);
        c.text(12, 206, "Breath", CREAM);
        c.bar(56, 208, 110, me.tank / me.wind, if me.puff > 0 { RED } else { 0x7fc8f0 });
        let g = me.on(self.cup);
        let foot = footing(me.ty, g);
        let name = GROUND.iter().find(|q| q.0 == g).map_or("", |q| q.1);
        c.text(
            180,
            206,
            &format!(
                "{name}: {}",
                if foot > 1.05 {
                    "at home"
                } else if foot < 0.9 {
                    "slow going"
                } else {
                    "fair going"
                }
            ),
            if foot > 1.05 {
                0x8fe08a
            } else if foot < 0.9 {
                0xf09a7a
            } else {
                CREAM
            },
        );
        c.text(
            12,
            221,
            if me.puff > 0 {
                "Out of breath!"
            } else {
                "Up, Down: change lane   Hold A: sprint"
            },
            DIM,
        );
    }

    /// The card at the end of a race.
    fn draw_result(&self, c: &mut Canvas, place: i32, new: bool, line: &str) {
        let me = &self.run[0];
        {
            c.panel(60, 74, 200, 108);
            c.text_big(
                160,
                84,
                ["1st!", "2nd", "3rd", "4th"][(place - 1).clamp(0, 3) as usize],
                3,
                if place == 1 { AMBER } else { CREAM },
            );
            c.text_center(
                160,
                124,
                &format!("{} seconds{}", secs(me.done), if new { "   New best!" } else { "" }),
                CREAM,
            );
            c.text_center(160, 140, line, CREAM);
            c.text_center(160, 161, "A: race again   B: home", DIM);
        }
    }

    fn draw_pick(&self, c: &mut Canvas, village: &Village, t: i32) {
        page(c, "The Lily Dash");
        c.text_right(308, 8, &format!("Paid today {}/{}", village.paid(RACE), PAID[RACE]), CREAM);
        c.panel(8, 24, 140, 172);
        c.text(18, 31, "Who will run?", AMBER);
        for (i, k) in self.kin.iter().enumerate() {
            let y = 44 + i as i32 * 25;
            if i == self.cursor {
                c.select(12, y, 132, 24);
            }
            c.blit(
                &kin::art::finish(k.kind as usize, 22, k.gild),
                16,
                y + 1 - if i == self.cursor { t / 12 % 2 } else { 0 },
                false,
            );
            c.text(42, y + 7, k.name(), CREAM);
        }
        c.panel(152, 24, 160, 92);
        let k = &self.kin[self.cursor];
        let (pace, push, wind) = gait(k);
        c.text(162, 31, "Runs on", DIM);
        draw_types(c, 304 - types_w(k.species()), 31, k.species());
        for (i, (n, f)) in [
            ("Pace", (pace / 1.16 - 0.94) / 0.12),
            ("Sprint", (push - 1.2) / 0.28),
            ("Breath", (wind - 30.0) / 84.0),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 46 + i as i32 * 14;
            c.text(162, y, n, CREAM);
            c.bar(208, y + 3, 92, f.clamp(0.06, 1.0), AMBER);
        }
        let at: Vec<&str> = GROUND.iter().filter(|g| footing(k.species().types(), g.0) > 1.05).map(|g| g.1).collect();
        c.text(162, 94, &format!("At home on: {}", at.join(", ").to_lowercase()), 0x8fe08a);
        c.panel(152, 120, 160, 76);
        let open = self.cup == 2 || village.wins[self.cup] > 0;
        c.text(162, 127, COURSES[self.cup].0, AMBER);
        c.text_right(
            302,
            127,
            &if village.laps[self.cup] > 0 {
                format!("Best {}", secs(village.laps[self.cup]))
            } else {
                "No time yet".into()
            },
            CREAM,
        );
        for (l, row) in COURSES[self.cup].1.iter().enumerate() {
            for (i, g) in row.chars().enumerate() {
                let (x, y) = (164 + i as i32 * 8, 143 + l as i32 * 11);
                c.rect(x, y, 8, 10, GROUND.iter().find(|q| q.0 == g).map_or(0, |q| q.2));
                if footing(k.species().types(), g) > 1.05 && g != 'g' {
                    c.fine(x * RES + 4, y * RES + 6, 8, 8, 0xffffff);
                }
            }
        }
        c.text(
            162,
            181,
            if self.cup == 2 && village.wins[2] > 0 {
                "All cups open"
            } else if open {
                "Left, Right: change cup"
            } else {
                "Win to open the next"
            },
            DIM,
        );
        c.text(12, 206, "White dots mark ground that suits your kin.", CREAM);
        c.text(12, 222, "Up, Down: choose   A: race   B: home", DIM);
    }
}

/// One stretch of ground in one lane.
#[allow(clippy::too_many_arguments)]
fn stretch(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, g: char, seed: i32, t: i32) {
    let col = GROUND.iter().find(|q| q.0 == g).map_or(0, |q| q.2);
    c.rect(x, y, w, h, col);
    c.rect(x, y, w, 2, mix(col, 0xffffff, 0.18));
    c.rect(x, y + h - 3, w, 3, mix(col, INK, 0.18));
    for i in 0..9 {
        let n = crate::world::tiles::hash(seed, i);
        let (px, py) = (x + 4 + (n % (w as u32 - 16)) as i32, y + 6 + (n >> 9) as i32 % (h - 14));
        match g {
            'w' => {
                let s = (t / 10 + i * 3) % 14;
                c.fine((px + s / 2) * RES, py * RES, 24, 2, 0xb0e0f4);
                if i % 4 == 0 {
                    c.ellipse(px, py + 2, 7, 3, 0x3f8a5a, 1.0);
                    c.ellipse(px - 1, py + 1, 5, 2, 0x5fb06a, 1.0);
                    if i == 4 {
                        c.ellipse(px, py - 1, 3, 2, 0xf6a5c0, 1.0);
                    }
                }
            }
            'r' => {
                for k in 0..3 {
                    let lean = ((t + i * 20) as f32 * 0.04).sin() * 2.0;
                    for q in 0..14 {
                        c.fine(
                            (px + k * 4) * RES + (lean * q as f32 / 10.0) as i32,
                            (py + 4) * RES - q * 2,
                            3,
                            2,
                            if q > 10 {
                                0x9a6440
                            } else if k == 1 {
                                0x7fc46a
                            } else {
                                0x2f6f48
                            },
                        );
                    }
                }
            }
            's' => {
                c.ellipse(px, py + 2, 7, 4, 0x5f5668, 1.0);
                c.ellipse(px, py, 6, 4, 0xb4aab4, 1.0);
                c.ellipse(px - 2, py - 1, 3, 1, 0xd8d0d8, 1.0);
            }
            'b' => {
                let s = (t * 3 + i * 40) % w;
                let bx = x + s;
                for q in 0..3 {
                    c.fine((bx + q * 5) * RES, (py + [0, -1, 0][q as usize]) * RES, 12, 2, 0xffffff);
                }
            }
            'l' => {
                if i < 4 {
                    c.ellipse(px, py + 2, 10, 6, 0xfff0a8, 0.4);
                    c.rect(px - 1, py - 4, 3, 8, 0x4a3f66);
                    c.ellipse(px, py - 6, 3, 4, 0xfffbe0, 1.0);
                }
            }
            'd' => {
                c.ellipse(px, py, 11, 5, 0x3a3468, 0.5);
                if i % 3 == 0 {
                    c.fine(px * RES, py * RES, 3, 3, 0xd8d0ff);
                }
            }
            _ => {
                for q in 0..3 {
                    c.fine((px + q * 2) * RES, py * RES - [4, 7, 4][q as usize], 2, [6, 9, 6][q as usize], 0x5a9a4c);
                }
                if i == 3 {
                    c.fine(px * RES, (py - 3) * RES, 5, 5, 0xfff2a0);
                }
            }
        }
    }
}
