//! A meeting with one shy kin: when it looks, what scares it, and what wins it over.
use super::*;

// ---------------------------------------------------------------------------- the meeting
/// Screen positions of a meeting, in logical pixels.
pub const HOME: f32 = 252.0;

/// The flame's bright circle: no shy kin can bear to be inside it.
pub const POOL: f32 = 112.0;

/// Near enough to offer the light.
pub const REACH: f32 = 60.0;

/// Fright shows from here on, and at a hundred the kin runs.
pub const AFRAID: f32 = 45.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mind {
    /// Looking away, at its supper.
    Busy,
    /// Its head is up: it will look round in a moment.
    Heed,
    Look,
    /// Coming for food it likes, and eating it.
    Come,
    Eat,
}

/// What it shows. Everything a player needs to know is in here and in where the two of them stand.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mood {
    Busy,
    Heed,
    Look,
    Dazzled,
    Afraid,
    Coming,
    Eating,
    Fond,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blame {
    Moved,
    Glare,
    Flash,
    TooSoon,
    Ran,
}

impl Blame {
    pub fn why(self) -> &'static str {
        match self {
            Blame::Moved => "It saw you move. Stand still when it looks.",
            Blame::Glare => "The flame was too bright so close to it.",
            Blame::Flash => "The light flared up when it wasn't looking.",
            Blame::TooSoon => "It didn't know your light well enough yet.",
            Blame::Ran => "It heard you running.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    Won,
    Bolted,
    Left,
}

/// Food on the ground: which, where, and whether it has been turned down.
pub struct Morsel {
    pub kind: usize,
    pub x: f32,
    pub refused: bool,
}

pub struct Meeting {
    /// Index into SHY, and the kin itself.
    pub who: usize,
    pub kin: Kin,
    pub me: f32,
    pub it: f32,
    pub mind: Mind,
    pub left: i32,
    pub span: i32,
    pub fright: f32,
    pub sparks: i32,
    pub morsel: Option<Morsel>,
    pub ate: bool,
    pub moving: i32,
    /// Which food is on top of the pouch.
    pub pick: usize,
    pub done: Option<End>,
    pub t: i32,
    /// Whether this look has been spoiled or has already lit a spark, and frames since the last spark.
    spoiled: bool,
    sparked: bool,
    pub glint: i32,
    again: bool,
    edge: i32,
    blame: [f32; 5],
    /// 0 gentle, 1 standard, 2 fierce.
    difficulty: u8,
    rng: Rng,
}

impl Meeting {
    pub fn new(who: usize, kin: Kin, near: bool, level: u8, seed: u64) -> Meeting {
        let mut rng = Rng(seed | 1);
        for _ in 0..4 {
            rng.next();
        }
        let mut m = Meeting {
            who,
            kin,
            me: if near { 84.0 } else { 46.0 },
            it: HOME,
            mind: Mind::Busy,
            left: 0,
            span: 1,
            fright: 0.0,
            sparks: 0,
            morsel: None,
            ate: false,
            moving: 0,
            pick: 0,
            done: None,
            t: 0,
            spoiled: false,
            sparked: false,
            glint: 999,
            again: false,
            edge: 0,
            blame: [0.0; 5],
            difficulty: level,
            rng,
        };
        m.turn(Mind::Busy);
        m
    }

    pub fn shy(&self) -> &'static Shy {
        &SHY[self.who]
    }

    pub fn gap(&self) -> f32 {
        self.it - self.me
    }

    fn nerve(&self) -> f32 {
        self.shy().nerve * [0.7, 1.0, 1.2][self.difficulty.min(2) as usize]
    }

    fn warn(&self) -> i32 {
        self.shy().warn * [14, 10, 9][self.difficulty.min(2) as usize] / 10
    }

    fn turn(&mut self, m: Mind) {
        let (s, warn) = (self.shy(), self.warn());
        let mut between = |r: (i32, i32)| r.0 + self.rng.below((r.1 - r.0 + 1) as u32) as i32;
        let n = match m {
            Mind::Busy if self.again => 34 + between((0, 16)),
            Mind::Busy => between(s.busy),
            Mind::Heed => warn,
            Mind::Look => between(s.look),
            Mind::Come => 0,
            Mind::Eat => 210,
        };
        if m == Mind::Look {
            (self.spoiled, self.sparked) = (false, false);
        }
        (self.mind, self.left, self.span) = (m, n, n.max(1));
    }

