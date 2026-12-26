//! A walk among the glades by the light of one candle, and the book of everyone met there.
use super::*;
use crate::game::WAYS;

// ---------------------------------------------------------------------------- the visit
pub enum Stage {
    Walk,
    Meet(Box<Meeting>),
    /// Won over: which kin, and whether it is the first of its kind.
    Friend(usize, bool),
}

pub enum Gain {
    Save,
    Friend(Kin),
    Home(Out),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out {
    Burnt,
    Early,
}

/// Somebody standing about in a glade.
pub struct Stay {
    pub who: usize,
    pub x: i32,
    pub y: i32,
    pub alarm: i32,
    pub calm: bool,
    pub flee: i32,
}

pub struct Visit {
    pub lit: Lit,
    pub awake: [usize; 3],
    no: i32,
    seed: i32,
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    pub from: (i32, i32),
    pub stride: i32,
    pub steps: i32,
    pub shaded: bool,
    /// The last kin won over went to the lodge, because the team was full.
    pub full: bool,
    pub stay: Vec<Stay>,
    pub stage: Stage,
    /// A line at the foot of the screen, for this many frames more.
    pub note: (i32, String),
    pub pause: Option<usize>,
    /// Curtain between scenes: runs from 0 to 24, and the change happens in the middle. Below 0 it waits.
    pub veil: Option<(i32, Next)>,
    /// Show words as well as moods: until three kin have been won over, or on the gentle setting.
    pub teach: bool,
    difficulty: u8,
    hush: i32,
    pub t: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Next {
    Glade(usize),
    Meet(usize),
    Back(End),
    Friend(usize, bool),
    Walk,
}

impl Visit {
    pub fn new(wood: &Wood, level: u8) -> Visit {
        let lit = wood.lit.unwrap_or(Lit { wax: WAX, at: STUMP, gone: 0, picked: 0, food: [1; 3], won: 0 });
        let mut v = Visit {
            lit,
            awake: wood.tonight(),
            no: wood.visits,
            seed: wood.seed,
            x: 0,
            y: 0,
            dir: UP,
            from: (0, 0),
            stride: 0,
            steps: 0,
            shaded: false,
            full: false,
            stay: vec![],
            stage: Stage::Walk,
            note: (0, String::new()),
            pause: None,
            veil: None,
            teach: level == 0 || wood.won.count_ones() < 3,
            difficulty: level,
            hush: 10,
            t: 0,
        };
        if v.lit.at < STUMP && !v.awake.contains(&v.lit.at) {
            v.lit.at = STUMP;
        }
        v.enter(v.lit.at, None);
        v
    }

    pub fn map(&self) -> &'static Map {
        ground(self.lit.at)
    }

    pub fn busy(&self) -> bool {
        self.veil.is_some() || self.hush > 0
    }

    /// Which screen is up, for tests and pictures.
    pub fn debug(&self) -> &'static str {
        if self.pause.is_some() {
            return "pause";
        }
        match &self.stage {
            Stage::Walk => "walk",
            Stage::Meet(_) => "meet",
            Stage::Friend(..) => "friend",
        }
    }

    /// The same kin with the same nature, however often the save is loaded.
    fn dice(&self, who: usize) -> Rng {
        let mut r = Rng((self.seed as u64 + 3).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (self.no as u64) << 17
            ^ (who as u64 + 1) << 41
            | 1);
        for _ in 0..4 {
            r.next();
        }
        r
    }

    pub fn kin(&self, who: usize) -> Kin {
        let mut r = self.dice(who);
        let l = LVLS.0 + r.below((LVLS.1 - LVLS.0 + 1) as u32) as u8;
        Kin::wild(SHY[who].kind as _, l, &mut r)
    }

