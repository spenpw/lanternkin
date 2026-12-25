//! Battle presentation: plays back `Step`s and collects the player's commands.
use crate::battle::*;
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::game::Pad;
use crate::kin;
use crate::menus::{draw_party, draw_types, types_w};
use crate::world::maps::Biome;
use std::rc::Rc;

struct Shown {
    at: usize,
    hp: f32,
    goal: f32,
    focus: i32,
    mood: Status,
    visible: bool,
    level: u8,
    xp: f32,
    sprite: Rc<Sprite>,
    flash: i32,
    aura: (i32, u32),
    lunge: i32,
    sink: i32,
    enter: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ui {
    Play,
    Command,
    Fight,
    Bag,
    Swap(bool),
    Target(usize),
}

pub struct Arena {
    pub battle: Battle,
    ui: Ui,
    cursor: usize,
    last_cmd: usize,
    last_move: usize,
    steps: std::collections::VecDeque<Step>,
    message: Vec<String>,
    typed: usize,
    wait: i32,
    shown: [Shown; 2],
    backdrop: Vec<u32>,
    strike: (i32, usize, Ty),
    lamp: Option<(i32, u32, bool)>,
    pub done: bool,
    fast: bool,
    sky: Weather,
    snow: bool,
}

/// Falling, blowing or drifting weather over the top `h` real pixels of the screen.
pub fn weather(c: &mut Canvas, sky: Weather, snow: bool, t: i32, h: i32) {
    let wrap = |v: i32, n: i32| v.rem_euclid(n);
    match sky {
        Weather::Rain => {
            for i in 0..110 {
                let (x, y) = (wrap(i * 97 - t * 4, PW + 40) - 20, wrap(i * 61 + t * (13 + i % 4), h));
                for k in 0..12 {
                    if y + k < h {
                        c.blend_dot(x - k / 3, y + k, 0xd4ecff, 120);
                    }
                }
            }
        }
        Weather::Sun => {
            for i in 0..4 {
                // Slanting shafts of light.
                let (x0, w) = (wrap(i * 190 + t / 3, PW + 260) - 60, 34 + i * 9);
                for y in 0..h {
                    let a = 46 - 40 * y / h;
                    for x in 0..w {
                        c.blend_dot(x0 + x - y / 2, y, 0xfff0b0, a as u32);
                    }
                }
            }
        }
        Weather::Gale => {
            for i in 0..26 {
                let (len, y) = (50 + i % 5 * 22, wrap(i * 53 + 17, h));
                let x = wrap(i * 131 + t * (9 + i % 5), PW + 200) - 160;
                for k in 0..len {
                    let dy = ((k as f32 * 0.06 + i as f32).sin() * 3.0) as i32;
                    if (0..h).contains(&(y + dy)) {
                        c.blend_dot(x + k, y + dy, 0xf4fbff, (110 * k / len) as u32);
                    }
                }
                if i % 4 == 0 && y + 6 < h {
                    for (dx, dy) in [(0, 0), (1, 0), (2, 1), (1, 1), (3, 1)] {
                        c.blend_dot(x + len + dx, y + dy, 0x9fd06a, 230);
                    }
                }
            }
        }
        Weather::Fog => {
            for i in 0..8 {
                let x = wrap(i * 71 + t / (3 + i % 3), W + 180) - 90;
                c.ellipse(x, 12 + i * h / RES / 8, 74, 13, 0xc4c9de, 0.17);
            }
        }
        Weather::Clear if snow => {
            for i in 0..90 {
                let (x, y) = (
                    wrap(i * 97 + ((t as f32 * 0.02 + i as f32).sin() * 14.0) as i32 - t / 2, PW),
                    wrap(i * 61 + t * (2 + i % 3) / 2, h),
                );
                let z = 1 + i % 3;
                for a in 0..z {
                    for b in 0..z {
                        if y + b < h {
                            c.blend_dot(x + a, y + b, 0xffffff, 200);
                        }
                    }
                }
            }
        }
        Weather::Clear => {}
    }
}

/// Under a roof: a timber wall, two hanging lamps and a boarded floor.
fn room() -> Vec<u32> {
    let mut c = Canvas::new();
    let (wall, beam, floor) = (0x8a6248, 0x4e3444, 0xa87a50);
    c.fine(0, 0, PW, PH, wall);
    for i in 0..=PW / 40 {
        let x = i * 40;
        c.fine(x, 0, 2, 220, mix(wall, beam, 0.6));
        c.fine(x + 2, 0, 1, 220, mix(wall, 0xffe0b0, 0.25));
        for k in 0..5 {
            c.fine(x + 9 + (i * 13 + k * 7) % 22, (i * 53 + k * 47) % 200, 1, 14, mix(wall, beam, 0.25));
        }
    }

    // Posts, the beam they carry, and a rail along the wall.
    for x in [96, 320, 544] {
        c.fine(x - 9, 0, 18, 220, beam);
        c.fine(x - 7, 0, 3, 220, mix(beam, 0xffc890, 0.25));
    }
    for (y, h) in [(0, 22), (176, 8), (212, 8)] {
        c.fine(0, y, PW, h, beam);
        c.fine(0, y, PW, 2, mix(beam, 0xffc890, 0.35));
    }
    for x in [208, 432] {
        for (r, k) in [(74, 0.10), (52, 0.12), (32, 0.16)] {
            c.ellipse(x / RES, 33, r, r * 2 / 3, 0xffd890, k);
        }
        c.fine(x - 1, 22, 2, 24, 0x2f2038);
        c.fine(x - 9, 46, 18, 4, 0x2f2038);
        c.fine(x - 8, 50, 16, 20, 0xffd070);
        c.fine(x - 4, 54, 8, 14, 0xfff4c8);
        c.fine(x - 10, 70, 20, 4, 0x2f2038);
    }
    c.fine(0, 220, PW, PH - 220, floor);
    for (i, y) in [220, 236, 256, 280, 308, 340].into_iter().enumerate() {
        c.fine(0, y, PW, 2, ramp(floor, 1));
        c.fine(0, y + 2, PW, 1, ramp(floor, 3));
        for k in 0..5 {
            c.fine((i as i32 * 83 + k * 151) % PW, y, 2, 16 + i as i32 * 4, ramp(floor, 1));
        }
    }
    for (x, y, rx, ry) in [(252, 130, 56, 11), (82, 174, 72, 14)] {
        c.ellipse(x, y + 2, rx, ry, ramp(0x9a4458, 1), 1.0);
        c.ellipse(x, y, rx, ry, 0x9a4458, 1.0);
        c.ellipse(x, y, rx - 5, ry - 2, 0xe0b070, 1.0);
        c.ellipse(x, y, rx - 7, ry - 3, 0xb0566a, 1.0);
    }
    c.px
}

fn backdrop(b: Biome) -> Vec<u32> {
    if b == Biome::Indoor {
        return room();
    }
    let mut c = Canvas::new();
    let (top, low, far, gnd) = match b {
        Biome::Meadow | Biome::Indoor => (0x8fd0e8, 0xfdf0c8, 0x7fb894, 0x86c07a),
        Biome::Cave => (0x2a2444, 0x4a3f66, 0x3a3258, 0x7f7492),
        Biome::Shore => (0x7fc4ea, 0xffe8c8, 0x5aa0d0, 0xf0d8a0),
        Biome::Marsh => (0x4a5080, 0x8f94b8, 0x5f6690, 0x6a8a78),
        Biome::Forest => (0x7fb8b0, 0xd8f0c0, 0x3f7a5a, 0x5f9a60),
        Biome::Fell => (0x9ab8e0, 0xf8e8e0, 0x8f94a8, 0x98a070),
        Biome::Snow => (0x8ab4e8, 0xf4f8ff, 0xa8c0dc, 0xdce8f4),
        Biome::Ash => (0x4a2f48, 0xf08a50, 0x4a3a48, 0x6f6068),
        Biome::Flats => (0x5f6498, 0xf0d898, 0xa89458, 0xcdb868),
        Biome::Orchard => (0x8ad0f0, 0xfff4d0, 0x6aae5c, 0x8cc868),
        Biome::Night => (0x1f2250, 0x5f5a98, 0x343868, 0x4c5688),
        Biome::Foundry => (0x6a5f70, 0xe8c090, 0x6a5a58, 0x867a6c),
        Biome::Star => (0x14103a, 0x7a5aa0, 0x342a60, 0x5a4c84),
        Biome::Tower => (0x1f1a3a, 0x4a4480, 0x2f2a55, 0x6a5a80),
    };
    for y in 0..PH {
        let t = (y / 8 * 8) as f32 / 192.0;
        c.fine(0, y, PW, 1, mix(top, low, t.min(1.0)));
    }
    let indoors = matches!(b, Biome::Cave | Biome::Tower);
    if !indoors {
        // Flat-bottomed clouds in the same soft light as the sky.
        for (x, y, r) in [(60, 40, 13), (150, 22, 10), (228, 48, 12), (300, 26, 9)] {
            for (dx, dy, k) in [(-r, 3, 2), (0, 0, 0), (r, 2, 3), (r / 2, 4, 2)] {
                c.ellipse(x + dx, y + dy, r - k, (r - k) * 2 / 3, mix(low, 0xffffff, 0.55), 0.7);
            }
        }
    }
    for x in 0..PW {
        let f = x as f32 / RES as f32;
        let h1 = 84.0 + (f * 0.021).sin() * 12.0 + (f * 0.047 + 1.0).sin() * 6.0;
        let h2 = 98.0 + (f * 0.017 + 2.0).sin() * 7.0;
        let (h1, h2) = ((h1 * 2.0) as i32, (h2 * 2.0) as i32);
        c.fine(x, h1, 1, PH, mix(far, low, 0.35));
        c.fine(x, h1, 1, 3, mix(far, low, 0.6));
        // A ragged treeline (or stalagmites) along the nearer ridge.
        let j = (x + (x / 26) * 7) % 26;
        let bump = if b == Biome::Shore {
            0
        } else if indoors {
            (13 - (j - 13).abs()) * (1 + (x / 26 * 5) % 3) / 2
        } else {
            ((169 - (j - 13) * (j - 13)) as f32).sqrt() as i32 * (2 + (x / 26 * 5) % 3) / 4
        };
        c.fine(x, h2 - bump, 1, PH, far);
        c.fine(x, h2 - bump, 1, 3, mix(far, low, 0.25));
        c.fine(x, 220, 1, PH, gnd);
    }
    c.fine(0, 220, PW, 3, ramp(gnd, 3));
    for i in 0..15 {
        c.fine(0, 226 + i * i * 9 / 8, PW, 1 + i / 3, mix(gnd, if i % 2 == 0 { 0xfff0b8 } else { 0x2f2258 }, 0.10));
    }
    for (x, y, rx, ry) in [(252, 130, 56, 11), (82, 174, 72, 14)] {
        c.ellipse(x, y + 3, rx, ry, ramp(gnd, 0), 1.0);
        c.ellipse(x, y, rx, ry, ramp(gnd, 3), 1.0);
        c.ellipse(x, y + 1, rx - 4, ry - 2, gnd, 1.0);
        c.ellipse(x, y + 2, rx - 16, ry - 6, mix(gnd, 0x2f2258, 0.08), 1.0);
    }

    // Scattered tufts or pebbles tie the ground to the overworld tiles.
    for i in 0..46i32 {
        let (x, y) = ((i * 197 + 31) % PW, 232 + (i * 89) % 126);
        if matches!(b, Biome::Meadow | Biome::Marsh) {
            for (dx, l) in [(-4, 4), (0, 7), (4, 5)] {
                for k in 0..l {
                    c.fine(x + dx + k * dx / 8, y - k, 2, 1, if k + 2 > l { ramp(gnd, 3) } else { ramp(gnd, 1) });
                }
            }
        } else {
            c.fine(x, y, 5, 3, ramp(gnd, 1));
            c.fine(x, y, 4, 2, ramp(gnd, 3));
        }
    }
    c.px
}

const SIZE: [i32; 2] = [96, 80];

impl Arena {
    pub fn new(mut b: Battle, biome: Biome, fast: bool) -> Self {
        let steps = std::mem::take(&mut b.steps).into();
        let show = |b: &Battle, s: usize| {
            let k = b.kin(s);
            Shown {
                at: b.sides[s].at,
                hp: k.hp as f32,
                goal: k.hp as f32,
                focus: 2,
                mood: k.status,
                visible: false,
                level: k.level,
                xp: k.xp as f32 / k.xp_need() as f32,
                sprite: kin::art::finish(k.kind as usize, SIZE[s], k.gild),
                flash: 0,
                aura: (0, 0),
                lunge: 0,
                sink: 0,
                enter: 0,
            }
        };
        let sh = [show(&b, 0), show(&b, 1)];
        Arena {
            battle: b,
            ui: Ui::Play,
            cursor: 0,
            last_cmd: 0,
            last_move: 0,
            steps,
            message: vec![],
            typed: 0,
            wait: 0,
            shown: sh,
            backdrop: backdrop(biome),
            strike: (0, 0, Ty::Plain),
            lamp: None,
            done: false,
            fast,
            sky: Weather::Clear,
            snow: biome == Biome::Snow,
        }
    }

