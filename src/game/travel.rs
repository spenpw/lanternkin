//! Getting from one thing to another through a fade: another map, a battle, a scene, the title screen.
use crate::battle::Foe;
use crate::engine::audio::Tune;
use crate::features::village::Play;
use crate::features::{candlewood, hooks};
use crate::game::{Game, Mode};
use crate::kin::Kin;
use crate::story::Show;
use crate::world::maps::{F_START, UP};

/// Frames for which the name of a place stays up.
const BANNER: i32 = 130;

pub(crate) enum Go {
    /// Map, x, y, facing.
    Warp(usize, i32, i32, u8),
    Fight(Foe, Vec<Kin>),
    EndFight,
    Ending,
    Title,
    /// A pastime.
    Play(usize),
    /// Back to the world from anything that hides it.
    Leave,
    Show(&'static Show),
    Wood(candlewood::Act),
}

impl Game {
    pub(crate) fn fade_to(&mut self, go: Go) {
        if self.fade.is_none() {
            self.fade = Some((0, Some(go)));
        }
    }

    /// The screen is dark, and what comes next takes the place of what was there.
    pub(super) fn go(&mut self, go: Go) {
        match go {
            Go::Warp(map, x, y, dir) => self.warp(map, (x, y), dir),
            Go::Fight(foe, theirs) => self.start_fight(foe, theirs),
            Go::EndFight => {
                if let Mode::Battle(arena) = std::mem::replace(&mut self.mode, Mode::World) {
                    self.end_fight(arena.battle);
                }
            }
            Go::Play(pastime) => {
                let play = Play::new(pastime, self.map, &self.party, self.difficulty == 0);
                self.synth.play(play.tune());
                self.mode = Mode::Play(Box::new(play));
            }
            Go::Wood(act) => {
                if let Some(inside) = self.wood_open(act) {
                    self.mode = Mode::Wood(Box::new(inside));
                }
            }
            Go::Show(show) => {
                if let Some(tune) = show.tune {
                    self.synth.play(tune);
                }
                self.mode = Mode::Show(show, 0);
            }
            Go::Leave => {
                self.mode = Mode::World;
                self.synth.play(self.this_map().tune);
                self.autosave();
            }
            Go::Ending => {
                self.mode = Mode::Ending(0);
                self.synth.play(Tune::Dawn);
            }
            Go::Title => {
                self.saved = Some(self.to_save());
                self.autosave();
                self.mode = Mode::Title(0);
                self.synth.play(Tune::Title);
            }
        }
    }

    fn warp(&mut self, map: usize, (x, y): (i32, i32), dir: u8) {
        let new = map != self.map || !self.in_world();
        (self.map, self.x, self.y, self.dir) = (map, x, y, dir);
        self.settle_pos();
        self.mode = Mode::World;
        self.grace = 5;
        (self.watch, self.challenger) = (0, None);
        self.pacers.clear();
        self.synth.play(self.this_map().tune);
        if new {
            self.banner = BANNER;
        }
        hooks::enter(self, new);
        hooks::arrive(self);
        hooks::time(self, 0);
        if new {
            hooks::news(self);
        }
        if self.flags[F_START] {
            self.autosave();
        }
    }

    /// Everyone is mended, and the player is back at the last hearth.
    pub(crate) fn go_home(&mut self) {
        self.mend_all();
        (self.map, self.x, self.y) = self.home;
        self.dir = UP;
        self.settle_pos();
        self.synth.play(self.this_map().tune);
        self.banner = BANNER;
        hooks::arrive(self);
    }

    pub(crate) fn mend_all(&mut self) {
        for kin in &mut self.party {
            kin.heal_full();
        }
    }
}
