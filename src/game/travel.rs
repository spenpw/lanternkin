//! Getting from one thing to another through a fade: another map, a battle, a scene, the title screen.

use crate::battle::arena::Arena;
use crate::battle::{Battle, Foe};
use crate::data::Weather;
use crate::engine::audio::Tune;
use crate::features::candlewood;
use crate::features::village::Play;
use crate::game::{Game, Mode};
use crate::kin::Kin;
use crate::story;
use crate::story::Show;
use crate::world::maps::{Biome, F_BEACON, F_START, UP};

pub(crate) enum Go {
    Warp(usize, i32, i32, u8),
    Fight(Foe, Vec<Kin>),
    EndFight,
    Ending,
    Title,
    Play(usize),
    Leave,
    Show(&'static Show),
    Wood(candlewood::Act),
}

impl Game {
    pub(crate) fn fade_to(&mut self, g: Go) {
        if self.fade.is_none() {
            self.fade = Some((0, Some(g)));
        }
    }

    pub(super) fn go(&mut self, g: Go) {
        match g {
            Go::Warp(m, x, y, d) => {
                let new = m != self.map || !self.in_world();
                (self.map, self.x, self.y, self.dir) = (m, x, y, d);
                self.settle_pos();
                self.mode = Mode::World;
                self.grace = 5;
                self.synth.play(self.m().tune);
                if new {
                    self.banner = 130;
                }
                self.wheels_arrive();
                self.arrived(new);
                self.wood_arrived();
                story::arrive(self);
                self.gather();
                if new {
                    self.gather_news();
                    self.relit_news();
                    if self.toast.0 == 0 {
                        self.leaf_news();
                    }
                }
                if self.flags[F_START] {
                    self.autosave();
                }
            }
            Go::Fight(foe, theirs) => {
                for k in &theirs {
                    self.seen[k.sp as usize] = true;
                }
                let open_air = matches!(
                    self.m().biome,
                    Biome::Meadow | Biome::Shore | Biome::Forest | Biome::Orchard | Biome::Night | Biome::Star
                );
                let duel = foe.flag().and_then(story::duel);
                let sky = match duel.and_then(|d| d.sky).unwrap_or_else(|| story::sky(self.map)) {
                    w if duel.is_some_and(|d| d.sky.is_some()) => w,
                    Weather::Clear if open_air && self.flags[F_BEACON] && self.rng.pct(15) => {
                        [Weather::Sun, Weather::Rain, Weather::Gale][self.rng.below(3) as usize]
                    }
                    w => w,
                };
                let mut b = Battle::under(sky, foe, std::mem::take(&mut self.party), theirs);
                b.edge = self.level as i32 * 15 - 15 + self.rematch_edge(foe);
                story::ready(self, &mut b);
                let a = Arena::new(b, self.m().biome, self.fast_text);
                self.synth.play(a.tune());
                self.mode = Mode::Battle(Box::new(a));
            }
            Go::EndFight => {
                let Mode::Battle(a) = std::mem::replace(&mut self.mode, Mode::World) else {
                    return;
                };
                self.end_fight(a.b);
            }
            Go::Play(n) => {
                let a = Play::new(n, self.map, &self.party, self.level == 0);
                self.synth.play(a.tune());
                self.mode = Mode::Play(Box::new(a));
            }
            Go::Leave => {
                self.mode = Mode::World;
                self.synth.play(self.m().tune);
                self.autosave();
            }
            Go::Show(s) => {
                if let Some(t) = s.tune {
                    self.synth.play(t);
                }
                self.mode = Mode::Show(s, 0);
            }
            Go::Wood(a) => {
                if let Some(i) = self.wood_open(a) {
                    self.mode = Mode::Wood(Box::new(i));
                }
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

    /// Everyone is mended, and the player is back at the last hearth.
    pub(crate) fn go_home(&mut self) {
        for k in &mut self.party {
            k.heal_full();
        }
        (self.map, self.x, self.y) = self.home;
        self.dir = UP;
        self.settle_pos();
        self.synth.play(self.m().tune);
        self.banner = 130;
        story::arrive(self);
    }
}
