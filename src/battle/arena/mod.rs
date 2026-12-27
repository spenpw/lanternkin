//! A battle on the screen. It plays back the `Step`s of each turn and collects the player's next command.
//!
//! `commands` is the menus below the picture, `drawing` the picture, `backdrop` the country and weather behind it.
mod backdrop;
mod commands;
mod drawing;

use crate::battle::*;
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::game::Pad;
use crate::kin;
use crate::world::maps::Biome;
pub use backdrop::weather;
use std::rc::Rc;

/// `wait` while a message is being read: the player's button ends it, not the clock.
const READING: i32 = 9999;

/// Where the kin of each place stands: its middle, its feet, and how wide it is drawn. The player's are nearer.
struct Stand {
    middle: i32,
    feet: i32,
    size: i32,
}

const fn stand(middle: i32, feet: i32, size: i32) -> Stand {
    Stand { middle, feet, size }
}

const ALONE: [Stand; 2] = [stand(82, 176, 96), stand(252, 134, 80)];
const PAIRED: [Stand; PLACES] = [stand(44, 178, 80), stand(202, 104, 64), stand(120, 170, 80), stand(270, 114, 64)];

fn stand_of(pair: bool, place: usize) -> &'static Stand {
    if pair {
        &PAIRED[place]
    } else {
        &ALONE[place % 2]
    }
}

/// One place as the player sees it, which lags behind the battle itself until the steps have been played.
struct Shown {
    at: usize,
    hp: f32,
    /// The HP the bar is moving to.
    goal: f32,
    focus: i32,
    mood: Status,
    visible: bool,
    level: u8,
    /// Glow towards the next level, from 0 to 1.
    xp: f32,
    sprite: Rc<Sprite>,
    // Frames left of each motion, except `sink`, which counts up. The aura has a color.
    flash: i32,
    aura: (i32, u32),
    lunge: i32,
    sink: i32,
    enter: i32,
}

impl Shown {
    fn new(battle: &Battle, side: usize) -> Self {
        let kin = battle.kin(side);
        Shown {
            at: battle.sides[side].at,
            hp: kin.hp as f32,
            goal: kin.hp as f32,
            focus: 2,
            mood: kin.status,
            visible: false,
            level: kin.level,
            xp: kin.xp as f32 / kin.xp_need() as f32,
            sprite: kin::art::finish(kin.kind as usize, stand_of(battle.pair, side).size, kin.gild),
            flash: 0,
            aura: (0, 0),
            lunge: 0,
            sink: 0,
            enter: 0,
        }
    }

    /// Another kin of the same side steps in.
    fn change(&mut self, kin: &Kin, size: i32) {
        (self.hp, self.goal, self.mood, self.level) = (kin.hp as f32, kin.hp as f32, kin.status, kin.level);
        self.xp = kin.xp as f32 / kin.xp_need() as f32;
        (self.visible, self.sink, self.enter) = (true, 0, 20);
        self.sprite = kin::art::finish(kin.kind as usize, size, kin.gild);
        if kin.gild {
            self.aura = (24, 0xffe9a0);
        }
    }