    fn enter(&mut self, at: usize, from: Option<usize>) {
        self.lit.at = at;
        let m = self.map();
        // Back at the stump you come out of the path you went in by.
        let (x, y, d) = match from {
            Some(g) if at == STUMP => {
                let (x, y) = m.find(MOUTHS[g]).unwrap();
                let d = if y < 2 {
                    DOWN
                } else if x == 0 {
                    RIGHT
                } else {
                    LEFT
                };
                (x + delta(d).0, y + delta(d).1, d)
            }
            _ => {
                let (x, y) = m.find('E').unwrap();
                (x, y - 3, UP)
            }
        };
        (self.x, self.y, self.dir, self.from, self.stride) = (x, y, d, (x, y), 0);
        self.stay = if at == STUMP {
            vec![]
        } else {
            ['A', 'B']
                .into_iter()
                .enumerate()
                .filter(|(i, _)| self.lit.gone >> (at * 2 + i) & 1 == 0)
                .map(|(i, c)| {
                    let (x, y) = m.find(c).unwrap();
                    Stay { who: at * 2 + i, x, y, alarm: 0, calm: false, flee: 0 }
                })
                .collect()
        };
        if at == STUMP {
            if from.is_none() {
                self.say("Three paths are lit. The other glades are asleep.", 200);
            }
        } else {
            self.say(
                &format!(
                    "{}. {}",
                    GLADES[at],
                    match self.stay.len() {
                        0 => "Nobody is about any more.",
                        1 => "Somebody is still here.",
                        _ => "Somebody is here. Two of them.",
                    }
                ),
                170,
            );
        }
    }

    pub fn say(&mut self, s: &str, t: i32) {
        self.note = (t, s.into());
    }

    /// Food still to be picked at a marker: which kind, if any.
    pub fn bush(&self, c: char) -> Option<(usize, bool)> {
        let i = match c {
            '1' => 0,
            '2' => 1,
            _ => return None,
        };
        if self.lit.at == STUMP {
            return None;
        }
        Some((SHY[self.lit.at * 2 + i].food, self.lit.picked >> (self.lit.at * 2 + i) & 1 == 0))
    }

    pub fn mouth(&self, c: char) -> Option<(usize, bool)> {
        if self.lit.at != STUMP {
            return None;
        }
        MOUTHS.iter().position(|m| *m == c).map(|g| (g, self.awake.contains(&g)))
    }

    pub fn blocked(&self, x: i32, y: i32) -> bool {
        let m = self.map();
        let c = m.raw(x, y);
        solid(m.tile(x, y))
            || "12SOM".contains(c)
            || self.stay.iter().any(|k| k.flee == 0 && (k.x, k.y) == (x, y))
            || self.mouth(c).is_some_and(|g| !g.1)
    }

    /// How far the flame lights the glade, in logical pixels.
    pub fn glow(&self) -> f32 {
        if self.shaded {
            30.0
        } else {
            66.0 + 26.0 * (self.lit.wax as f32 / 2400.0).min(1.0)
        }
    }

    pub fn tick(&mut self, pad: &Pad, wood: &mut Wood, synth: &mut Synth) -> Vec<Gain> {
        let out = self.frame(pad, wood, synth);
        // The save always knows how much candle is left.
        wood.lit = if out.iter().any(|g| matches!(g, Gain::Home(_))) {
            None
        } else {
            Some(self.lit)
        };
        out
    }

    fn frame(&mut self, pad: &Pad, wood: &mut Wood, synth: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        self.note.0 = (self.note.0 - 1).max(0);
        if let Some((frame, next)) = self.veil {
            self.veil = if frame < 24 { Some((frame + 1, next)) } else { None };
            return if frame == 12 { self.change(next, wood) } else { vec![] };
        }
        if self.hush > 0 {
            self.hush -= 1;
            return vec![];
        }
        if self.pause.is_some() {
            return self.pause_keys(pad, synth);
        }
        if let Stage::Friend(..) = self.stage {
            if pad.hit(Pad::A | Pad::B | Pad::START) {
                synth.sfx(Sfx::Ok);
                self.veil = Some((0, Next::Walk));
            }
            return vec![];
        }
        if pad.hit(Pad::START | Pad::SELECT) {
            self.pause = Some(0);
            synth.sfx(Sfx::Ok);
            return vec![];
        }
        // The candle burns only while you can do something about it.
        let running = matches!(self.stage, Stage::Walk) && self.stride > 0 && pad.held(Pad::B);
        self.burn(if running { DRAUGHT } else { 1 }, synth);
        if self.lit.wax == 0 {
            return vec![Gain::Home(Out::Burnt)];
        }
        match self.stage {
            Stage::Meet(_) => self.meet(pad, wood, synth),
            _ => self.walk(pad, synth),
        }
    }

