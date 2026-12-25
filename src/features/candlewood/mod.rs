//! Candlewood: an old wood of kin so shy that lantern light scares them.
//!
//! You leave your team and your lantern with the keeper and go in with one candle. The visit lasts as long as the
//! candle. There are no battles: a kin is won over by letting it see your light from far off, then shading the flame
//! and creeping close while it isn't looking, and showing it the light again once you are beside it.
//!
//! `Wood` is everything that is saved, `Visit` a walk among the glades, `Meeting` the few minutes with one shy kin. All
//! three are plain rules with no drawing in them; `candle_art.rs` draws them. The world outside stands still meanwhile
//! and the team never leaves `Game::party`, so nothing in here can lose anything.
//!
//! Nothing is decided by a hidden roll. Which glades wake and how long each kin looks away follow from the visit's
//! number, every look is announced by a raised head, and `Meeting::blame` always knows what frightened a kin.
pub mod art;
use crate::battle::{Kin, Rng};
use crate::data::{Look, LAST_WICK, SPECIES};
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::game::{Ev, Game, Go, Pad};
use crate::world::maps::{Ent::*, *};
use std::collections::VecDeque;

/// The keeper has explained the wood.
pub const F_TOLD: usize = 186;
/// The keepsake for winning over all twelve has been handed over.
pub const F_KEEPSAKE: usize = 187;
/// What a candle costs. The first one is free.
pub const FEE: i32 = 120;
/// How long a candle burns, in frames: two and a half minutes.
pub const WAX: i32 = 9000;
/// How much faster it burns when you run.
pub const DRAUGHT: i32 = 4;
pub const LVLS: (u8, u8) = (12, 16);
/// Most of each food you can carry.
pub const POUCH: i32 = 3;
pub const KEEPER: Look = [0xdcd4e4, 0x5a6a58, 0xe4b894, 0x4a4038];

// ---------------------------------------------------------------------------- the kin
pub const FOODS: [&str; 3] = ["Dewberries", "Hazelnuts", "Honeycaps"];
const BERRY: usize = 0;
const NUT: usize = 1;
const CAP: usize = 2;

/// How one kind of kin behaves. Times are in frames.
pub struct Shy {
    pub sp: usize,
    /// Shortest and longest time it looks away.
    pub busy: (i32, i32),
    /// How long its head is up before it looks round, and how long it looks.
    pub warn: i32,
    pub look: (i32, i32),
    /// How easily it takes fright.
    pub nerve: f32,
    /// Sparks it needs to have lit before it will trust the candle.
    pub need: i32,
    /// How often, in a hundred, it looks up again almost at once.
    pub twice: u32,
    pub food: usize,
    pub note: &'static str,
}
#[allow(clippy::too_many_arguments)]
const fn shy(
    sp: usize,
    busy: (i32, i32),
    warn: i32,
    look: (i32, i32),
    nerve: f32,
    need: i32,
    twice: u32,
    food: usize,
    note: &'static str,
) -> Shy {
    Shy { sp, busy, warn, look, nerve, need, twice, food, note }
}
/// Two to a glade, the easier one first.
#[rustfmt::skip]
pub const SHY: [Shy; 12] = [
    shy(51, (150, 220), 50, (80, 110), 1.0, 2, 10, NUT, "Careful of its new antlers, and of everything else."),
    shy(54, (170, 230), 52, (90, 120), 0.8, 2, 0, BERRY, "Easily fond. Folds up if you hurry it."),
    shy(150, (160, 230), 48, (90, 120), 0.9, 3, 10, BERRY, "Slow to stir. Takes a good long look at you."),
    shy(201, (120, 170), 42, (110, 150), 1.2, 4, 20, CAP, "Stares and stares. Let it."),
    shy(0, (180, 250), 50, (70, 90), 0.8, 2, 0, CAP, "Counts its pebbles, looks up, and starts again."),
    shy(173, (110, 160), 40, (110, 150), 1.2, 4, 20, NUT, "Has been frightened before. Give it time."),
    shy(4, (120, 170), 50, (60, 80), 0.9, 2, 30, BERRY, "Looks up twice. The second time is the one that counts."),
    shy(193, (105, 150), 40, (110, 140), 1.2, 4, 35, NUT, "Pretends that it hasn't seen you. It has."),
    shy(2, (140, 200), 48, (60, 80), 1.0, 2, 35, BERRY, "Stops playing just before it looks. Often looks twice."),
    shy(113, (110, 155), 40, (80, 110), 1.3, 3, 40, NUT, "All ears. Up, down, and up again."),
    shy(246, (115, 160), 38, (100, 130), 1.3, 4, 30, CAP, "Two eyes in the dark. Wait for them."),
    shy(224, (130, 180), 44, (100, 130), 1.0, 3, 15, BERRY, "Vain about its tail. Admire it, and hold still."),
];