    fn kin(&self, s: usize) -> &Kin {
        let i = self.shown[s].at;
        if s == 0 {
            &self.battle.mine[i]
        } else {
            &self.battle.theirs[i]
        }
    }

    fn next_step(&mut self, a: &mut Synth) {
        let Some(st) = self.steps.pop_front() else {
            if self.battle.over.is_some() {
                self.done = true;
            } else if self.battle.need_swap {
                self.ui = Ui::Swap(true);
                self.cursor = 0;
            } else {
                self.ui = Ui::Command;
                self.cursor = self.last_cmd;
            }
            return;
        };
        let q = if self.fast { 2 } else { 1 };
        match st {
            Step::Say(s) => {
                self.message = wrap(&s, 296);
                self.typed = 0;
                self.wait = 9999;
            }
            Step::Strike(s, ty) => {
                self.shown[s].lunge = 14;
                self.strike = (20, 1 - s, ty);
                self.wait = 16 / q;
            }
            Step::Aura(s, c) => {
                self.shown[s].aura = (24, c);
                a.sfx(Sfx::Flicker);
                self.wait = 20 / q;
            }
            Step::Hp(s, hp) => {
                let d = self.shown[s].goal - hp as f32;
                if d > 0.0 {
                    self.shown[s].flash = 18;
                    a.sfx(if d > self.kin(s).max_hp() as f32 * 0.35 { Sfx::Strong } else { Sfx::Hit });
                } else if d < 0.0 {
                    a.sfx(Sfx::Heal);
                }
                self.shown[s].goal = hp as f32;
                self.wait = if d == 0.0 { 1 } else { 32 / q };
            }
            Step::Focus(s, f) => {
                self.shown[s].focus = f;
                self.wait = 1;
            }
            Step::Mood(s, m) => {
                self.shown[s].mood = m;
                self.wait = 6;
            }
            Step::Faint(s) => {
                self.shown[s].sink = 1;
                a.sfx(Sfx::Faint);
                self.wait = 34;
            }
            Step::Enter(s, at) => {
                self.shown[s].at = at;
                let (hp, st, level, xp, kind, gild) = {
                    let k = self.kin(s);
                    (k.hp as f32, k.status, k.level, k.xp as f32 / k.xp_need() as f32, k.kind, k.gild)
                };
                let o = &mut self.shown[s];
                (o.hp, o.goal, o.mood, o.level, o.xp, o.visible, o.sink, o.enter) =
                    (hp, hp, st, level, xp, true, 0, 20);
                o.sprite = kin::art::finish(kind as usize, SIZE[s], gild);
                if gild {
                    o.aura = (24, 0xffe9a0);
                }
                a.sfx(Sfx::Door);
                self.wait = 22;
            }
            Step::Lantern(n, ok) => {
                self.lamp = Some((0, n, ok));
                self.wait = 40 + n as i32 * 32 + if ok { 30 } else { 0 };
            }
            Step::Sky(w) => {
                self.sky = w;
                a.sfx(Sfx::Flicker);
                self.wait = 12;
            }
            Step::Xp(f) => {
                self.shown[0].xp = f;
                self.wait = 14;
            }
            Step::Level(l) => {
                self.shown[0].level = l;
                self.shown[0].xp = 0.0;
                self.shown[0].aura = (30, 0xffc14d);
                a.sfx(Sfx::Level);
                self.wait = 26;
            }
        }
    }