    /// Going on, or going home.
    fn pause_keys(&mut self, pad: &Pad, synth: &mut Synth) -> Vec<Gain> {
        let Some(cursor) = &mut self.pause else { return vec![] };
        if pad.hit(Pad::UP | Pad::DOWN) {
            *cursor = 1 - *cursor;
            synth.sfx(Sfx::Blip);
        }
        let leaves = *cursor == 1;
        if pad.hit(Pad::B | Pad::START | Pad::SELECT) {
            self.pause = None;
            synth.sfx(Sfx::Back);
            self.hush = 8;
        } else if pad.hit(Pad::A) {
            self.pause = None;
            self.hush = 8;
            synth.sfx(Sfx::Ok);
            if leaves {
                if let Stage::Meet(_) = self.stage {
                    self.veil = Some((0, Next::Back(End::Left)));
                } else {
                    return vec![Gain::Home(Out::Early)];
                }
            }
        }
        vec![]
    }

    /// The candle gets shorter by this much, and says so twice before it goes out.
    fn burn(&mut self, wax: i32, synth: &mut Synth) {
        self.lit.wax -= wax;
        if [WAX / 4, WAX / 10].iter().any(|mark| (mark - wax..*mark).contains(&self.lit.wax)) {
            synth.sfx(Sfx::Flicker);
            if let Stage::Walk = self.stage {
                let low = self.lit.wax > WAX / 6;
                self.say(if low { "The candle is burning low." } else { "The candle is nearly out." }, 150);
            }
        }
        if self.lit.wax <= 0 {
            self.lit.wax = 0;
            synth.sfx(Sfx::Puff);
        }
    }

    fn meet(&mut self, pad: &Pad, wood: &mut Wood, synth: &mut Synth) -> Vec<Gain> {
        let Stage::Meet(meeting) = &mut self.stage else { return vec![] };
        meeting.tick(pad, &mut self.shaded, &mut self.lit.food, synth);
        let who = meeting.who;
        if meeting.ate {
            wood.fed |= 1 << who;
        }
        let Some(end) = meeting.done else { return vec![] };
        if end == End::Won {
            synth.sfx(Sfx::Catch);
            let kin = meeting.kin.clone();
            self.lit.gone |= 1 << who;
            self.lit.won |= 1 << who;
            let first = wood.won >> who & 1 == 0;
            wood.won |= 1 << who;
            wood.lit = Some(self.lit);
            self.veil = Some((-80, Next::Friend(who, first)));
            return vec![Gain::Friend(kin)];
        }
        let bolted = end == End::Bolted;
        if bolted {
            synth.sfx(Sfx::Alert);
            self.lit.gone |= 1 << who;
        }
        wood.lit = Some(self.lit);
        self.veil = Some((if bolted { -70 } else { 0 }, Next::Back(end)));
        vec![Gain::Save]
    }

    fn change(&mut self, next: Next, wood: &mut Wood) -> Vec<Gain> {
        match next {
            Next::Glade(g) => {
                let from = self.lit.at;
                self.enter(g, Some(from));
                wood.lit = Some(self.lit);
                return vec![Gain::Save];
            }
            Next::Meet(who) => {
                wood.met |= 1 << who;
                self.stage = Stage::Meet(Box::new(Meeting::new(
                    who,
                    self.kin(who),
                    self.shaded,
                    self.difficulty,
                    self.dice(who).0 ^ 0x5bd1,
                )));
                wood.lit = Some(self.lit);
                return vec![Gain::Save];
            }
            Next::Back(e) => {
                let Stage::Meet(m) = std::mem::replace(&mut self.stage, Stage::Walk) else {
                    return vec![];
                };
                let name = m.kin.name();
                if e == End::Bolted {
                    let why = m.blame().why();
                    self.stay.retain(|k| k.who != m.who);
                    self.say(&format!("{name} ran off. {why}"), 260);
                } else {
                    for k in &mut self.stay {
                        if k.who == m.who {
                            k.calm = true;
                        }
                    }
                    self.say(&format!("You leave {name} in peace."), 150);
                }
            }
            Next::Friend(who, first) => {
                self.stay.retain(|k| k.who != who);
                self.stage = Stage::Friend(who, first);
                self.hush = 20;
                return vec![];
            }
            Next::Walk => self.stage = Stage::Walk,
        }
        self.hush = 6;
        vec![]
    }