// ---------------------------------------------------------------------------- the glades
pub const GLADES: [&str; 6] =
    ["Fern Hollow", "The Still Pool", "The Bell Stones", "The Hollow Oak", "Cricket Bank", "Moonpatch"];
/// Where things stand: people and doors are letters here only so that `Map::tile` knows what lies under them.
const SPOTS: &[(char, char, Ent)] = &[
    ('A', '.', Sign("")),
    ('B', '.', Sign("")),
    ('1', '.', Sign("")),
    ('2', '.', Sign("")),
    ('S', '.', Sign("")),
    ('O', '.', Sign("")),
    ('M', '.', Sign("")),
    ('E', ':', Sign("")),
    ('a', ':', Sign("")),
    ('b', ':', Sign("")),
    ('c', ':', Sign("")),
    ('d', ':', Sign("")),
    ('e', ':', Sign("")),
    ('g', ':', Sign("")),
];
const fn glade(biome: Biome, rows: &'static [&'static str]) -> Map {
    Map {
        name: "",
        biome,
        tune: Tune::Night,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows,
        ents: SPOTS,
    }
}
/// The six glades, each exactly one screen, and then the stump where the paths meet. A and B are the kin, 1 and 2 their
/// food, E the way out, S the stump, O the oak, M a standing stone, and a to g the paths. None is on the MAPS list:
/// nobody can fly, swim or wake up here.
static GROUND: [Map; 7] = [
    glade(
        Biome::Forest,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTT....\"\"TTT..1.TTT",
            "TTT..A.\"\"\"\"T......TT",
            "TT......\"\"\"\",.....TT",
            "TT.,.....\"\".....B.TT",
            "TT\"\"..............TT",
            "TT\"\"\"...TT....,...TT",
            "TTT\"\"..TTTT.....\"\"TT",
            "TT2....TTTT....\"\"\"TT",
            "TT.......:....\"\"\"\"TT",
            "TTT...,..:.....\"\"TTT",
            "TTTTT....:....TTTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Marsh,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTT..1...,.....TTTT",
            "TTT...............TT",
            "TT.B....~~~~~~....TT",
            "TT....~~~~~~~~~.A.TT",
            "TT...~~~~~~~~~~~..TT",
            "TT...~~~~~~~~~~~..TT",
            "TT,...~~~~~~~~~...TT",
            "TT......~~~~~~...,TT",
            "TTT..............TTT",
            "TTT2.....:.....\"\"TTT",
            "TTTTT....:...\"\"TTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Fell,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTT....M..M..TTTTT",
            "TTT....,.......1.TTT",
            "TTT...M.......M..TTT",
            "TT................TT",
            "TT..,.....B....,..TT",
            "TT................TT",
            "TT...M..........M.TT",
            "TT...............,TT",
            "TTT.A...M....M...TTT",
            "TTT.......:......TTT",
            "TTTT2..,..:...TTTTTT",
            "TTTTTTT...:.TTTTTTTT",
            "TTTTTTTTTTETTTTTTTTT",
        ],
    ),
    glade(
        Biome::Forest,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTT........TTTTTT",
            "TTTT............TTTT",
            "TTT.1..........A.TTT",
            "TT....,...........TT",
            "TT...............,TT",
            "TT.B....TTTTT.....TT",
            "TT......TTOTT.....TT",
            "TT,...............TT",
            "TTT............2.TTT",
            "TTTT.....:....,.TTTT",
            "TTTTT....:....TTTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Orchard,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TT\"\"\"\"....,.....\"\"TT",
            "TT\"\"\"......1.....\"TT",
            "TT\"...A..........\"TT",
            "TT......TT......,.TT",
            "TT..,..TTTT.......TT",
            "TT....TTTT....B...TT",
            "TT....TTT........\"TT",
            "TT.....T........\"\"TT",
            "TT\"...........,.\"\"TT",
            "TT\"\"..,..:.......2TT",
            "TTT\"\"....:.....TTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Night,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTT....TT....TTTTT",
            "TTT...A.........2TTT",
            "TTT..............TTT",
            "TT....,..~~~......TT",
            "TT......~~~~~...,.TT",
            "TT......~~~~~.....TT",
            "TT,......~~~....B.TT",
            "TT................TT",
            "TTT....\"\"....\"\"..TTT",
            "TTT1..\"\"\".:.\"\"\"..TTT",
            "TTTTT.....:..,TTTTTT",
            "TTTTTTT...:.TTTTTTTT",
            "TTTTTTTTTTETTTTTTTTT",
        ],
    ),
    glade(
        Biome::Forest,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTaTTTTTTTTbTTTTT",
            "TTTTT:.TTTTTT.:TTTTT",
            "TTTT.::..TT..::.TTTT",
            "TTT...::....::...TTT",
            "TT.....::..::.....TT",
            "TT..,...::::......TT",
            "c::::::::S:::::::::d",
            "TT......:::....,..TT",
            "TT....::::::::....TT",
            "e::::::..:..:::::::g",
            "TT..,....:........TT",
            "TTTTT....:.,..TTTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
];
/// Where the paths meet.
pub const STUMP: usize = 6;
const MOUTHS: [char; 6] = ['a', 'b', 'c', 'd', 'e', 'g'];
pub fn ground(g: usize) -> &'static Map {
    &GROUND[g.min(STUMP)]
}