    fn animate(&mut self) {
        let pace = (self.goal - self.hp).abs().max(6.0) / 16.0;
        self.hp += (self.goal - self.hp).clamp(-pace, pace);
        self.flash = (self.flash - 1).max(0);
        self.aura.0 = (self.aura.0 - 1).max(0);
        self.lunge = (self.lunge - 1).max(0);
        self.enter = (self.enter - 1).max(0);
        if self.sink > 0 {
            self.sink += 1;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ui {
    /// The turn is being played back.
    Play,
    Command,
    Fight,
    /// Which of two foes the move in this slot is for.
    Aim(usize),
    Bag,
    /// Choosing another kin, which is a must when the last one guttered out.
    Swap(bool),
    /// One guttered out against a wild kin: send in another, or run.
    Fallen,
    /// Whom to use this item on.
    Target(usize),
}

/// A lantern held out: it swings over, flickers some times, and then either holds or doesn't.
#[derive(Clone, Copy)]
struct Lamp {
    age: i32,
    flickers: i32,
    holds: bool,
}

impl Lamp {
    /// When the last flicker is over.
    fn end(&self) -> i32 {
        40 + self.flickers * 32
    }
}

pub struct Arena {
    pub battle: Battle,
    ui: Ui,
    cursor: usize,
    last_command: usize,
    last_move: [usize; 2],
    /// The place that is waiting for its orders, and what has been settled for each so far, with anything taken from
    /// the bag for it.
    whose: usize,
    orders: [Option<(Action, Option<usize>)>; 2],
    steps: std::collections::VecDeque<Step>,
    message: Vec<String>,
    /// How many letters of the message have been written.
    typed: usize,
    wait: i32,
    shown: Vec<Shown>,
    backdrop: Vec<u32>,
    /// Frames left of a blow, whom it hits and of what type it is.
    strike: (i32, usize, Ty),
    lamp: Option<Lamp>,
    pub done: bool,
    /// The player's setting for quick text.
    fast: bool,
    sky: Weather,
    snow: bool,
}

impl Arena {
    pub fn new(mut battle: Battle, biome: Biome, fast: bool) -> Self {
        Arena {
            steps: std::mem::take(&mut battle.steps).into(),
            shown: (0..if battle.pair { PLACES } else { 2 }).map(|place| Shown::new(&battle, place)).collect(),
            battle,
            ui: Ui::Play,
            cursor: 0,
            last_command: 0,
            last_move: [0; 2],
            whose: PLAYER,
            orders: [None; 2],
            message: vec![],
            typed: 0,
            wait: 0,
            backdrop: backdrop::backdrop(biome),
            strike: (0, 0, Ty::Plain),
            lamp: None,
            done: false,
            fast,
            sky: Weather::Clear,
            snow: biome == Biome::Snow,
        }
    }

    /// The same place in this light.
    pub fn in_air(mut self, air: Rgb) -> Self {
        let mut c = Canvas { px: self.backdrop, org: (0, 0) };
        c.tint(air);
        self.backdrop = c.px;
        self
    }

    /// The kin a place shows, which may not be the one it has out by now.
    fn kin(&self, side: usize) -> &Kin {
        &self.battle.team(side)[self.shown[side].at]
    }

    pub fn tick(&mut self, pad: &Pad, bag: &mut [i32; N_ITEMS], rng: &mut Rng, synth: &mut Synth) {
        for shown in &mut self.shown {
            shown.animate();
        }
        self.strike.0 = (self.strike.0 - 1).max(0);
        self.swing_lamp(synth);
        if self.ui == Ui::Play {
            self.play(pad, synth);
        } else {
            self.command(pad, bag, rng, synth);
        }
    }

    fn swing_lamp(&mut self, synth: &mut Synth) {
        let Some(lamp) = &mut self.lamp else { return };
        lamp.age += 1;
        let hangs = lamp.age - 30;
        if hangs > 0 && hangs % 32 == 0 && hangs / 32 <= lamp.flickers {
            synth.sfx(Sfx::Flicker);
        }
        if lamp.holds && lamp.age == lamp.end() {
            synth.sfx(Sfx::Catch);
        }
    }

    /// Waits for the step on show to end, by itself or because the player has read it.
    fn play(&mut self, pad: &Pad, synth: &mut Synth) {
        if self.wait == READING {
            let total: usize = self.message.iter().map(|line| line.len()).sum();
            self.typed += if self.fast || pad.held(Pad::A) || pad.held(Pad::B) { 4 } else { 1 };
            let read = self.typed > total + if self.fast { 60 } else { 38 };
            if read || (self.typed >= total && (pad.hit(Pad::A) || pad.hit(Pad::B))) {
                self.wait = 0;
            }
        } else {
            self.wait -= 1;
        }
        if self.wait <= 0 {
            if self.lamp.is_some_and(|lamp| !lamp.holds) {
                self.lamp = None;
            }
            self.next_step(synth);
        }
    }

    /// Begins to show the next step. After the last one it is the player's turn, or the end.
    fn next_step(&mut self, synth: &mut Synth) {
        let Some(step) = self.steps.pop_front() else {
            if self.battle.over.is_some() {
                self.done = true;
            } else if self.battle.may_run() {
                self.open(Ui::Fallen, 0);
            } else if self.battle.need_swap {
                self.open(Ui::Swap(true), 0);
            } else {
                self.ask_for_orders();
            }
            return;
        };
        let pace = if self.fast { 2 } else { 1 };
        match step {
            Step::Say(message) => {
                self.message = wrap(&message, 296);
                self.typed = 0;
                self.wait = READING;
            }
            Step::Strike(side, target, ty) => {
                self.shown[side].lunge = 14;
                self.strike = (20, target, ty);
                self.wait = 16 / pace;
            }
            Step::Aura(side, color) => {
                self.shown[side].aura = (24, color);
                synth.sfx(Sfx::Flicker);
                self.wait = 20 / pace;
            }
            Step::Hp(side, hp) => {
                let lost = self.shown[side].goal - hp as f32;
                if lost > 0.0 {
                    self.shown[side].flash = 18;
                    let heavy = lost > self.kin(side).max_hp() as f32 * 0.35;
                    synth.sfx(if heavy { Sfx::Strong } else { Sfx::Hit });
                } else if lost < 0.0 {
                    synth.sfx(Sfx::Heal);
                }
                self.shown[side].goal = hp as f32;
                self.wait = if lost == 0.0 { 1 } else { 32 / pace };
            }
            Step::Focus(side, focus) => {
                self.shown[side].focus = focus;
                self.wait = 1;
            }
            Step::Mood(side, status) => {
                self.shown[side].mood = status;
                self.wait = 6;
            }
            Step::Faint(side) => {
                self.shown[side].sink = 1;
                synth.sfx(Sfx::Faint);
                self.wait = 34;
            }
            Step::Enter(side, at) => {
                self.shown[side].at = at;
                let size = stand_of(self.battle.pair, side).size;
                self.shown[side].change(&self.battle.team(side)[at], size);
                synth.sfx(Sfx::Door);
                self.wait = 22;
            }
            Step::Leave(side) => {
                self.shown[side].visible = false;
                self.wait = 1;
            }
            Step::Lantern(flickers, holds) => {
                let lamp = Lamp { age: 0, flickers: flickers as i32, holds };
                self.wait = lamp.end() + if holds { 30 } else { 0 };
                self.lamp = Some(lamp);
            }
            Step::Sky(sky) => {
                self.sky = sky;
                synth.sfx(Sfx::Flicker);
                self.wait = 12;
            }
            Step::Xp(side, part) => {
                self.shown[side].xp = part;
                self.wait = 14;
            }
            Step::Level(side, level) => {
                let shown = &mut self.shown[side];
                (shown.level, shown.xp, shown.aura) = (level, 0.0, (30, 0xffc14d));
                synth.sfx(Sfx::Level);
                self.wait = 26;
            }
        }
    }

    pub fn debug(&self) -> String {
        format!(
            "{:?} cur {} focus {} wait {} queued {} mine {:?} foe {:?} hp {}",
            self.ui,
            self.cursor,
            self.battle.sides[PLAYER].focus,
            self.wait,
            self.steps.len(),
            self.battle.kin(PLAYER),
            self.battle.kin(FOE).name(),
            self.battle.kin(FOE).hp
        )
    }

    pub fn striking(&self) -> bool {
        self.strike.0 > 0
    }

    /// Which command screen is open (0 playing, 1 commands, 2 moves, 3 forced swap, 4 other, 5 whom to aim at,
    /// 6 the next kin or run) and the cursor.
    pub fn screen(&self) -> (u8, usize) {
        let screen = match self.ui {
            Ui::Play => 0,
            Ui::Command => 1,
            Ui::Fight => 2,
            Ui::Swap(true) => 3,
            Ui::Aim(_) => 5,
            Ui::Fallen => 6,
            _ => 4,
        };
        (screen, self.cursor)
    }

    /// The place that waits for its orders.
    pub fn whose(&self) -> usize {
        self.whose
    }

    pub fn tune(&self) -> Tune {
        match self.battle.foe {
            Foe::Wild | Foe::Trial(_) | Foe::Window(_) => Tune::Battle,
            Foe::Rare(_) | Foe::Boss => Tune::Hush,
            Foe::Keeper(who) => crate::story::tune(who),
        }
    }
}