    fn commit(&mut self, act: Action, rng: &mut Rng) {
        self.battle.turn(act, rng);
        self.steps = std::mem::take(&mut self.battle.steps).into();
        self.ui = Ui::Play;
        self.wait = 0;
        self.message.clear();
    }

    pub fn tick(&mut self, p: &Pad, bag: &mut [i32; N_ITEMS], rng: &mut Rng, a: &mut Synth) {
        for s in self.shown.iter_mut() {
            let k = (s.goal - s.hp).abs().max(6.0) / 16.0;
            s.hp += (s.goal - s.hp).clamp(-k, k);
            s.flash = (s.flash - 1).max(0);
            s.aura.0 = (s.aura.0 - 1).max(0);
            s.lunge = (s.lunge - 1).max(0);
            s.enter = (s.enter - 1).max(0);
            if s.sink > 0 {
                s.sink += 1;
            }
        }
        self.strike.0 = (self.strike.0 - 1).max(0);
        if let Some((t, n, ok)) = self.lamp.as_mut() {
            *t += 1;
            if *t > 30 && (*t - 30) % 32 == 0 && (*t - 30) / 32 <= *n as i32 {
                a.sfx(Sfx::Flicker);
            }
            if *ok && *t == 40 + *n as i32 * 32 {
                a.sfx(Sfx::Catch);
            }
        }
        let n = match self.ui {
            Ui::Command => 5,
            Ui::Fight => self.battle.kin(0).moves.len(),
            Ui::Bag => N_BATTLE,
            Ui::Swap(_) | Ui::Target(_) => self.battle.mine.len(),
            Ui::Play => 1,
        };
        let old = self.cursor;
        match self.ui {
            Ui::Play => {
                if self.wait == 9999 {
                    let total: usize = self.message.iter().map(|l| l.len()).sum();
                    self.typed += if self.fast || p.held(Pad::A) || p.held(Pad::B) { 4 } else { 1 };
                    if self.typed > total + if self.fast { 60 } else { 38 }
                        || (self.typed >= total && (p.hit(Pad::A) || p.hit(Pad::B)))
                    {
                        self.wait = 0;
                    }
                } else {
                    self.wait -= 1;
                }
                if self.wait <= 0 {
                    if self.lamp.is_some_and(|l| !l.2) {
                        self.lamp = None;
                    }
                    self.next_step(a);
                }
                return;
            }
            Ui::Command => {
                if p.hit(Pad::RIGHT) && self.cursor % 3 < 2 && self.cursor + 1 < n {
                    self.cursor += 1
                }
                if p.hit(Pad::LEFT) && self.cursor % 3 > 0 {
                    self.cursor -= 1
                }
                if p.hit(Pad::DOWN) && self.cursor < 3 {
                    self.cursor = (self.cursor + 3).min(4)
                }
                if p.hit(Pad::UP) && self.cursor > 2 {
                    self.cursor -= 3
                }
            }
            Ui::Fight => {
                if p.hit(Pad::RIGHT) && self.cursor % 2 == 0 && self.cursor + 1 < n {
                    self.cursor += 1
                }
                if p.hit(Pad::LEFT) && self.cursor % 2 == 1 {
                    self.cursor -= 1
                }
                if p.hit(Pad::DOWN) && self.cursor + 2 < n {
                    self.cursor += 2
                }
                if p.hit(Pad::UP) && self.cursor > 1 {
                    self.cursor -= 2
                }
            }
            _ => {
                if p.hit(Pad::DOWN) {
                    self.cursor = (self.cursor + 1) % n
                }
                if p.hit(Pad::UP) {
                    self.cursor = (self.cursor + n - 1) % n
                }
            }
        }
        if self.cursor != old {
            a.sfx(Sfx::Blip);
        }
        if p.hit(Pad::B) {
            match self.ui {
                Ui::Fight | Ui::Bag | Ui::Swap(false) => {
                    self.ui = Ui::Command;
                    self.cursor = self.last_cmd;
                    a.sfx(Sfx::Back);
                }
                Ui::Target(it) => {
                    self.ui = Ui::Bag;
                    self.cursor = it;
                    a.sfx(Sfx::Back);
                }
                _ => {}
            }
            return;
        }
        if !p.hit(Pad::A) {
            return;
        }
        a.sfx(Sfx::Ok);
        match self.ui {
            Ui::Command => {
                self.last_cmd = self.cursor;
                match self.cursor {
                    0 => {
                        self.ui = Ui::Fight;
                        self.cursor = self.last_move.min(self.battle.kin(0).moves.len() - 1);
                    }
                    1 => self.commit(Action::Brace, rng),
                    2 => {
                        self.ui = Ui::Bag;
                        self.cursor = 0;
                    }
                    3 => {
                        self.ui = Ui::Swap(false);
                        self.cursor = 0;
                    }
                    _ => self.commit(Action::Flee, rng),
                }
            }
            Ui::Fight => {
                if self.battle.affordable(0, self.cursor) {
                    self.last_move = self.cursor;
                    self.commit(Action::Move(self.cursor), rng);
                } else {
                    a.sfx(Sfx::Bump);
                }
            }
            Ui::Bag => {
                let it = self.cursor;
                if bag[it] == 0 || self.battle.ration == Some(0) {
                    a.sfx(Sfx::Bump);
                } else if it == LANTERN || it == BRIGHT {
                    if self.battle.foe.wild() {
                        bag[it] -= 1;
                    }
                    self.commit(Action::Item(it, 0), rng);
                } else {
                    self.ui = Ui::Target(it);
                    self.cursor = self.battle.sides[0].at;
                }
            }
            Ui::Target(it) => {
                if self.battle.mine[self.cursor].can_use(it) {
                    bag[it] -= 1;
                    if let Some(n) = &mut self.battle.ration {
                        *n -= 1;
                    }
                    self.commit(Action::Item(it, self.cursor), rng);
                } else {
                    a.sfx(Sfx::Bump);
                }
            }
            Ui::Swap(forced) => {
                let i = self.cursor;
                if !self.battle.mine[i].alive() || (i == self.battle.sides[0].at) {
                    a.sfx(Sfx::Bump);
                } else if forced {
                    self.battle.send_in(i);
                    self.steps = std::mem::take(&mut self.battle.steps).into();
                    self.ui = Ui::Play;
                    self.wait = 0;
                } else {
                    self.commit(Action::Swap(i), rng);
                }
                self.last_move = 0;
            }
            Ui::Play => {}
        }
    }