    fn scare(&mut self, by: f32, why: Blame) {
        let by = by * self.nerve();
        self.fright += by;
        self.blame[why as usize] += by;
    }

    /// What frightened it most.
    pub fn blame(&self) -> Blame {
        let all = [Blame::Moved, Blame::Glare, Blame::Flash, Blame::TooSoon, Blame::Ran];
        all.into_iter()
            .max_by(|a, b| self.blame[*a as usize].total_cmp(&self.blame[*b as usize]))
            .unwrap_or(Blame::Moved)
    }

    pub fn mood(&self, shaded: bool) -> Mood {
        if self.done == Some(End::Won) {
            return Mood::Fond;
        }
        if self.fright >= AFRAID {
            return Mood::Afraid;
        }
        if !shaded && self.gap() < POOL {
            return Mood::Dazzled;
        }
        match self.mind {
            Mind::Busy => Mood::Busy,
            Mind::Heed => Mood::Heed,
            Mind::Look => Mood::Look,
            Mind::Come => Mood::Coming,
            Mind::Eat => Mood::Eating,
        }
    }

    fn spark(&mut self, synth: &mut Synth) {
        if self.sparks < self.shy().need {
            self.sparks += 1;
            self.glint = 0;
            synth.sfx(Sfx::Chime);
        }
    }

    /// One frame. `shaded` is the flame, which the whole visit shares.
    pub fn tick(&mut self, pad: &Pad, shaded: &mut bool, food: &mut [i32; 3], synth: &mut Synth) {
        if self.done.is_some() {
            return;
        }
        self.t += 1;
        self.glint = (self.glint + 1).min(999);
        if pad.hit(Pad::A) {
            self.shade(shaded, synth);
        }
        if self.done.is_none() {
            self.reach_for_food(pad, food, synth);
            let moved = self.tread(pad, *shaded);
            if self.done.is_none() {
                self.stir(moved, *shaded, synth);
            }
        }
    }

    /// A covers the flame or bares it. Bared at the right moment, it wins the kin over. At any other it frightens it.
    fn shade(&mut self, shaded: &mut bool, synth: &mut Synth) {
        *shaded = !*shaded;
        synth.sfx(if *shaded { Sfx::Puff } else { Sfx::Flicker });
        if *shaded || self.gap() >= POOL {
            return;
        }
        let ready = self.sparks >= self.shy().need;
        if self.gap() <= REACH && self.mind == Mind::Look {
            if ready && self.fright < AFRAID {
                self.done = Some(End::Won);
            } else if ready {
                self.scare(30.0, Blame::Flash);
            } else {
                self.scare(42.0, Blame::TooSoon);
            }
        } else if self.gap() <= REACH + 20.0 {
            self.scare(38.0, Blame::Flash);
        } else {
            self.scare(12.0, Blame::Glare);
        }
    }

    /// Up and down turn the pouch over, and B sets something down.
    fn reach_for_food(&mut self, pad: &Pad, food: &mut [i32; 3], synth: &mut Synth) {
        let turn = pad.hit(Pad::DOWN) as usize + 2 * pad.hit(Pad::UP) as usize;
        if turn > 0 {
            self.pick = (self.pick + turn) % 3;
            synth.sfx(Sfx::Blip);
        }
        if !pad.hit(Pad::B) {
            return;
        }
        // One helping at a time, set down where it won't have to come right up to you.
        let room = self.morsel.as_ref().is_none_or(|morsel| morsel.refused) && self.gap() > 96.0;
        if food[self.pick] == 0 || !room || self.mind == Mind::Come {
            return synth.sfx(Sfx::Bump);
        }
        food[self.pick] -= 1;
        self.morsel = Some(Morsel { kind: self.pick, x: self.me + 34.0, refused: false });
        synth.sfx(Sfx::Thud);
        if self.mind == Mind::Look {
            self.scare(22.0, Blame::Moved);
            self.spoiled = true;
        }
    }

