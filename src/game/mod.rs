//! Game state, overworld, story events, menus and saving. Platform-independent:
//! call `tick(buttons)` 60 times a second, then show `cv.px` and pull audio from `synth`.
use dialog::Dialog;
mod blaze;
mod dialog;
mod drawing;
mod ending;
mod events;
mod favours;
mod fights;
mod places;
mod saving;
mod talking;
mod testing;
mod title;
mod travel;
mod walking;
pub use crate::engine::pad::Pad;
use crate::menus::Menu;
pub use events::Ev;
pub(crate) use travel::Go;

use crate::battle::arena::Arena;
use crate::battle::*;
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::features::bicycle;
use crate::features::candlewood;
use crate::features::gather;
use crate::features::leaf;
use crate::features::lessons;
use crate::features::puzzle::Live;
use crate::features::rekindle;
use crate::features::skills;
use crate::features::village::{Gain, Play, Village};
use crate::platform::host::Host;
use crate::story::{self, Show};
use crate::world::maps::*;
use crate::world::tiles::Props;
use crate::world::worldmap;
use std::collections::VecDeque;

pub(crate) enum Mode {
    Title(usize),
    World,
    Battle(Box<Arena>),
    Ending(i32),
    Play(Box<Play>),
    Show(&'static Show, i32),
    Wood(Box<candlewood::Inside>),
}

pub struct Game {
    pub cv: Canvas,
    pub synth: Synth,
    /// Set whenever progress should be written to storage. The shell answers with `save_done`.
    pub save_out: Option<String>,
    pub host: Host,
    pub quit: bool,
    /// Tests turn this off to run the rules without rendering.
    pub drawing: bool,
    pub flags: [bool; N_FLAGS],
    pub map: usize,
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    pub party: Vec<Kin>,
    pub lodge: Vec<Kin>,
    pub bag: [i32; N_ITEMS],
    /// Loose charms by kind, crafting materials, and favours as (state, count): 0 unasked, 1 under way, 2 done.
    pub charms: [i32; N_CHARMS],
    pub mats: [i32; 4],
    pub quests: [(u8, i32); N_QUESTS],
    /// Best round reached in the endless trial.
    pub trial: u32,
    pub village: Village,
    /// Keepers who will want a rematch, and when.
    pub embers: rekindle::Embers,
    pub gathering: gather::Gathering,
    /// Prizes taken for filling the journal.
    pub leaf: [bool; leaf::N],
    pub wood: candlewood::Wood,
    /// Lessons owned.
    pub lessons: [bool; lessons::N],
    /// 0 gentle, 1 standard, 2 fierce.
    pub level: u8,
    pub coins: i32,
    pub seen: Vec<bool>,
    pub friend: Vec<bool>,
    /// Maps visited so far, for the map screen.
    pub been: Vec<bool>,
    pub rng: Rng,
    pub ticks: u64,
    pub puzzle: Live,
    pub story: story::State,
    /// Hedges cut, rocks broken and hidden things found, by number: see skills.rs.
    pub cleared: Vec<bool>,
    /// The bicycle, and whether walking runs: see bicycle.rs.
    pub wheels: bicycle::Wheels,
    pub(crate) home: (usize, i32, i32),
    pub(crate) from: (i32, i32),
    pub(crate) prog: i32,
    pub(crate) step: i32,
    pub(crate) turn_wait: i32,
    pub(crate) tail: (i32, i32, u8),
    pub(crate) tail_from: (i32, i32),
    pub(crate) grace: i32,
    pub(crate) fast_text: bool,
    pub(crate) pad: Pad,
    pub(crate) mode: Mode,
    pub(crate) menu: Vec<Menu>,
    pub(crate) ev: VecDeque<Ev>,
    pub(crate) dlg: Option<Dialog>,
    pub(crate) fade: Option<(i32, Option<Go>)>,
    pub(crate) banner: i32,
    pub(crate) toast: (i32, String),
    pub(crate) saved: Option<String>,
    pub(crate) ground: [Sprite; 2],
    /// The map it shows, and which conditional things were there.
    pub(crate) ground_map: (usize, u64),
    pub(crate) props: Props,
    pub(crate) people: Vec<(Look, [[Sprite; 3]; 3])>,
    pub(crate) chart: worldmap::Chart,
}

pub(crate) const N_CHARMS: usize = CHARMS.len();
pub(crate) const N_QUESTS: usize = QUESTS.len();

impl Game {
    pub fn new(seed: u64, save: Option<&str>) -> Self {
        let mut g = Game {
            cv: Canvas::new(),
            synth: Synth::new(),
            save_out: None,
            host: Host::default(),
            quit: false,
            drawing: true,
            flags: [false; N_FLAGS],
            map: WICK,
            x: 6,
            y: 9,
            dir: DOWN,
            party: vec![],
            lodge: vec![],
            bag: std::array::from_fn(|i| [2, 0, 0, 0, 3].get(i).copied().unwrap_or(0)),
            charms: [0; N_CHARMS],
            mats: [0; 4],
            quests: [(0, 0); N_QUESTS],
            trial: 0,
            village: Village::new(seed),
            embers: Default::default(),
            gathering: Default::default(),
            leaf: [false; leaf::N],
            wood: Default::default(),
            lessons: [false; lessons::N],
            level: 1,
            coins: 200,
            seen: vec![false; SPECIES.len()],
            friend: vec![false; SPECIES.len()],
            been: (0..MAPS.len()).map(|m| m == WICK).collect(),
            rng: Rng(seed | 1),
            ticks: 0,
            puzzle: Live::default(),
            story: Default::default(),
            cleared: vec![false; skills::N_NOOKS],
            wheels: Default::default(),
            home: (LODGE, 7, 7),
            from: (6, 9),
            prog: 0,
            step: 0,
            turn_wait: 0,
            tail: (6, 9, DOWN),
            tail_from: (6, 9),
            grace: 6,
            fast_text: false,
            pad: Pad::default(),
            mode: Mode::Title(0),
            menu: vec![],
            ev: VecDeque::new(),
            dlg: None,
            fade: None,
            banner: 0,
            toast: (0, String::new()),
            saved: save.map(|s| s.to_string()),
            ground: [Sprite { w: 0, h: 0, px: vec![] }, Sprite { w: 0, h: 0, px: vec![] }],
            ground_map: (999, 0),
            props: Props::new(),
            people: vec![],
            chart: Default::default(),
        };
        g.flags[F_ALWAYS] = true;
        if let Some(s) = save {
            if !g.load(s) {
                g.saved = None;
            }
        }
        g.synth.play(Tune::Title);
        g
    }