    pub fn debug(&self) -> String {
        format!(
            "{:?} cur {} focus {} wait {} queued {} mine {:?} foe {:?} hp {}",
            self.ui,
            self.cursor,
            self.battle.sides[0].focus,
            self.wait,
            self.steps.len(),
            self.battle.kin(0),
            self.battle.kin(1).name(),
            self.battle.kin(1).hp
        )
    }

    pub fn striking(&self) -> bool {
        self.strike.0 > 0
    }

    /// Which command screen is open (0 playing, 1 commands, 2 moves, 3 forced swap, 4 other) and the cursor.
    pub fn screen(&self) -> (u8, usize) {
        (
            match self.ui {
                Ui::Play => 0,
                Ui::Command => 1,
                Ui::Fight => 2,
                Ui::Swap(true) => 3,
                _ => 4,
            },
            self.cursor,
        )
    }

    pub fn tune(&self) -> Tune {
        match self.battle.foe {
            Foe::Wild | Foe::Trial(_) => Tune::Battle,
            Foe::Rare(_) => Tune::Hush,
            Foe::Boss => Tune::Hush,
            Foe::Keeper(k) => crate::story::tune(k),
        }
    }

    pub fn draw(&self, c: &mut Canvas, bag: &[i32; N_ITEMS], t: u64) {
        c.px.copy_from_slice(&self.backdrop);
        for s in [1usize, 0] {
            let o = &self.shown[s];
            if !o.visible {
                continue;
            }
            let n = SIZE[s];
            let (cx, by) = if s == 0 { (82, 176) } else { (252, 134) };
            let dir = if s == 0 { 1 } else { -1 };
            let lunge = if o.lunge > 0 {
                ((o.lunge as f32 / 14.0 * std::f32::consts::PI).sin() * 16.0) as i32
            } else {
                0
            };
            let shake = if o.flash > 0 { (o.flash % 4) - 2 } else { 0 };
            let bob = if o.sink == 0 && (t / 24 + s as u64) % 2 == 0 { 1 } else { 0 };
            let slide = o.enter * 6 * -dir;
            let (x, y) = (cx - n / 2 + dir * lunge + shake + slide, by - n + bob);
            c.ellipse(cx + slide, by - 4, n / 3, 5, INK, 0.3);
            let (mut tint, mut k) = (0xffffff, 0.0);
            if o.flash > 0 && o.flash / 3 % 2 == 0 {
                k = 0.75;
            }
            if o.aura.0 > 0 {
                tint = o.aura.1;
                k = 0.6 * o.aura.0 as f32 / 24.0;
            }
            if let (Some((lt, ln, ok)), 1) = (self.lamp, s) {
                tint = 0xffe9a0;
                k = if lt < 30 { 0.0 } else { 0.35 + 0.25 * (lt as f32 * 0.2).sin() };
                if ok && lt > 40 + ln as i32 * 32 {
                    k = 0.9;
                }
            }
            if o.sink > 0 {
                let r = (n - o.sink * 3).max(0);
                c.blit_fx(&o.sprite, x, y + n - r, s == 1, INK, (o.sink as f32 / 30.0).min(0.8), r);
            } else {
                c.blit_fx(&o.sprite, x, y, s == 1, tint, k.min(1.0), n);
            }
        }
        if self.strike.0 > 0 {
            let (k, s, ty) = self.strike;
            let (cx, cy) = if s == 0 { (82, 130) } else { (252, 96) };
            let r = (20 - k) as f32;
            for i in 0..10 {
                let an = i as f32 * 0.628 + r * 0.05;
                let (x, y) = (cx + (an.cos() * r * 2.2) as i32, cy + (an.sin() * r * 1.8) as i32);
                let z = 2 + k / 6;
                c.ellipse(x, y, z + 1, z + 1, ramp(ty.color(), 1), 1.0);
                c.ellipse(x, y, z, z, ramp(ty.color(), 3), 1.0);
            }
        }
        if let Some((lt, _, _)) = self.lamp {
            let q = (lt as f32 / 30.0).min(1.0);
            let (x, y) = (90 + (110.0 * q) as i32, 120 - ((q * std::f32::consts::PI).sin() * 40.0) as i32);
            let r = 16 + ((lt as f32 * 0.2).sin() * 4.0) as i32;
            c.ellipse(x, y, r + 8, r + 8, 0xffd86a, 0.18);
            c.ellipse(x, y, r, r, 0xffe9a0, 0.3);
            let (x, y) = (x * RES, y * RES);
            c.fine(x - 6, y - 22, 14, 4, INK);
            c.rounded(x - 13, y - 18, 28, 37, 9, INK);
            c.rounded(x - 11, y - 16, 24, 33, 8, 0xe88a4a);
            c.rounded(x - 7, y - 12, 16, 25, 6, 0xffc860);
            c.rounded(x - 4, y - 7, 10, 16, 4, 0xfffbe0);
            for i in 0..3 {
                c.fine(x - 11, y - 9 + i * 9, 24, 1, 0xc0663a);
            }
        }
        weather(c, self.sky, self.snow, t as i32, 360);
        if self.sky != Weather::Clear {
            let w = text_w(self.sky.name()) + 16;
            c.panel(W - w - 6, 8, w, 20);
            c.text(W - w + 2, 13, self.sky.name(), CREAM);
        }
        for s in 0..2 {
            let o = &self.shown[s];
            if !o.visible {
                continue;
            }
            let k = self.kin(s);
            let (x, y, w, h) = if s == 0 { (172, 132, 144, 45) } else { (6, 8, 144, 38) };
            c.panel(x, y, w, h);
            c.text(x + 8, y + 5, k.name(), CREAM);
            c.text_right(x + w - 8, y + 5, &format!("Lv{}", o.level), AMBER);
            c.hp_bar(x + 9, y + 19, w - 18, o.hp / k.max_hp() as f32);
            for i in 0..6 {
                c.pip(x + 11 + i * 7, y + 29, if i < o.focus { AMBER } else { 0x4a3f70 });
            }
            if o.mood != Status::Fine {
                c.text_right(x + w - 8, y + 25, o.mood.tag(), o.mood.color());
            } else if s == 0 {
                c.text_right(x + w - 8, y + 25, &format!("{}/{}", o.hp.round() as i32, k.max_hp()), CREAM);
            } else {
                draw_types(c, x + w - 8 - types_w(k.species()), y + 25, k.species());
            }
            if s == 0 {
                c.bar(x + 9, y + 37, w - 18, o.xp, 0x7fc8f0);
            }
        }
        // Under the foe: what a trick is doing, or what a Quiet Scarf can tell.
        let note = self.battle.trick.and_then(|t| (t.gauge)(&self.battle)).or_else(|| {
            (self.battle.reveal && self.battle.foe.wild()).then(|| {
                let k = self.battle.kin(1);
                (format!("{}, {}", TEMPERS[k.temper as usize].0, k.talent().info().0), -1.0)
            })
        });
        if let (Some((s, f)), true) = (note, self.shown[1].visible) {
            c.panel(6, 48, (text_w(&s) + 18).max(70), if f < 0.0 { 20 } else { 28 });
            c.text(14, 53, &s, CREAM);
            if f >= 0.0 {
                c.bar(14, 67, (text_w(&s) + 2).max(54), f.clamp(0.0, 1.0), 0xf0a040);
            }
        }
        c.panel(0, 180, W, 60);
        match self.ui {
            Ui::Play => {
                let mut left = self.typed;
                for (i, l) in self.message.iter().take(3).enumerate() {
                    let n = l.len().min(left);
                    left -= n;
                    c.text(12, 190 + i as i32 * 15, &l[..n], CREAM);
                }
            }
            Ui::Command => {
                c.text(12, 190, "What will", DIM);
                c.text(12, 205, &format!("{} do?", self.battle.kin(0).name()), CREAM);
                for (i, n) in ["Fight", "Brace", "Bag", "Kin", "Flee"].iter().enumerate() {
                    let (x, y) = (136 + (i as i32 % 3) * 60, 192 + (i as i32 / 3) * 20);
                    if i == self.cursor {
                        c.select(x - 4, y - 4, 56, 17);
                        c.text(x, y, ">", AMBER);
                    }
                    c.text(x + 9, y, n, if i == self.cursor { CREAM } else { DIM });
                }
            }
            Ui::Fight => {
                let k = self.battle.kin(0);
                for (i, &mi) in k.moves.iter().enumerate() {
                    let m = &MOVES[mi as usize];
                    let (x, y) = (8 + (i as i32 % 2) * 153, 185 + (i as i32 / 2) * 17);
                    if i == self.cursor {
                        c.select(x, y - 1, 150, 16);
                    }
                    c.chip(x + 4, y + 2, m.ty.color());
                    c.text(x + 14, y + 2, m.name, if self.battle.affordable(0, i) { CREAM } else { 0x7a6f98 });
                    for f in 0..self.battle.cost(0, m) {
                        c.pip(x + 143 - f * 7, y + 6, if f < self.battle.sides[0].focus { AMBER } else { RED });
                    }
                }
                let m = &MOVES[k.moves[self.cursor] as usize];
                c.text(12, 222, m.desc, DIM);
                if m.power > 0 {
                    c.text_right(310, 222, &format!("Pow {}", m.power), AMBER);
                    // How it will land: the match-up, a status reaction, and the weather.
                    let foe = self.battle.kin(1);
                    let (e, sky) = (foe.species().takes(m.ty), self.battle.sky.boost(m.ty));
                    let mut tag: Vec<&str> = vec![];
                    if e > 1.0 {
                        tag.push("Strong match-up")
                    } else if e < 1.0 {
                        tag.push("Weak match-up")
                    }
                    if reaction(foe.status, m.ty).is_some() {
                        tag.push("Reaction!")
                    }
                    if sky > 1.0 {
                        tag.push("Weather helps")
                    } else if sky < 1.0 {
                        tag.push("Weather hurts")
                    }
                    if !tag.is_empty() {
                        let s = tag.join(", ");
                        c.panel(2, 161, text_w(&s) + 16, 19);
                        c.text(
                            10,
                            165,
                            &s,
                            if e > 1.0 || (e == 1.0 && tag[0] != "Weather hurts") { AMBER } else { DIM },
                        );
                    }
                }
            }
            Ui::Bag => {
                c.panel(150, 66, 166, 112);
                if let Some(n) = self.battle.ration {
                    let s = format!("{n} left");
                    let w = text_w(&s) + 16;
                    c.panel(316 - w, 45, w, 20);
                    c.text(324 - w, 50, &s, if n > 0 { AMBER } else { RED });
                }
                for (i, it) in ITEMS.iter().enumerate().take(N_BATTLE) {
                    let y = 74 + i as i32 * 16;
                    if i == self.cursor {
                        c.select(155, y - 2, 156, 15);
                    }
                    c.text(162, y, it.name, if bag[i] > 0 { CREAM } else { 0x7a6f98 });
                    c.text_right(306, y, &format!("x{}", bag[i]), AMBER);
                }
                for (i, l) in wrap(ITEMS[self.cursor].desc, 296).iter().enumerate() {
                    c.text(12, 190 + i as i32 * 15, l, CREAM);
                }
            }
            Ui::Swap(f) => {
                draw_party(c, &self.battle.mine, self.cursor, if f { "Who shines next?" } else { "Swap with whom?" }, t)
            }
            Ui::Target(it) => {
                draw_party(c, &self.battle.mine, self.cursor, &format!("Use {} on whom?", ITEMS[it].name), t)
            }
        }
    }
}