    /// Left and right walk, slowly in the dark, where you have to feel your way. True if that got anywhere.
    fn tread(&mut self, pad: &Pad, shaded: bool) -> bool {
        let dir = pad.held(Pad::RIGHT) as i32 - pad.held(Pad::LEFT) as i32;
        let pace = if shaded { 0.32 } else { 0.52 };
        let old = self.me;
        self.me = (self.me + dir as f32 * pace).clamp(22.0, (self.it - 46.0).max(22.0));
        let moved = self.me != old;
        self.moving = if moved { self.moving + 1 } else { 0 };
        self.edge = if dir < 0 && !moved { self.edge + 1 } else { 0 };
        if self.edge > 36 {
            self.done = Some(End::Left);
        }
        moved
    }

    /// The kin's own moment: what it is doing, and how all this makes it feel.
    fn stir(&mut self, moved: bool, shaded: bool, synth: &mut Synth) {
        self.left -= 1;
        let glare = !shaded && self.gap() < POOL;
        match self.mind {
            Mind::Busy if self.left <= 0 => {
                self.turn(Mind::Heed);
                synth.sfx(Sfx::Blip);
            }
            Mind::Busy => self.smell(shaded),
            Mind::Heed => {
                if self.left <= 0 {
                    self.turn(Mind::Look);
                }
            }
            Mind::Look => self.look(moved, !shaded && !glare, synth),
            Mind::Come => {
                let Some(food) = self.morsel.as_ref().map(|morsel| morsel.x + 30.0) else {
                    return self.turn(Mind::Busy);
                };
                // It won't walk into the light, and it stops if you stir.
                if moved || !shaded && food - self.me < POOL {
                    self.turn(Mind::Heed);
                    synth.sfx(Sfx::Blip);
                } else {
                    self.it = (self.it - 0.7).max(food);
                    if self.it <= food {
                        self.turn(Mind::Eat);
                    }
                }
            }
            Mind::Eat => {
                self.fright -= 0.25;
                if self.left == self.span / 2 && !self.ate {
                    self.ate = true;
                    self.spark(synth);
                }
                if self.left <= 0 {
                    self.morsel = None;
                    self.again = false;
                    self.turn(Mind::Heed);
                    synth.sfx(Sfx::Blip);
                }
            }
        }
        if glare {
            if self.t % 16 == 0 {
                synth.sfx(Sfx::Flicker);
            }
            self.scare(0.5, Blame::Glare);
        } else if !(moved && self.mind == Mind::Look) {
            self.fright -= if shaded { 0.16 } else { 0.09 };
        }
        self.fright = self.fright.max(0.0);
        if self.fright >= 100.0 {
            self.done = Some(End::Bolted);
        }
    }

    /// It looks straight at you. A light that keeps still, and its distance, lights a spark in it.
    fn look(&mut self, moved: bool, gentle_light: bool, synth: &mut Synth) {
        let passed = self.span - self.left;
        // A fifth of a second's grace, on top of the warning.
        if moved && passed > 12 {
            self.scare(1.5, Blame::Moved);
            self.spoiled = true;
        }
        let calm = !self.spoiled && self.fright < AFRAID;
        if !self.sparked && calm && gentle_light && passed > self.span * 6 / 10 {
            self.sparked = true;
            self.spark(synth);
        }
        if self.left <= 0 {
            self.again = !self.again && self.rng.pct(self.shy().twice);
            self.turn(Mind::Busy);
        }
    }

    /// Busy, with food on the ground: it either comes for it or makes a face.
    fn smell(&mut self, shaded: bool) {
        if self.span - self.left < 24 || self.fright >= AFRAID {
            return;
        }
        let (fav, full) = (self.shy().food, self.ate);
        let Some(m) = &mut self.morsel else { return };
        if m.refused {
            return;
        }
        if m.kind != fav || full {
            m.refused = true;
        } else if (shaded || m.x + 30.0 - self.me >= POOL) && self.moving == 0 {
            self.turn(Mind::Come);
        }
    }

