//! What happens when in a battle: plays back `Step`s and collects the player's commands. Every target runs this sixty times
//! a second and draws what it finds, each in its own way.
#[cfg(target_arch = "ez80")]
use crate::int::i32;
use crate::battle::*;
use crate::data::*;
use crate::Pad;
use alloc::{collections::VecDeque, format, string::String, vec, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx { Blip, Ok, Back, Bump, Hit, Strong, Heal, Level, Door, Alert, Catch, Flicker, Faint, Beacon, Coin, Roll, Thud, Clunk, Turn, Chime, Bell, Solve, Splash, Reel, Puff, Ting, Mount, Spoke }

/// One side as it looks right now, which trails behind what has already been decided.
pub struct Shown {
    pub at: usize,
    /// Which picture it needs: the species, and whether it is gilded.
    pub looks: (u16, bool),
    pub hp: f32, pub goal: f32, pub focus: i32, pub mood: Status, pub vis: bool, pub lvl: u8, pub xp: f32, pub flash: i32, pub aura: (i32, u32), pub lunge: i32, pub sink: i32, pub enter: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ui { Play, Cmd, Fight, Bag, Swap(bool), Target(usize) }

pub struct Stage {
    pub b: Battle,
    pub ui: Ui,
    pub cur: usize,
    last_cmd: usize,
    last_move: usize,
    steps: VecDeque<Step>,
    pub msg: Vec<String>,
    /// How many letters of `msg` are out.
    pub typed: usize,
    wait: i32,
    pub sh: [Shown; 2],
    /// Frames left, the side being hit, and with what.
    pub strike: (i32, usize, Ty),
    /// Frames since a lantern was held out, how often it flickers, and whether it works.
    pub lamp: Option<(i32, u32, bool)>,
    pub done: bool,
    fast: bool,
    pub sky: Weather,
    /// Breaks a message into lines that fit this screen.
    wrap: fn(&str) -> Vec<String>,
}

impl Stage {
    pub fn new(mut b: Battle, fast: bool, wrap: fn(&str) -> Vec<String>) -> Self {
        let steps = core::mem::take(&mut b.steps).into();
        let show = |b: &Battle, s: usize| {
            let k = b.kin(s);
            Shown { at: b.side[s].at, looks: (k.sp, k.gild), hp: k.hp as f32, goal: k.hp as f32, focus: 2, mood: k.status, vis: false, lvl: k.lvl, xp: k.xp as f32 / k.xp_need() as f32, flash: 0, aura: (0, 0), lunge: 0, sink: 0, enter: 0 }
        };
        let sh = [show(&b, 0), show(&b, 1)];
        Stage { b, ui: Ui::Play, cur: 0, last_cmd: 0, last_move: 0, steps, msg: vec![], typed: 0, wait: 0, sh, strike: (0, 0, Ty::Plain), lamp: None, done: false, fast, sky: Weather::Clear, wrap }
    }
    /// The kin that a side shows, which may be one that has already been swapped out.
    pub fn kin(&self, s: usize) -> &Kin { let i = self.sh[s].at; if s == 0 { &self.b.mine[i] } else { &self.b.theirs[i] } }

    fn next_step(&mut self, a: &mut dyn FnMut(Sfx)) {
        let Some(st) = self.steps.pop_front() else {
            if self.b.over.is_some() { self.done = true; }
            else if self.b.need_swap { self.ui = Ui::Swap(true); self.cur = 0; }
            else { self.ui = Ui::Cmd; self.cur = self.last_cmd; }
            return;
        };
        let q = if self.fast { 2 } else { 1 };
        match st {
            Step::Say(s) => { self.msg = (self.wrap)(&s); self.typed = 0; self.wait = 9999; }
            Step::Strike(s, ty) => {
                self.sh[s].lunge = 14;
                self.strike = (20, 1 - s, ty);
                self.wait = 16 / q;
            }
            Step::Aura(s, c) => { self.sh[s].aura = (24, c); a(Sfx::Flicker); self.wait = 20 / q; }
            Step::Hp(s, hp) => {
                let d = self.sh[s].goal - hp as f32;
                if d > 0.0 {
                    self.sh[s].flash = 18;
                    a(if d > self.kin(s).max_hp() as f32 * 0.35 { Sfx::Strong } else { Sfx::Hit });
                } else if d < 0.0 { a(Sfx::Heal); }
                self.sh[s].goal = hp as f32;
                self.wait = if d == 0.0 { 1 } else { 32 / q };
            }
            Step::Focus(s, f) => { self.sh[s].focus = f; self.wait = 1; }
            Step::Mood(s, m) => { self.sh[s].mood = m; self.wait = 6; }
            Step::Faint(s) => { self.sh[s].sink = 1; a(Sfx::Faint); self.wait = 34; }
            Step::Enter(s, at) => {
                self.sh[s].at = at;
                let (hp, st, lvl, xp, looks) = { let k = self.kin(s); (k.hp as f32, k.status, k.lvl, k.xp as f32 / k.xp_need() as f32, (k.sp, k.gild)) };
                let o = &mut self.sh[s];
                (o.hp, o.goal, o.mood, o.lvl, o.xp, o.vis, o.sink, o.enter) = (hp, hp, st, lvl, xp, true, 0, 20);
                o.looks = looks;
                if looks.1 { o.aura = (24, 0xffe9a0); }
                a(Sfx::Door);
                self.wait = 22;
            }
            Step::Lantern(n, ok) => { self.lamp = Some((0, n, ok)); self.wait = 40 + n as i32 * 32 + if ok { 30 } else { 0 }; }
            Step::Sky(w) => { self.sky = w; a(Sfx::Flicker); self.wait = 12; }
            Step::Xp(f) => { self.sh[0].xp = f; self.wait = 14; }
            Step::Level(l) => { self.sh[0].lvl = l; self.sh[0].xp = 0.0; self.sh[0].aura = (30, 0xffc14d); a(Sfx::Level); self.wait = 26; }
        }
    }

    fn commit(&mut self, act: Action, rng: &mut Rng) {
        self.b.turn(act, rng);
        self.steps = core::mem::take(&mut self.b.steps).into();
        self.ui = Ui::Play;
        self.wait = 0;
        self.msg.clear();
    }

    pub fn tick(&mut self, p: &Pad, bag: &mut [i32; N_ITEMS], rng: &mut Rng, a: &mut dyn FnMut(Sfx)) {
        for s in self.sh.iter_mut() {
            let d = s.goal - s.hp;
            let k = d.max(-d).max(6.0) / 16.0;
            s.hp += d.clamp(-k, k);
            s.flash = (s.flash - 1).max(0);
            s.aura.0 = (s.aura.0 - 1).max(0);
            s.lunge = (s.lunge - 1).max(0);
            s.enter = (s.enter - 1).max(0);
            if s.sink > 0 { s.sink += 1; }
        }
        self.strike.0 = (self.strike.0 - 1).max(0);
        if let Some((t, n, ok)) = self.lamp.as_mut() {
            *t += 1;
            if *t > 30 && (*t - 30) % 32 == 0 && (*t - 30) / 32 <= *n as i32 { a(Sfx::Flicker); }
            if *ok && *t == 40 + *n as i32 * 32 { a(Sfx::Catch); }
        }
        let n = match self.ui { Ui::Cmd => 5, Ui::Fight => self.b.kin(0).moves.len(), Ui::Bag => N_BATTLE, Ui::Swap(_) | Ui::Target(_) => self.b.mine.len(), Ui::Play => 1 };
        let old = self.cur;
        match self.ui {
            Ui::Play => {
                if self.wait == 9999 {
                    let total: usize = self.msg.iter().map(|l| l.len()).sum();
                    self.typed += if self.fast || p.held(Pad::A) || p.held(Pad::B) { 4 } else { 1 };
                    if self.typed > total + if self.fast { 60 } else { 38 } || (self.typed >= total && (p.hit(Pad::A) || p.hit(Pad::B))) { self.wait = 0; }
                } else {
                    self.wait -= 1;
                }
                if self.wait <= 0 {
                    if self.lamp.is_some_and(|l| !l.2) { self.lamp = None; }
                    self.next_step(a);
                }
                return;
            }
            Ui::Cmd => {
                if p.hit(Pad::RIGHT) && self.cur % 3 < 2 && self.cur + 1 < n { self.cur += 1 }
                if p.hit(Pad::LEFT) && self.cur % 3 > 0 { self.cur -= 1 }
                if p.hit(Pad::DOWN) && self.cur < 3 { self.cur = (self.cur + 3).min(4) }
                if p.hit(Pad::UP) && self.cur > 2 { self.cur -= 3 }
            }
            Ui::Fight => {
                if p.hit(Pad::RIGHT) && self.cur % 2 == 0 && self.cur + 1 < n { self.cur += 1 }
                if p.hit(Pad::LEFT) && self.cur % 2 == 1 { self.cur -= 1 }
                if p.hit(Pad::DOWN) && self.cur + 2 < n { self.cur += 2 }
                if p.hit(Pad::UP) && self.cur > 1 { self.cur -= 2 }
            }
            _ => {
                if p.hit(Pad::DOWN) { self.cur = (self.cur + 1) % n }
                if p.hit(Pad::UP) { self.cur = (self.cur + n - 1) % n }
            }
        }
        if self.cur != old { a(Sfx::Blip); }
        if p.hit(Pad::B) {
            match self.ui {
                Ui::Fight | Ui::Bag | Ui::Swap(false) => { self.ui = Ui::Cmd; self.cur = self.last_cmd; a(Sfx::Back); }
                Ui::Target(it) => { self.ui = Ui::Bag; self.cur = it; a(Sfx::Back); }
                _ => {}
            }
            return;
        }
        if !p.hit(Pad::A) { return; }
        a(Sfx::Ok);
        match self.ui {
            Ui::Cmd => {
                self.last_cmd = self.cur;
                match self.cur {
                    0 => { self.ui = Ui::Fight; self.cur = self.last_move.min(self.b.kin(0).moves.len() - 1); }
                    1 => self.commit(Action::Brace, rng),
                    2 => { self.ui = Ui::Bag; self.cur = 0; }
                    3 => { self.ui = Ui::Swap(false); self.cur = 0; }
                    _ => self.commit(Action::Flee, rng),
                }
            }
            Ui::Fight => {
                if self.b.affordable(0, self.cur) { self.last_move = self.cur; self.commit(Action::Move(self.cur), rng); } else { a(Sfx::Bump); }
            }
            Ui::Bag => {
                let it = self.cur;
                if bag[it] == 0 || self.b.ration == Some(0) { a(Sfx::Bump); }
                else if it == LANTERN || it == BRIGHT {
                    if self.b.foe.wild() { bag[it] -= 1; }
                    self.commit(Action::Item(it, 0), rng);
                } else { self.ui = Ui::Target(it); self.cur = self.b.side[0].at; }
            }
            Ui::Target(it) => {
                if self.b.mine[self.cur].can_use(it) { bag[it] -= 1; if let Some(n) = &mut self.b.ration { *n -= 1; } self.commit(Action::Item(it, self.cur), rng); } else { a(Sfx::Bump); }
            }
            Ui::Swap(forced) => {
                let i = self.cur;
                if !self.b.mine[i].alive() || (i == self.b.side[0].at) { a(Sfx::Bump); }
                else if forced {
                    self.b.send_in(i);
                    self.steps = core::mem::take(&mut self.b.steps).into();
                    self.ui = Ui::Play;
                    self.wait = 0;
                } else { self.commit(Action::Swap(i), rng); }
                self.last_move = 0;
            }
            Ui::Play => {}
        }
    }

    pub fn debug(&self) -> String {
        format!("{:?} cur {} focus {} wait {} queued {} mine {:?} foe {:?} hp {}", self.ui, self.cur, self.b.side[0].focus, self.wait, self.steps.len(), self.b.kin(0), self.b.kin(1).name(), self.b.kin(1).hp)
    }
    pub fn striking(&self) -> bool { self.strike.0 > 0 }
    /// Which command screen is open (0 playing, 1 commands, 2 moves, 3 forced swap, 4 other) and the cursor.
    pub fn screen(&self) -> (u8, usize) {
        (match self.ui { Ui::Play => 0, Ui::Cmd => 1, Ui::Fight => 2, Ui::Swap(true) => 3, _ => 4 }, self.cur)
    }
}