/// The three glades awake on a visit. Any two visits in a row, counted from the first, wake all six.
pub fn awake(seed: i32, visit: i32) -> [usize; 3] {
    // The first two are always the same: gentle company to learn with, then the rest.
    let mut v = [0, 2, 3, 1, 4, 5];
    if visit >= 2 {
        let mut r = Rng((seed as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (visit as u64 / 2) << 9 | 1);
        for _ in 0..4 {
            r.next();
        }
        for i in (1..6).rev() {
            v.swap(i, r.below(i as u32 + 1) as usize);
        }
    }
    let k = if visit % 2 == 0 { 0 } else { 3 };
    let mut a = [v[k], v[k + 1], v[k + 2]];
    a.sort();
    a
}

// ---------------------------------------------------------------------------- what is saved
/// A visit that isn't over yet, as it is written in the save.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub wax: i32,
    pub at: usize,
    /// One bit for each kin that has run off or come along, and for each bush picked.
    pub gone: i32,
    pub picked: i32,
    pub food: [i32; 3],
    /// Kin won over on this visit, one bit each.
    pub won: i32,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wood {
    /// Visits begun.
    pub visits: i32,
    pub seed: i32,
    /// One bit for each kin met, won over, and fed what it likes.
    pub met: i32,
    pub won: i32,
    pub fed: i32,
    pub lit: Option<Lit>,
}
const ALL: i32 = (1 << SHY.len()) - 1;

impl Wood {
    pub fn to_save(&self) -> String {
        let mut s = format!("candlewood {} {} {} {} {}", self.visits, self.seed, self.met, self.won, self.fed);
        if let Some(l) = self.lit {
            s += &format!(
                " {} {} {} {} {} {} {} {}",
                l.wax, l.at, l.gone, l.picked, l.food[0], l.food[1], l.food[2], l.won
            );
        }
        s + "\n"
    }
    pub fn load(&mut self, n: &[i32]) {
        if n.len() < 5 {
            return;
        }
        *self = Wood {
            visits: n[0].clamp(0, 999_999),
            seed: n[1] & 0xffffff,
            met: n[2] & ALL,
            won: n[3] & ALL,
            fed: n[4] & ALL,
            lit: None,
        };
        if n.len() == 13 && self.visits > 0 && n[5] > 0 {
            self.lit = Some(Lit {
                wax: n[5].min(WAX),
                at: (n[6].max(0) as usize).min(STUMP),
                gone: n[7] & ALL,
                picked: n[8] & ALL,
                food: [n[9], n[10], n[11]].map(|f| f.clamp(0, POUCH)),
                won: n[12] & ALL,
            });
        }
    }
    /// What the next candle costs.
    pub fn fee(&self) -> i32 {
        if self.visits == 0 {
            0
        } else {
            FEE
        }
    }
    /// The glades awake now, or on the next visit if none is under way.
    pub fn tonight(&self) -> [usize; 3] {
        awake(self.seed, self.visits - self.lit.is_some() as i32)
    }
    pub fn all_won(&self) -> bool {
        self.won == ALL
    }
    /// Lights a new candle. The price has been paid already.
    pub fn light(&mut self, rng: &mut Rng) {
        if self.seed == 0 {
            self.seed = (rng.next() & 0xffffff) as i32 | 1;
        }
        self.visits += 1;
        self.lit = Some(Lit { wax: WAX, at: STUMP, gone: 0, picked: 0, food: [1; 3], won: 0 });
    }
}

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
    level: u8,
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
            level,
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
        self.shy().nerve * [0.7, 1.0, 1.2][self.level.min(2) as usize]
    }
    fn warn(&self) -> i32 {
        self.shy().warn * [14, 10, 9][self.level.min(2) as usize] / 10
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
    fn spark(&mut self, s: &mut Synth) {
        if self.sparks < self.shy().need {
            self.sparks += 1;
            self.glint = 0;
            s.sfx(Sfx::Chime);
        }
    }

    /// One frame. `shaded` is the flame, which the whole visit shares.
    pub fn tick(&mut self, p: &Pad, shaded: &mut bool, food: &mut [i32; 3], s: &mut Synth) {
        if self.done.is_some() {
            return;
        }
        self.t += 1;
        self.glint = (self.glint + 1).min(999);
        // Hands first: the flame, the pouch, the food.
        if p.hit(Pad::A) {
            *shaded = !*shaded;
            s.sfx(if *shaded { Sfx::Puff } else { Sfx::Flicker });
            if !*shaded && self.gap() < POOL {
                if self.gap() <= REACH && self.mind == Mind::Look {
                    if self.sparks >= self.shy().need && self.fright < AFRAID {
                        self.done = Some(End::Won);
                        return;
                    }
                    if self.sparks < self.shy().need {
                        self.scare(42.0, Blame::TooSoon);
                    } else {
                        self.scare(30.0, Blame::Flash);
                    }
                } else if self.gap() <= REACH + 20.0 {
                    self.scare(38.0, Blame::Flash);
                } else {
                    self.scare(12.0, Blame::Glare);
                }
            }
        }
        let d = p.hit(Pad::DOWN) as usize + 2 * p.hit(Pad::UP) as usize;
        if d > 0 {
            self.pick = (self.pick + d) % 3;
            s.sfx(Sfx::Blip);
        }
        if p.hit(Pad::B) {
            // One helping at a time, set down where it won't have to come right up to you.
            if food[self.pick] > 0
                && self.morsel.as_ref().is_none_or(|m| m.refused)
                && self.gap() > 96.0
                && self.mind != Mind::Come
            {
                food[self.pick] -= 1;
                self.morsel = Some(Morsel { kind: self.pick, x: self.me + 34.0, refused: false });
                s.sfx(Sfx::Thud);
                if self.mind == Mind::Look {
                    self.scare(22.0, Blame::Moved);
                    self.spoiled = true;
                }
            } else {
                s.sfx(Sfx::Bump);
            }
        }
        // Then feet. In the dark you have to feel your way.
        let dir = p.held(Pad::RIGHT) as i32 - p.held(Pad::LEFT) as i32;
        let pace = if *shaded { 0.32 } else { 0.52 };
        let was = self.me;
        self.me = (self.me + dir as f32 * pace).clamp(22.0, (self.it - 46.0).max(22.0));
        let moved = self.me != was;
        self.moving = if moved { self.moving + 1 } else { 0 };
        self.edge = if dir < 0 && !moved { self.edge + 1 } else { 0 };
        if self.edge > 36 {
            self.done = Some(End::Left);
            return;
        }

        // Then the kin.
        self.left -= 1;
        let glare = !*shaded && self.gap() < POOL;
        match self.mind {
            Mind::Busy => {
                if self.left <= 0 {
                    self.turn(Mind::Heed);
                    s.sfx(Sfx::Blip);
                } else {
                    self.smell(*shaded);
                }
            }
            Mind::Heed => {
                if self.left <= 0 {
                    self.turn(Mind::Look);
                }
            }
            Mind::Look => {
                // A fifth of a second's grace, on top of the warning.
                if moved && self.span - self.left > 12 {
                    self.scare(1.5, Blame::Moved);
                    self.spoiled = true;
                }
                if !self.sparked
                    && !self.spoiled
                    && !*shaded
                    && !glare
                    && self.fright < AFRAID
                    && self.span - self.left > self.span * 6 / 10
                {
                    self.sparked = true;
                    self.spark(s);
                }
                if self.left <= 0 {
                    self.again = !self.again && self.rng.pct(self.shy().twice);
                    self.turn(Mind::Busy);
                }
            }
            Mind::Come => {
                let Some(x) = self.morsel.as_ref().map(|m| m.x) else {
                    return self.turn(Mind::Busy);
                };
                // It won't walk into the light, and it stops if you stir.
                if !*shaded && x + 30.0 - self.me < POOL {
                    self.turn(Mind::Heed);
                    s.sfx(Sfx::Blip);
                } else if moved {
                    self.turn(Mind::Heed);
                    s.sfx(Sfx::Blip);
                } else {
                    self.it = (self.it - 0.7).max(x + 30.0);
                    if self.it <= x + 30.0 {
                        self.turn(Mind::Eat);
                    }
                }
            }
            Mind::Eat => {
                self.fright -= 0.25;
                if self.left == self.span / 2 && !self.ate {
                    self.ate = true;
                    self.spark(s);
                }
                if self.left <= 0 {
                    self.morsel = None;
                    self.again = false;
                    self.turn(Mind::Heed);
                    s.sfx(Sfx::Blip);
                }
            }
        }
        if glare {
            if self.t % 16 == 0 {
                s.sfx(Sfx::Flicker);
            }
            self.scare(0.5, Blame::Glare);
        } else if !(moved && self.mind == Mind::Look) {
            self.fright -= if *shaded { 0.16 } else { 0.09 };
        }
        self.fright = self.fright.max(0.0);
        if self.fright >= 100.0 {
            self.done = Some(End::Bolted);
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
    pub prog: i32,
    pub step: i32,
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
    level: u8,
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
    pub fn new(w: &Wood, level: u8) -> Visit {
        let lit = w.lit.unwrap_or(Lit { wax: WAX, at: STUMP, gone: 0, picked: 0, food: [1; 3], won: 0 });
        let mut v = Visit {
            lit,
            awake: w.tonight(),
            no: w.visits,
            seed: w.seed,
            x: 0,
            y: 0,
            dir: UP,
            from: (0, 0),
            prog: 0,
            step: 0,
            shaded: false,
            full: false,
            stay: vec![],
            stage: Stage::Walk,
            note: (0, String::new()),
            pause: None,
            veil: None,
            teach: level == 0 || w.won.count_ones() < 3,
            level,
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
        Kin::wild(SHY[who].sp as _, l, &mut r)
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
        (self.x, self.y, self.dir, self.from, self.prog) = (x, y, d, (x, y), 0);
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

    pub fn tick(&mut self, p: &Pad, w: &mut Wood, s: &mut Synth) -> Vec<Gain> {
        let out = self.frame(p, w, s);
        // The save always knows how much candle is left.
        w.lit = if out.iter().any(|g| matches!(g, Gain::Home(_))) {
            None
        } else {
            Some(self.lit)
        };
        out
    }
    fn frame(&mut self, p: &Pad, w: &mut Wood, s: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        self.note.0 = (self.note.0 - 1).max(0);
        if let Some((t, next)) = self.veil {
            self.veil = if t < 24 { Some((t + 1, next)) } else { None };
            if t == 12 {
                return self.change(next, w);
            }
            return vec![];
        }
        if self.hush > 0 {
            self.hush -= 1;
            return vec![];
        }
        if let Some(c) = &mut self.pause {
            if p.hit(Pad::UP | Pad::DOWN) {
                *c = 1 - *c;
                s.sfx(Sfx::Blip);
            }
            if p.hit(Pad::B | Pad::START | Pad::SELECT) {
                self.pause = None;
                s.sfx(Sfx::Back);
                self.hush = 8;
            } else if p.hit(Pad::A) {
                let go = *c == 1;
                self.pause = None;
                self.hush = 8;
                s.sfx(Sfx::Ok);
                if go {
                    if let Stage::Meet(_) = self.stage {
                        self.veil = Some((0, Next::Back(End::Left)));
                    } else {
                        return vec![Gain::Home(Out::Early)];
                    }
                }
            }
            return vec![];
        }
        if let Stage::Friend(..) = self.stage {
            if p.hit(Pad::A | Pad::B | Pad::START) {
                s.sfx(Sfx::Ok);
                self.veil = Some((0, Next::Walk));
            }
            return vec![];
        }
        if p.hit(Pad::START | Pad::SELECT) {
            self.pause = Some(0);
            s.sfx(Sfx::Ok);
            return vec![];
        }
        // The candle burns only while you can do something about it.
        let running = matches!(self.stage, Stage::Walk) && self.prog > 0 && p.held(Pad::B);
        self.lit.wax -= if running { DRAUGHT } else { 1 };
        if [WAX / 4, WAX / 10]
            .iter()
            .any(|l| (*l - if running { DRAUGHT } else { 1 }..*l).contains(&self.lit.wax))
        {
            s.sfx(Sfx::Flicker);
            if let Stage::Walk = self.stage {
                self.say(
                    if self.lit.wax > WAX / 6 {
                        "The candle is burning low."
                    } else {
                        "The candle is nearly out."
                    },
                    150,
                );
            }
        }
        if self.lit.wax <= 0 {
            self.lit.wax = 0;
            s.sfx(Sfx::Puff);
            return vec![Gain::Home(Out::Burnt)];
        }
        let Stage::Meet(m) = &mut self.stage else { return self.walk(p, s) };
        m.tick(p, &mut self.shaded, &mut self.lit.food, s);
        if m.ate {
            w.fed |= 1 << m.who;
        }
        match m.done {
            None => vec![],
            Some(End::Won) => {
                s.sfx(Sfx::Catch);
                let (who, kin) = (m.who, m.kin.clone());
                self.lit.gone |= 1 << who;
                self.lit.won |= 1 << who;
                let first = w.won >> who & 1 == 0;
                w.won |= 1 << who;
                w.lit = Some(self.lit);
                self.veil = Some((-80, Next::Friend(who, first)));
                vec![Gain::Friend(kin)]
            }
            Some(e) => {
                if e == End::Bolted {
                    s.sfx(Sfx::Alert);
                    self.lit.gone |= 1 << m.who;
                }
                w.lit = Some(self.lit);
                self.veil = Some((if e == End::Bolted { -70 } else { 0 }, Next::Back(e)));
                vec![Gain::Save]
            }
        }
    }
    fn change(&mut self, next: Next, w: &mut Wood) -> Vec<Gain> {
        match next {
            Next::Glade(g) => {
                let from = self.lit.at;
                self.enter(g, Some(from));
                w.lit = Some(self.lit);
                return vec![Gain::Save];
            }
            Next::Meet(who) => {
                w.met |= 1 << who;
                self.stage = Stage::Meet(Box::new(Meeting::new(
                    who,
                    self.kin(who),
                    self.shaded,
                    self.level,
                    self.dice(who).0 ^ 0x5bd1,
                )));
                w.lit = Some(self.lit);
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
    fn walk(&mut self, p: &Pad, s: &mut Synth) -> Vec<Gain> {
        for k in &mut self.stay {
            if k.flee > 0 {
                k.flee += 1;
            }
        }
        self.stay.retain(|k| k.flee < 60);
        if self.prog > 0 {
            return self.stride(p, s);
        }
        if p.hit(Pad::A) {
            let (dx, dy) = delta(self.dir);
            let c = self.map().raw(self.x + dx, self.y + dy);
            if let Some((f, ripe)) = self.bush(c) {
                if !ripe {
                    self.say("You've had the best of this one.", 110);
                    s.sfx(Sfx::Bump);
                } else if self.lit.food[f] >= POUCH {
                    self.say(&format!("Your pouch won't hold any more {}.", FOODS[f].to_lowercase()), 110);
                    s.sfx(Sfx::Bump);
                } else {
                    self.lit.food[f] += 1;
                    self.lit.picked |= 1 << (self.lit.at * 2 + if c == '1' { 0 } else { 1 });
                    self.say(&format!("You pick some {}.", FOODS[f].to_lowercase()), 110);
                    s.sfx(Sfx::Coin);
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
            s.sfx(if self.shaded { Sfx::Puff } else { Sfx::Flicker });
            return vec![];
        }
        let Some(d) = [(Pad::UP, UP), (Pad::DOWN, DOWN), (Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT)]
            .iter()
            .find(|b| p.held(b.0))
            .map(|b| b.1)
        else {
            self.step = 0;
            return vec![];
        };
        self.dir = d;
        let (nx, ny) = (self.x + delta(d).0, self.y + delta(d).1);
        if self.blocked(nx, ny) {
            if p.hit(15) {
                s.sfx(Sfx::Bump);
                if let Some((g, false)) = self.mouth(self.map().raw(nx, ny)) {
                    self.say(&format!("{} is asleep. The ferns are folded shut.", GLADES[g]), 150);
                }
            }
            self.step = 0;
            return vec![];
        }
        self.from = (self.x, self.y);
        (self.x, self.y) = (nx, ny);
        self.step += 1;
        self.prog = 1;
        self.stride(p, s)
    }
    fn stride(&mut self, p: &Pad, s: &mut Synth) -> Vec<Gain> {
        let run = p.held(Pad::B);
        self.prog += if run { 7 } else { 4 };
        if self.prog < 48 {
            return vec![];
        }
        self.prog = 0;
        self.from = (self.x, self.y);
        let c = self.map().raw(self.x, self.y);
        if c == 'E' {
            if self.lit.at == STUMP {
                self.pause = Some(0);
                (self.x, self.y, self.dir) = (self.x, self.y - 1, UP);
                self.from = (self.x, self.y);
                s.sfx(Sfx::Ok);
            } else {
                s.sfx(Sfx::Door);
                self.veil = Some((0, Next::Glade(STUMP)));
            }
            return vec![];
        }
        if let Some((g, true)) = self.mouth(c) {
            s.sfx(Sfx::Door);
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
                    s.sfx(Sfx::Alert);
                    self.note = (130, "Somebody heard that. Walk softly here.".into());
                }
                if k.alarm > 3 {
                    k.flee = 1;
                    self.lit.gone |= 1 << k.who;
                    self.note = (220, format!("{} ran off. {}", SPECIES[SHY[k.who].sp].name, Blame::Ran.why()));
                    s.sfx(Sfx::Splash);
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
            s.sfx(Sfx::Flicker);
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
        if self.prog > 0 || self.veil.is_some() {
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
    pub fn tick(&mut self, p: &Pad, s: &mut Synth) {
        let was = self.cur;
        for (b, n) in [(Pad::RIGHT, 1), (Pad::LEFT, 11), (Pad::DOWN, 4), (Pad::UP, 8)] {
            if p.hit(b) {
                self.cur = (self.cur + n) % 12;
            }
        }
        if was != self.cur {
            s.sfx(Sfx::Blip);
        }
        if p.hit(Pad::A | Pad::B | Pad::START) && !self.done {
            self.done = true;
            s.sfx(Sfx::Back);
        }
    }
}
/// Either screen that Candlewood puts up in place of the world.
pub enum Inside {
    Walk(Visit),
    Book(Ledger),
}

// ---------------------------------------------------------------------------- the gate
/// What the keeper can be asked for.
#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Enter,
    Resume,
    Book,
    Gift,
}

const TOLD: &str = "Shh. That's a very loud lantern.\n\
    I'm Dimity, and this is Candlewood. The kin in there are so shy that lantern light sends them running. Nobody \
    battles here. Nobody even raises their voice.\n\
    Leave your lantern and your kin by my stove. You go in with one candle, and you come out when it burns down.\n\
    Let a kin see your flame from far off. When it knows the light, shade it with your hand, creep right up while it \
    isn't looking, and show it the flame again.\n\
    Walk, don't run. Running makes the candle gutter, and they can hear you.";
const HELLO: &[(usize, &str)] = &[
    (F_ALWAYS, "Shh. There you are."),
    (F_BEACON + 1, "Shh. I can see the Kiln Light from my chimney. They like it. It's a long way off."),
    (F_BEACON + 2, "Shh. Three beacons, and not one of them shines in here. That's just as it should be."),
    (
        F_END,
        "Shh. So the Hush only wanted company. My lot could have told you that, if you'd stood still long enough.",
    ),
];

/// How Candlewood joins the rest of the world: one map, numbered after the story's own.
pub static CHUNK: crate::story::Chunk = crate::story::Chunk { maps: &[GATE_MAP], ..crate::story::Chunk::PLAIN };

pub const GATE_MAP: Map = Map {
    name: "Candlewood",
    biome: Biome::Forest,
    tune: Tune::Whisper,
    roof: 0x5a6a58,
    lit_by: F_BEACON,
    dark: false,
    wild: &[
        (51, 1),
        (54, 1),
        (150, 1),
        (201, 1),
        (0, 1),
        (173, 1),
        (4, 1),
        (193, 1),
        (2, 1),
        (113, 1),
        (246, 1),
        (224, 1),
    ],
    lvls: LVLS,
    rows: &[
        "TTTTTTTTTT::TTTTTTTTTT",
        "TTTTTTTTTT::TTTTTTTTTT",
        "TTTTTTTTT.::.TTTTTTTTT",
        "TTTTT.fffLGGLfff.TTTTT",
        "TTTT......::......TTTT",
        "TTT.RRRR..::.K..,..TTT",
        "TTT.RRRR.,::...B....TT",
        "TT..WwWW..::........TT",
        "TT..WWwW.:::....,,..TT",
        "TT....::::::...,,,,.TT",
        "TT.,......::....,,..TT",
        "TTT.......::..,....TTT",
        "TTTT,.....::......TTTT",
        "TTTTTTT...::...TTTTTTT",
        "TTTTTTTTT.::.TTTTTTTTT",
        "TTTTTTTTTT11TTTTTTTTTT",
    ],
    ents: &[
        ('1', ':', Warp(WHISPER, '2', DOWN)),
        ('G', 'f', Later(F_NONE, KEEPER, DOWN, &[(F_ALWAYS, "The wicket is on the latch.")])),
        ('B', '.', Sign("")),
        ('K', '.', Npc(KEEPER, LEFT, HELLO)),
    ],
};

impl Game {
    /// The keeper, her book and the wicket gate. Returns whether A was meant for one of them.
    pub(crate) fn wood_meet(&mut self, x: i32, y: i32) -> bool {
        if self.map != CANDLEWOOD {
            return false;
        }
        match self.m().raw(x, y) {
            'B' => {
                self.ev.push_back(Ev::Ask(
                    "The keeper's book lies open on its stand. Have a look?".into(),
                    vec![Ev::Wood(Act::Book)],
                ));
                return true;
            }
            'W' | 'w' => {
                self.say(
                    "Through the window you can see a fat little stove, and a row of small blankets laid out beside \
                    it.",
                );
                return true;
            }
            'G' => {
                if !self.flags[F_TOLD] {
                    self.say("The wicket is on the latch. A small voice says 'Shh!'");
                    return true;
                }
            }
            'K' => {
                if !self.flags[F_TOLD] {
                    self.say(TOLD);
                    self.ev.push_back(Ev::Flag(F_TOLD));
                } else {
                    let s = HELLO.iter().rev().find(|t| self.flags[t.0]).map_or("", |t| t.1);
                    self.say(s);
                }
                if self.wood.all_won() && !self.flags[F_KEEPSAKE] {
                    self.ev.push_back(Ev::Wood(Act::Gift));
                }
            }
            _ => return false,
        }
        if let Some(l) = self.wood.lit {
            self.ev.push_back(Ev::Ask(
                format!("Your candle is still burning on its hook, with {} left. Back in you go?", part(l.wax)),
                vec![Ev::Wood(Act::Resume)],
            ));
            return true;
        }
        let g = self.wood.tonight().map(|g| GLADES[g]);
        let lower = |s: &str| s.replacen("The ", "the ", 1);
        self.say(&format!("{}, {} and {} are awake.", g[0], lower(g[1]), lower(g[2])));
        let fee = self.wood.fee();
        if fee > self.coins {
            self.say(&format!(
                "A candle is {fee} coins, and you haven't got it. Come back when you have. They'll still be shy."
            ));
            return true;
        }
        self.ev.push_back(Ev::Ask(
            if fee == 0 {
                "The first candle is on the house. Leave your lantern and your kin by the stove, and go in?".into()
            } else {
                format!("Leave your lantern and your kin by the stove, and take a candle for {fee} coins?")
            },
            vec![Ev::Wood(Act::Enter)],
        ));
        true
    }
    pub(crate) fn wood_event(&mut self, a: Act) {
        if a != Act::Gift {
            return self.fade_to(Go::Wood(a));
        }
        self.flags[F_KEEPSAKE] = true;
        self.say(
            "All twelve. I've kept this gate for thirty years, and I've only ever managed nine.\n\
            This is the end of the first candle I ever took in there. It never did go out.",
        );
        self.ev.push_back(Ev::Charm(LAST_WICK));
        self.autosave();
    }
    /// In through the wicket. The candle is paid for and saved in the same moment.
    pub(crate) fn wood_open(&mut self, a: Act) -> Option<Inside> {
        if a == Act::Book {
            return Some(Inside::Book(Ledger { cur: 0, done: false }));
        }
        if self.wood.lit.is_none() {
            let fee = self.wood.fee();
            if a != Act::Enter || self.coins < fee {
                return None;
            }
            self.coins -= fee;
            self.wood.light(&mut self.rng);
        }
        self.synth.play(Tune::Night);
        self.autosave();
        Some(Inside::Walk(Visit::new(&self.wood, self.level)))
    }
    /// Coming back to the gate, or to the game, with a candle still burning.
    pub(crate) fn wood_arrived(&mut self) {
        if self.map != CANDLEWOOD || !self.ev.is_empty() {
            return;
        }
        if let Some(l) = self.wood.lit {
            self.ev.push_back(Ev::Ask(
                format!("Your candle is still burning in Candlewood, with {} left. Go back in?", part(l.wax)),
                vec![Ev::Wood(Act::Resume)],
            ));
        }
    }
    pub(crate) fn wood_tick(&mut self, i: &mut Inside, p: &Pad) {
        let gains = match i {
            Inside::Book(b) => {
                b.tick(p, &mut self.synth);
                if b.done {
                    self.fade_to(Go::Leave);
                }
                vec![]
            }
            Inside::Walk(v) => v.tick(p, &mut self.wood, &mut self.synth),
        };
        for g in gains {
            match g {
                Gain::Save => self.autosave(),
                Gain::Friend(k) => {
                    let sp = k.sp as usize;
                    (self.seen[sp], self.friend[sp]) = (true, true);
                    let full = self.party.len() >= 6;
                    if full {
                        self.lodge.push(k);
                    } else {
                        self.party.push(k);
                    }
                    if let Inside::Walk(v) = i {
                        v.full = full;
                    }
                    self.autosave();
                }
                Gain::Home(why) => {
                    let Inside::Walk(v) = i else { continue };
                    self.wood.lit = None;
                    let names: Vec<&str> =
                        (0..SHY.len()).filter(|k| v.lit.won >> k & 1 == 1).map(|k| SPECIES[SHY[k].sp].name).collect();
                    self.say(match why {
                        Out::Burnt => {
                            "The candle gutters and goes out. A stove door opens somewhere, and you follow the glow \
                            back to the gate."
                        }
                        Out::Early => "You blow out the candle and walk back to the gate.",
                    });
                    self.say(&match names.len() {
                        0 => "Dimity: They saw you. That's a start. They'll know you next time.".to_string(),
                        1 => format!("Dimity: {}! Oh, well done. Quietly, though.", names[0]),
                        n => format!(
                            "Dimity: {} and {}! Oh, well done. Quietly, though.",
                            names[..n - 1].join(", "),
                            names[n - 1]
                        ),
                    });
                    self.fade_to(Go::Leave);
                }
            }
        }
    }
}
fn part(wax: i32) -> &'static str {
    match wax * 100 / WAX {
        85.. => "nearly all of it",
        60.. => "most of it",
        40.. => "about half of it",
        15.. => "a good inch",
        _ => "only a stub",
    }
}