    pub fn in_battle(&self) -> bool {
        matches!(self.mode, Mode::Battle(_))
    }

    pub fn arena(&self) -> Option<&Arena> {
        if let Mode::Battle(a) = &self.mode {
            Some(a)
        } else {
            None
        }
    }

    pub fn pastime(&self) -> Option<&Play> {
        if let Mode::Play(a) = &self.mode {
            Some(a)
        } else {
            None
        }
    }

    pub(crate) fn banner_gone(&self) -> bool {
        self.banner == 0
    }

    pub fn in_wood(&self) -> Option<&candlewood::Inside> {
        if let Mode::Wood(i) = &self.mode {
            Some(i)
        } else {
            None
        }
    }

    pub fn in_world(&self) -> bool {
        matches!(self.mode, Mode::World)
    }

    pub fn idle(&self) -> bool {
        self.in_world()
            && self.menu.is_empty()
            && self.ev.is_empty()
            && self.dlg.is_none()
            && self.fade.is_none()
            && self.prog == 0
    }

    pub fn tick(&mut self, buttons: u16) {
        self.ticks += 1;
        self.pad.feed(buttons);
        if let Some((t, go)) = self.fade.take() {
            if t == 16 {
                if let Some(g) = go {
                    self.go(g);
                }
                self.fade = Some((17, None));
            } else if t < 32 {
                self.fade = Some((t + 1, go));
            }
            self.veil();
            self.draw();
            return;
        }
        let p = self.pad.clone();
        let was = match &self.mode {
            Mode::Title(_) => 0,
            Mode::World => 1,
            Mode::Battle(_) => 2,
            Mode::Ending(_) => 3,
            Mode::Play(_) => 4,
            Mode::Show(..) => 5,
            Mode::Wood(_) => 6,
        };
        match was {
            0 => self.title(&p),
            2 => {
                let mut done = false;
                if let Mode::Battle(a) = &mut self.mode {
                    a.tick(&p, &mut self.bag, &mut self.rng, &mut self.synth);
                    done = a.done;
                }
                if done {
                    self.fade_to(Go::EndFight);
                }
            }
            3 => {
                if let Mode::Ending(t) = &mut self.mode {
                    *t += if p.held(Pad::A) { 4 } else { 1 };
                    if *t > 1900 {
                        self.fade_to(Go::Title);
                    }
                }
            }
            4 => {
                let got = if let Mode::Play(a) = &mut self.mode {
                    a.tick(&p, &mut self.village, &mut self.rng, &mut self.synth)
                } else {
                    vec![]
                };
                for g in got {
                    self.gain(g);
                }
            }
            5 => {
                if let Mode::Show(s, t) = &mut self.mode {
                    *t += if p.held(Pad::A) { 4 } else { 1 };
                    if *t >= s.len {
                        *t = s.len;
                        self.fade_to(Go::Leave);
                    }
                }
            }
            6 => {
                if let Mode::Wood(mut i) = std::mem::replace(&mut self.mode, Mode::World) {
                    self.wood_tick(&mut i, &p);
                    self.mode = Mode::Wood(i);
                }
            }
            _ => self.world(&p),
        }
        self.veil();
        self.draw();
    }

    /// The music is held back until this place's light is back.
    fn veil(&mut self) {
        let on = !self.flags[self.m().lit_by];
        self.synth.veil(on);
    }

    fn gain(&mut self, g: Gain) {
        match g {
            Gain::Coins(n) => self.coins += n,
            Gain::Mat(m) => self.mats[m] = (self.mats[m] + 1).min(999),
            Gain::Item(i) => self.bag[i] = (self.bag[i] + 1).min(99),
            Gain::Save => self.autosave(),
            Gain::Wild(k) => {
                self.synth.sfx(Sfx::Alert);
                self.fade_to(Go::Fight(Foe::Wild, vec![k]))
            }
            Gain::Leave => self.fade_to(Go::Leave),
        }
    }
}