    /// What the drawing shows, in words, for the first few meetings.
    pub fn hint(&self, shaded: bool) -> (&'static str, &'static str) {
        let (gap, ready) = (self.gap(), self.sparks >= self.shy().need);
        let spare = gap - POOL;
        match self.mood(shaded) {
            Mood::Afraid if !shaded && spare < 0.0 => ("Too bright! It's about to run.", "A: shade the flame!"),
            Mood::Afraid => ("It's frightened. Another scare and it will run.", "Keep quite still and let it settle."),
            Mood::Dazzled => ("Too bright! It can't bear to be in the circle of light.", "A: shade the flame"),
            Mood::Heed => ("Its head is up. It's about to look round.", "Stand still!"),
            Mood::Eating => (
                "It's enjoying that.",
                if shaded && gap > REACH {
                    "Hold Right: creep closer while it eats"
                } else if !shaded {
                    "Keep still. It likes the company."
                } else {
                    "Close enough. Wait until it looks at you."
                },
            ),
            Mood::Coming => ("It's coming for the food.", "Keep still, and keep the flame shaded."),
            Mood::Look if self.spoiled && self.moving > 0 => ("It saw you move!", "Stand still!"),
            Mood::Look if gap <= REACH && ready => {
                ("It's looking right at you, and it isn't afraid.", "A: show it your light")
            }
            Mood::Look if gap <= REACH => {
                ("It doesn't know your light yet.", "Creep back, and let it see the flame from further off.")
            }
            Mood::Look if shaded && !ready => (
                "It's looking, but it can't see your light.",
                if spare > 0.0 {
                    "A: uncover the flame while you're outside its reach"
                } else {
                    "Creep back a little, then uncover the flame."
                },
            ),
            Mood::Look => {
                ("It's looking at you.", if ready { "Keep still." } else { "Keep still, and let it see the light." })
            }
            _ if self.morsel.as_ref().is_some_and(|m| m.refused) && self.t % 400 < 160 => {
                ("It turned up its nose at that.", "Look at what grows beside it.")
            }
            _ if gap <= REACH && shaded => ("Close enough to touch.", "Wait until it looks at you."),
            _ if !ready && !shaded && spare < 14.0 => {
                ("Any closer and the light will hurt its eyes.", "Wait here, and let it look at you.")
            }
            _ if !ready && !shaded => ("It's busy with its supper.", "Hold Right: creep closer"),
            _ if !ready => (
                "It needs to see your light first.",
                if spare > 0.0 { "A: uncover the flame" } else { "Hold Left: creep back" },
            ),
            _ if !shaded => ("It knows your light now.", "A: shade the flame, then creep right up to it"),
            _ => ("It isn't looking.", "Hold Right: creep closer"),
        }
    }

    /// What somebody careful would press, going by the drawing alone.
    pub fn coach(&self, shaded: bool, food: &[i32; 3]) -> u16 {
        let (gap, ready) = (self.gap(), self.sparks >= self.shy().need);
        let tap = |b: u16| if self.t % 24 < 4 { b } else { 0 };
        let mood = self.mood(shaded);
        if !shaded && gap < POOL {
            return tap(Pad::A);
        }
        match mood {
            Mood::Look if gap <= REACH && ready => tap(Pad::A),
            Mood::Afraid | Mood::Look | Mood::Heed | Mood::Coming | Mood::Dazzled | Mood::Fond => 0,
            Mood::Eating => {
                if shaded && ready && gap > REACH - 2.0 {
                    Pad::RIGHT
                } else {
                    0
                }
            }
            Mood::Busy => {
                let fav = self.shy().food;
                if !shaded && !ready {
                    // Near the edge of the light is the best place to leave something.
                    if gap < POOL + 22.0 && !self.ate && self.morsel.is_none() && food[fav] > 0 && self.sparks > 0 {
                        return if self.pick != fav { tap(Pad::DOWN) } else { tap(Pad::B) };
                    }
                    if gap > POOL + 12.0 && self.morsel.is_none() {
                        Pad::RIGHT
                    } else if self.morsel.as_ref().is_some_and(|m| !m.refused) {
                        tap(Pad::A)
                    } else {
                        0
                    }
                } else if !ready {
                    if self.morsel.as_ref().is_some_and(|m| !m.refused) {
                        0
                    } else if gap > POOL + 6.0 {
                        tap(Pad::A)
                    } else {
                        Pad::LEFT
                    }
                } else if !shaded {
                    tap(Pad::A)
                } else if gap > REACH - 2.0 {
                    Pad::RIGHT
                } else {
                    0
                }
            }
        }
    }
}
