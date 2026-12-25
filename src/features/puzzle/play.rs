//! How puzzle pieces meet the rest of the game: pushing, touching, and what follows.
use super::*;
use crate::battle::Foe;
use crate::data::{Prize, SPECIES};
use crate::engine::audio::Sfx;
use crate::game::{Event, Game, Go};
use crate::kin::Kin;
use crate::world::maps::{F_NONE, UP};

pub enum Act {
    Ring,
    Light(usize),
}

/// How puzzles meet the rest of the game. `game.rs` calls these.
impl Game {
    /// Runs every frame in the overworld: motion, landing boulders, and noticing a solved room.
    pub(crate) fn puzzle_frame(&mut self) {
        let l = &mut self.puzzle;
        if l.parts.is_empty() {
            return;
        }
        l.flash = (l.flash - 1).max(0);
        l.note_taken(&self.flags);
        if self.stride == 0 {
            if let Some(r) = l.roll.take() {
                if let Some(i) = l.st.at.iter().position(|b| *b == r.to) {
                    l.spin[i] = crate::features::puzzle::art::rolled(r.spin, r.d, 1.0);
                }
                (l.lean, l.lean_at) = (LEAN - 3, self.ticks);
                if r.falls {
                    self.synth.sfx(Sfx::Thud);
                } else if l.part_at(r.to.0, r.to.1).is_some() {
                    self.synth.sfx(Sfx::Clunk);
                }
            }
        }
        for i in 0..l.parts.len() {
            let g = l.goal(i);
            l.ease[i] += (g - l.ease[i]).signum();
        }
        if l.shown < l.rays.len() {
            let to = (l.shown + 3).min(l.rays.len());
            for k in l.shown..to {
                let r = l.rays[k];
                if !r.out && matches!(l.part_at(r.x, r.y).map(|i| l.parts[i].2), Some(Crystal)) {
                    self.synth.sfx(Sfx::Chime);
                }
            }
            l.shown = to;
        }
        if !l.dirty || l.roll.is_some() || l.shown < l.rays.len() {
            return;
        }
        l.dirty = false;
        if let Some(r) = l.solve() {
            l.flash = 50;
            if ROOMS[r].flag != F_NONE {
                self.flags[ROOMS[r].flag] = true;
            }
            self.synth.sfx(Sfx::Solve);
            self.toast = (150, "The way is open!".into());
            self.autosave();
        }
    }

    /// Leaning on a boulder for a moment moves it. True once it has given way.
    pub(crate) fn lean(&mut self, x: i32, y: i32, d: u8) -> bool {
        let l = &mut self.puzzle;
        if !l.can_push(x, y, d) {
            return false;
        }
        if self.ticks > l.lean_at + 1 {
            l.lean = 0;
        }
        (l.lean, l.lean_at) = (l.lean + 1, self.ticks);
        if l.lean < LEAN {
            return false;
        }
        l.push(x, y, d);
        self.synth.sfx(Sfx::Roll);
        true
    }
    pub(crate) fn touch_piece(&mut self, x: i32, y: i32) {
        let me = (self.x, self.y);
        let l = &mut self.puzzle;
        let done = l.done_at(x, y);
        if l.st.at.contains(&(x, y)) {
            return self.say(if done {
                "A round stone, settled for good."
            } else {
                "A round stone, as high as your chest. Lean on it and it rolls."
            });
        }
        let Some(i) = l.part_at(x, y) else { return };
        match l.parts[i].2 {
            Boulder | Plate => {}
            Pit => self.say("A deep hole, too wide to jump. Something big and round would fill it nicely."),
            Gate(0, _) => self.say("A lantern is worked into the bars. This gate opens when the room is put right."),
            Gate(m, _) => self
                .say(&format!("The gate wears a {} mark. A lever with the same mark will move it.", MARKS[m as usize])),
            Lever(_) | Wheel | Mirror(..) if done => self.say("It has done its work, and won't move again."),
            Lever(_) => {
                if l.turn(i, me) {
                    self.synth.sfx(Sfx::Clunk);
                } else {
                    self.say("The lever sticks. You're standing in a gateway.");
                }
            }
            Wheel => {
                l.turn(i, me);
                self.synth.sfx(Sfx::Clunk);
            }
            Mirror(..) => {
                l.turn(i, me);
                self.synth.sfx(Sfx::Turn);
            }
            Lamp(_) => self.say("An old lens-lamp. Nobody has filled it in a hundred years, and it hasn't noticed."),
            Prism => self.say("A prism. Light that enters it leaves to both sides."),
            Crystal => {
                let s = if l.wants(i) {
                    "The crystal hums, full of light."
                } else {
                    "A dull crystal, waiting for light."
                };
                self.say(s)
            }
            Bowl(_, _, s) if l.burning(i) => self.say(&format!("{s} It burns brightly.")),
            Bowl(_, _, s) => {
                self.events.push_back(Event::Ask(format!("{s} Light it?"), vec![Event::Puzzle(Act::Light(i))]))
            }
            Bell if done => self.say("The bell gives a soft, contented hum. All is well here."),
            Bell => self.events.push_back(Event::Ask(
                "A bronze bell. Ring it, and put this room back as it was?".into(),
                vec![Event::Puzzle(Act::Ring)],
            )),
            Tablet(s) => self.say(s),
            Chest(..) if l.gone(i) => self.say("Empty, but for a pressed flower."),
            Chest(f, loot) => {
                self.flags[f] = true;
                self.synth.sfx(Sfx::Door);
                for p in loot {
                    self.events.push_back(match *p {
                        Prize::Item(it, n) => Event::Give(it, n),
                        Prize::Charm(c) => Event::Charm(c),
                    });
                }
            }
            Friend(kind, level, f) => {
                if !self.party.iter().any(|k| k.alive()) {
                    return;
                }
                self.say(&format!(
                    "{} shines like polished brass. It has kept this hall for a long, long time.",
                    SPECIES[kind as usize].name
                ));
                let mut k = Kin::wild(kind, level, &mut self.rng);
                k.gild = true;
                for g in &mut k.gift {
                    *g = (*g).max(9);
                }
                k.hp = k.max_hp();
                self.events.push_back(Event::Fight(Foe::Rare(f), vec![k]));
            }
        }
    }
    pub(crate) fn puzzle_act(&mut self, a: Act) {
        match a {
            Act::Ring => {
                self.synth.sfx(Sfx::Bell);
                // Arriving again rebuilds every unsolved room and picks the safe spot.
                self.fade_to(Go::Warp(self.map, self.x, self.y, UP));
            }
            Act::Light(i) => {
                if self.puzzle.light(i) {
                    self.synth.sfx(Sfx::Flicker);
                } else {
                    self.synth.sfx(Sfx::Faint);
                    self.say("The flames lean together, whisper, and go out. That wasn't the order.");
                }
            }
        }
    }
}

/// Frames of leaning before a boulder gives way.
const LEAN: i32 = 8;
const MARKS: [&str; 4] = ["lantern", "red ring", "blue diamond", "green triangle"];