    fn walk(&mut self, pad: &Pad, synth: &mut Synth) -> Vec<Gain> {
        for k in &mut self.stay {
            if k.flee > 0 {
                k.flee += 1;
            }
        }
        self.stay.retain(|k| k.flee < 60);
        if self.stride > 0 {
            return self.stride(pad, synth);
        }
        if pad.hit(Pad::A) {
            let (dx, dy) = delta(self.dir);
            let c = self.map().raw(self.x + dx, self.y + dy);
            if let Some((f, ripe)) = self.bush(c) {
                if !ripe {
                    self.say("You've had the best of this one.", 110);
                    synth.sfx(Sfx::Bump);
                } else if self.lit.food[f] >= POUCH {
                    self.say(&format!("Your pouch won't hold any more {}.", FOODS[f].to_lowercase()), 110);
                    synth.sfx(Sfx::Bump);
                } else {
                    self.lit.food[f] += 1;
                    self.lit.picked |= 1 << (self.lit.at * 2 + if c == '1' { 0 } else { 1 });
                    self.say(&format!("You pick some {}.", FOODS[f].to_lowercase()), 110);
                    synth.sfx(Sfx::Coin);
                }
                return vec![];
            }
            match c {
                'S' => {
                    self.say("A great stump, white with old wax. Everyone rests a candle here.", 170);
                    return vec![];
                }
                'O' => {
                    self.say("The oak is hollow. Something in there is holding its breath.", 170);
                    return vec![];
                }
                'M' => {
                    self.say("The stone rings, very faintly, when you touch it.", 150);
                    return vec![];
                }
                _ => {}
            }
            self.shaded = !self.shaded;
            synth.sfx(if self.shaded { Sfx::Puff } else { Sfx::Flicker });
            return vec![];
        }
        let Some(d) = WAYS.iter().find(|b| pad.held(b.0)).map(|b| b.1) else {
            self.steps = 0;
            return vec![];
        };
        self.dir = d;
        let (nx, ny) = (self.x + delta(d).0, self.y + delta(d).1);
        if self.blocked(nx, ny) {
            if pad.hit(15) {
                synth.sfx(Sfx::Bump);
                if let Some((g, false)) = self.mouth(self.map().raw(nx, ny)) {
                    self.say(&format!("{} is asleep. The ferns are folded shut.", GLADES[g]), 150);
                }
            }
            self.steps = 0;
            return vec![];
        }
        self.from = (self.x, self.y);
        (self.x, self.y) = (nx, ny);
        self.steps += 1;
        self.stride = 1;
        self.stride(pad, synth)
    }

    fn stride(&mut self, pad: &Pad, synth: &mut Synth) -> Vec<Gain> {
        let run = pad.held(Pad::B);
        self.stride += if run { 7 } else { 4 };
        if self.stride < 48 {
            return vec![];
        }
        self.stride = 0;
        self.from = (self.x, self.y);
        let c = self.map().raw(self.x, self.y);
        if c == 'E' {
            if self.lit.at == STUMP {
                self.pause = Some(0);
                (self.x, self.y, self.dir) = (self.x, self.y - 1, UP);
                self.from = (self.x, self.y);
                synth.sfx(Sfx::Ok);
            } else {
                synth.sfx(Sfx::Door);
                self.veil = Some((0, Next::Glade(STUMP)));
            }
            return vec![];
        }
        if let Some((g, true)) = self.mouth(c) {
            synth.sfx(Sfx::Door);
            self.veil = Some((0, Next::Glade(g)));
            return vec![];
        }
        if let Some((g, true)) = self.near_mouth() {
            self.say(GLADES[g], 60);
        }
        // Running is heard a long way off: heads go up first, and only a runner who keeps coming scares anyone away.
        let at = (self.x, self.y);
        for k in self.stay.iter_mut().filter(|k| k.flee == 0) {
            let far = (k.x - at.0).abs().max((k.y - at.1).abs());
            if run && far <= 5 {
                k.alarm += 1;
                if k.alarm == 1 {
                    synth.sfx(Sfx::Alert);
                    self.note = (130, "Somebody heard that. Walk softly here.".into());
                }
                if k.alarm > 3 {
                    k.flee = 1;
                    self.lit.gone |= 1 << k.who;
                    self.note = (220, format!("{} ran off. {}", SPECIES[SHY[k.who].kind].name, Blame::Ran.why()));
                    synth.sfx(Sfx::Splash);
                    return vec![Gain::Save];
                }
            }
            if far > 3 {
                k.calm = false;
            }
        }
        if let Some(k) =
            self.stay.iter().find(|k| k.flee == 0 && !k.calm && (k.x - at.0).abs().max((k.y - at.1).abs()) <= 2)
        {
            synth.sfx(Sfx::Flicker);
            self.veil = Some((0, Next::Meet(k.who)));
        }
        vec![]
    }

    fn near_mouth(&self) -> Option<(usize, bool)> {
        (1..=2)
            .flat_map(|n| (0..4).map(move |d| (delta(d).0 * n, delta(d).1 * n)))
            .find_map(|(x, y)| self.mouth(self.map().raw(self.x + x, self.y + y)))
    }

    /// The way to a tile that `goal` likes, never brushing past anyone.
    fn path(&self, goal: impl Fn(i32, i32) -> bool, wide: bool) -> Option<u8> {
        let mut seen = vec![(self.x, self.y)];
        let mut q = VecDeque::from([((self.x, self.y), None)]);
        while let Some((at, first)) = q.pop_front() {
            if goal(at.0, at.1) {
                return first;
            }
            for d in 0..4u8 {
                let n = (at.0 + delta(d).0, at.1 + delta(d).1);
                let c = self.map().raw(n.0, n.1);
                if seen.contains(&n)
                    || self.blocked(n.0, n.1)
                    || (c == 'E' || self.mouth(c).is_some()) && !goal(n.0, n.1)
                {
                    continue;
                }
                if wide && self.stay.iter().any(|k| !k.calm && (k.x - n.0).abs().max((k.y - n.1).abs()) <= 2) {
                    continue;
                }
                seen.push(n);
                q.push_back((n, first.or(Some(d))));
            }
        }
        None
    }

    /// What a sensible visitor would press now. The tests visit with this, late or on time.
    pub fn coach(&self) -> u16 {
        let tap = |b: u16| if self.t % 24 < 4 { b } else { 0 };
        if self.pause.is_some() {
            return tap(Pad::B);
        }
        let m = match &self.stage {
            Stage::Meet(m) => return m.coach(self.shaded, &self.lit.food),
            Stage::Friend(..) => return tap(Pad::A),
            Stage::Walk => self.map(),
        };
        if self.stride > 0 || self.veil.is_some() {
            return 0;
        }
        if self.shaded {
            return tap(Pad::A);
        }
        let go = |d: Option<u8>| d.map_or(0, |d| [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT][d as usize]);
        if self.lit.at == STUMP {
            let Some(g) = (0..3)
                .map(|i| self.awake[(i + self.no as usize) % 3])
                .find(|g| (0..2).any(|i| self.lit.gone >> (g * 2 + i) & 1 == 0))
            else {
                return go(self.path(|x, y| m.raw(x, y) == 'E', false));
            };
            return go(self.path(|x, y| m.raw(x, y) == MOUTHS[g], false));
        }
        let Some(k) = self.stay.iter().find(|k| k.flee == 0) else {
            return go(self.path(|x, y| m.raw(x, y) == 'E', false));
        };
        // Pick the food that this one likes on the way, if there's none in the pouch.
        let f = SHY[k.who].food;
        if self.lit.food[f] == 0 {
            for c in ['1', '2'] {
                if self.bush(c) == Some((f, true)) {
                    let (bx, by) = m.find(c).unwrap();
                    let beside = |x: i32, y: i32| (x - bx).abs() + (y - by).abs() == 1;
                    if beside(self.x, self.y) {
                        let d = (0..4u8).find(|d| (self.x + delta(*d).0, self.y + delta(*d).1) == (bx, by));
                        return if d == Some(self.dir) { tap(Pad::A) } else { go(d) };
                    }
                    if let Some(d) = self.path(beside, true) {
                        return go(Some(d));
                    }
                }
            }
        }
        go(self.path(|x, y| (x - k.x).abs().max((y - k.y).abs()) <= 2, false))
    }
}

/// The keeper's book: who lives where, and what is known about each.
pub struct Ledger {
    pub cur: usize,
    pub done: bool,
}

impl Ledger {
    pub fn tick(&mut self, pad: &Pad, synth: &mut Synth) {
        let was = self.cur;
        for (b, n) in [(Pad::RIGHT, 1), (Pad::LEFT, 11), (Pad::DOWN, 4), (Pad::UP, 8)] {
            if pad.hit(b) {
                self.cur = (self.cur + n) % 12;
            }
        }
        if was != self.cur {
            synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::A | Pad::B | Pad::START) && !self.done {
            self.done = true;
            synth.sfx(Sfx::Back);
        }
    }
}

/// Either screen that Candlewood puts up in place of the world.
#[allow(clippy::large_enum_variant)] // there is only ever one
pub enum Inside {
    Walk(Visit),
    Book(Ledger),
}
