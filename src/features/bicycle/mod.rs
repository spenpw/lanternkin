//! Getting about faster: always running, the Lamplighter's Bicycle, and the places made for it.
//!
//! The bicycle never touches the rules of walking. It only changes how fast the next tile arrives (`pace`), which way a
//! held button steers (`steer`) and how things look, so every tile is still stepped on one at a time and doors, keepers
//! and wild kin work as they do on foot. All checked by `tests/bicycle.rs`.
//! - `Wheels::on` is what the player wants. Whether they are riding right now (`cycling`) also depends on the place, so
//!   the bicycle waits at the door by itself and is there again on the way out.
//! - A place can be ridden in if it lies under open sky and holds no puzzles: see `rides`. New maps need nothing.
//! - Nobody and nothing here is drawn on a map. `FOLK` and `ROADS` name their tiles, so the maps stay as they were.
pub mod art;
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::features::skills;
use crate::features::{hooks, Feature};
pub use crate::flags::bicycle::*;
use crate::game::Figure;
use crate::game::{Event, Game, Pad, WAYS};
use crate::world::maps::*;

pub static FEATURE: Feature = Feature {
    save: |g| g.wheels.to_save(),
    load: |g, key, n| {
        if key == "wheels" {
            g.wheels.load(n);
        }
    },
    forget: |g| g.wheels = Default::default(),
    enter: |g, _| g.wheels_arrive(),
    frame: Game::wheels_frame,
    steer: |g| g.cycling().then(|| g.steer()),
    pace: |g, pad| (!g.puzzle.rolling()).then(|| g.pace(pad)),
    fixed: |g, map, x, y| at(map, x, y, &g.flags).is_some(),
    strolled: |g| !g.afloat() && g.rolled(),
    touch: Game::wheel_talk,
    idle: Game::ring,
    floor: art::stones,
    stand: |g, figures| {
        for (x, y, spot) in standing(g.map, &g.flags) {
            let Spot::Who(who) = spot else {
                figures.push(Figure::own(x, y, |g, _| art::parked(&mut g.canvas)));
                continue;
            };
            if g.wants_word(who) {
                figures.push(Figure::mark(x, y, false));
            }
            figures.push(Figure::person(x, y, FOLK[who].look, g.facing_of(x, y, FOLK[who].dir)));
        }
    },
    hero: |g| (g.cycling() && !g.riding()).then_some(Game::draw_rider),
    alone: Game::cycling,
    heed: Game::heed,
    lamp: Game::headlamp,
    signs: art::errand,
    ..Feature::PLAIN
};

// ---------------------------------------------------------------- people and things
pub const TANSY: usize = 0;
pub const HESPER: usize = 1;
pub const BARM: usize = 2;
pub struct Folk {
    pub map: usize,
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    pub look: Look,
    pub after: usize,
}

pub const FOLK: [Folk; 3] = [
    Folk {
        map: WICK,
        x: 9,
        y: 2,
        dir: RIGHT,
        look: [0xe08a3a, 0x5fae8a, 0xf4cda8, 0x7a4a5a],
        after: F_START,
    },
    Folk {
        map: MOSS,
        x: 18,
        y: 7,
        dir: DOWN,
        look: [0xdcd8e4, 0x3a6f8a, 0xc98f68, 0x5a4a40],
        after: F_BEACON,
    },
    Folk {
        map: KILN,
        x: 10,
        y: 12,
        dir: RIGHT,
        look: [0x5a3a28, 0xf0e6d2, 0xe8b890, 0x8a5a48],
        after: F_ALWAYS,
    },
];

/// Where the bicycle leans until somebody takes it.
pub const LEANS: (usize, i32, i32) = (MOSS, 19, 7);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    Who(usize),
    Bicycle,
}

pub fn standing(map: usize, flags: &[bool]) -> impl Iterator<Item = (i32, i32, Spot)> + '_ {
    FOLK.iter()
        .enumerate()
        .filter(move |(_, f)| f.map == map && flags[f.after])
        .map(|(i, f)| (f.x, f.y, Spot::Who(i)))
        .chain((map == LEANS.0 && flags[F_BEACON] && !flags[F_BIKE]).then_some((LEANS.1, LEANS.2, Spot::Bicycle)))
}

pub fn at(map: usize, x: i32, y: i32, flags: &[bool]) -> Option<Spot> {
    standing(map, flags).find(|s| (s.0, s.1) == (x, y)).map(|s| s.2)
}

/// A road with glintstones set in it, the old lamplighters' markers. Only a lamp going fast wakes them, and they carry
/// it along.
pub struct Road {
    pub map: usize,
    pub x: i32,
    pub y: i32,
    pub down: bool,
    pub n: i32,
    pub gift: Ev0,
}

/// What the first clean run brings.
pub type Ev0 = (usize, i32);
/// Tiles from one stone to the next.
pub const GAP: i32 = 2;
/// The stones lie along the seam between this lane and the next one over, and either lane wakes them.
pub const ROADS: [Road; 4] = [
    Road { map: DOWNS, x: 13, y: 12, down: false, n: 7, gift: (LANTERN, 5) },
    Road { map: SHORE, x: 6, y: 6, down: false, n: 14, gift: (BRIGHT, 3) },
    Road { map: RIME, x: 20, y: 2, down: true, n: 5, gift: (HONEY, 4) },
    Road { map: FLATS, x: 7, y: 11, down: false, n: 12, gift: (EMBERSEED, 4) },
];

impl Road {
    pub fn stone(&self, i: i32) -> (i32, i32) {
        if self.down {
            (self.x, self.y + i * GAP)
        } else {
            (self.x + i * GAP, self.y)
        }
    }

    /// Which stone somebody on this tile rides over.
    pub fn stone_at(&self, x: i32, y: i32) -> Option<i32> {
        let (along, across) = if self.down { (y - self.y, x - self.x) } else { (x - self.x, y - self.y) };
        ((0..=1).contains(&across) && along >= 0 && along % GAP == 0 && along / GAP < self.n).then_some(along / GAP)
    }

    /// On the road, between its first stone and its last.
    pub fn holds(&self, x: i32, y: i32) -> bool {
        let (along, across) = if self.down { (y - self.y, x - self.x) } else { (x - self.x, y - self.y) };
        (0..=1).contains(&across) && (0..=(self.n - 1) * GAP).contains(&along)
    }
}

/// Frames a woken stone waits for the next one.
pub const PATIENCE: u64 = 40;
/// A run along a road's stones: road, last stone, how many in a row, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Streak {
    pub road: usize,
    pub last: i32,
    pub way: i32,
    pub n: i32,
    pub at: u64,
}

/// Buns from Kilnrow to Wickhollow. Frames since they left the oven, counted only while you are free to move.
pub const HOT: i32 = 810;
pub const WARM: i32 = 60 * 25;
/// The road they take. Anywhere else is a detour too far.
pub const ROUTE: [usize; 5] = [KILN, CAVE, MOSS, FERN, WICK];

pub enum Act {
    Own,
    Always,
    Buns,
}

// ---------------------------------------------------------------- state
#[derive(Default, Clone)]
pub struct Wheels {
    /// The player would like to be riding.
    pub on: bool,
    /// Walking runs, and holding B walks.
    pub always: bool,
    /// Times mounted, up to 9. The first few come with a reminder.
    pub rides: i32,
    /// Roads whose stones have all been woken in one go, one bit each.
    pub roads: i32,
    /// Fastest delivery so far in frames, or 0.
    pub best: i32,
    pub errand: Option<i32>,
    pub streak: Option<Streak>,
    /// Tiles covered without stopping.
    pub run: i32,
    /// 0 to 1: how brightly the lamp burns. It follows the speed.
    pub glow: f32,
    /// How far the view looks ahead, in real pixels.
    pub lead: (f32, f32),
    /// Pedal turns, in 48ths of a tile.
    pub(crate) turns: i32,
    pub(crate) bell: i32,
    pub(crate) hop: i32,
    pub(crate) still: i32,
    /// Directions held, oldest first.
    held: Vec<u8>,
    /// Frames B has been down, if it went down while walking about.
    press: i32,
    seen: u64,
    coast: i32,
}

/// Longer than this and B is being held, not tapped.
pub const TAP: i32 = 14;
/// How many tiles the bicycle rolls on while waiting for a turning.
const COAST: i32 = 2;

impl Wheels {
    pub fn to_save(&self) -> String {
        format!("wheels {} {} {} {} {}\n", self.on as i32, self.always as i32, self.rides, self.roads, self.best)
    }

    pub fn load(&mut self, n: &[i32]) {
        let v = |i: usize| n.get(i).copied().unwrap_or(0);
        *self = Wheels {
            on: v(0) == 1,
            always: v(1) == 1,
            rides: v(2).clamp(0, 9),
            roads: v(3).clamp(0, (1 << ROADS.len()) - 1),
            best: v(4).clamp(0, 999_999),
            ..Default::default()
        };
    }
}

/// Under the open sky and away from puzzles, or in Cinder Hollow, which was a cart road once.
pub fn rides(map: usize) -> bool {
    (skills::open_sky(map) && !trial(map)) || map == CAVE
}

/// The Wardens' trials and the legends' lairs are puzzles, even those out of doors.
fn trial(map: usize) -> bool {
    (FROGWALK..=STAIR).contains(&map) || (FROSTLIGHT..=FIRSTSTAR).contains(&map)
}

fn why_not(map: usize) -> &'static str {
    if trial(map) || MAPS[map].entities.iter().any(|e| matches!(e.2, Entity::Piece(_))) {
        return "These old stones want careful feet.";
    }
    match MAPS[map].biome {
        Biome::Deep => "It's a bicycle, not a submarine.",
        Biome::Cave => "Too deep and dark to ride down here.",
        Biome::Buried => "It has stood for so long without anybody ringing a bell in it.",
        Biome::Tower => "Not on these stairs. They're old.",
        _ => "The bicycle waits outside. It drips.",
    }
}

/// A rising scale for the stones, five notes to the octave.
fn note(i: i32) -> f32 {
    392.0 * 2f32.powf(([0, 2, 4, 7, 9][i as usize % 5] + 12 * (i / 5)) as f32 / 12.0)
}

/// How the bicycle meets the rest of the game..
impl Game {
    /// On the bicycle at this moment.
    pub fn cycling(&self) -> bool {
        self.wheels.on && self.flags[F_BIKE] && rides(self.map) && !self.afloat()
    }

    /// Every frame that the player is free to move: buttons, lamp, view and the buns' clock.
    pub(crate) fn wheels_frame(&mut self, pad: &Pad) {
        let free = self.events.is_empty();
        let w = &mut self.wheels;
        if w.seen + 1 != self.ticks {
            (w.press, w.still) = (0, 0);
        }
        w.seen = self.ticks;
        for (b, d) in WAYS {
            if !pad.held(b) {
                w.held.retain(|h| *h != d);
            } else if !w.held.contains(&d) {
                w.held.push(d);
            }
        }
        w.bell = (w.bell - 1).max(0);
        w.hop = (w.hop - 1).max(0);
        w.still = if self.stride == 0 && w.held.is_empty() { w.still + 1 } else { 0 };
        if w.still > 0 {
            (w.run, w.coast) = (0, 0);
        }
        if let (Some(t), true) = (&mut w.errand, free) {
            *t += 1;
        }
        let mut tapped = false;
        if pad.hit(Pad::B) {
            w.press = 1;
        } else if w.press > 0 {
            if pad.held(Pad::B) {
                w.press += 1;
            } else {
                tapped = w.press <= TAP;
                w.press = 0;
            }
        }
        if tapped && free {
            self.mount();
        }
        self.look_ahead();
    }

    /// The lamp follows the speed, and the view slides ahead of it.
    fn look_ahead(&mut self) {
        let (riding, moving) = (self.cycling(), self.stride > 0);
        let (dx, dy) = delta(self.dir);
        let w = &mut self.wheels;
        let quick = if !riding || !moving { 0.0 } else { (w.run as f32 / 6.0).min(1.0) };
        w.glow += (quick - w.glow) * if quick > w.glow { 0.06 } else { 0.03 };
        let reach = if quick > 0.3 { 84.0 * quick } else { 0.0 };
        for (v, to) in [(&mut w.lead.0, dx as f32 * reach), (&mut w.lead.1, dy as f32 * reach * 0.8)] {
            *v += (to - *v) * 0.035;
            if (*v - to).abs() < 0.4 {
                *v = to;
            }
        }
    }

    /// A tap of B.
    pub(crate) fn mount(&mut self) {
        if !self.flags[F_BIKE] {
            return;
        }
        let no = if self.afloat() {
            "The bicycle never learned to swim."
        } else if !rides(self.map) {
            why_not(self.map)
        } else {
            ""
        };
        if !no.is_empty() {
            self.synth.sfx(Sfx::Bump);
            self.toast = (110, no.into());
            return;
        }
        let w = &mut self.wheels;
        w.on = !w.on;
        (w.run, w.hop, w.streak) = (0, 12, None);
        if w.on {
            w.rides = (w.rides + 1).min(9);
        }
        self.synth.sfx(if self.wheels.on { Sfx::Mount } else { Sfx::Clunk });
    }

    /// How much of a tile, in 48ths, the next frame covers.
    pub(crate) fn pace(&mut self, pad: &Pad) -> i32 {
        let b = pad.held(Pad::B);
        if !self.cycling() {
            self.wheels.run = 0;
            return if b != self.wheels.always { 7 } else { 4 };
        }
        let tile = self.this_map().tile(self.x, self.y);
        let stones = self
            .wheels
            .streak
            .is_some_and(|s| s.n > 3 && ROADS[s.road].map == self.map && ROADS[s.road].holds(self.x, self.y));
        let w = &mut self.wheels;
        // The first call of each step.
        if self.stride == 1 {
            w.run = (w.run + 1).min(99);
            if w.run > 4 && w.run % 2 == 0 {
                self.synth.sfx(Sfx::Spoke);
            }
        }
        // Holding B squeezes the brake. A tap must not, or getting off would jolt.
        let v = if b && !(1..=TAP).contains(&w.press) {
            w.run = 0;
            4
        } else if wild_tile(tile) || w.run < 2 {
            8
        } else if stones {
            16
        } else if w.run > 3 && matches!(tile, ':' | '=') {
            12
        } else {
            10
        };
        w.turns = (w.turns + v) % (48 * 64);
        v
    }

    /// Which way to go next. The button pressed last leads, and while its way is shut the bicycle keeps rolling for a
    /// tile or two, so a turning taken early still works.
    pub(crate) fn steer(&mut self) -> Option<u8> {
        let shut = |g: &Self, d: u8| {
            let q = delta(d);
            g.blocked(g.map, g.x + q.0, g.y + q.1)
        };
        let want = *self.wheels.held.last()?;
        if let Some(&d) = self.wheels.held.iter().rev().find(|&&d| !shut(self, d)) {
            self.wheels.coast = 0;
            return Some(d);
        }
        let (q, on) = (delta(want), delta(self.dir));
        let (ahead, next) = ((self.x + on.0, self.y + on.1), (self.x + q.0, self.y + q.1));
        let m = self.this_map();
        // Stop for people and things worth facing, and never roll through a door nobody asked for.
        let company = m.ent(next.0, next.1).is_some() || hooks::fixed(self, self.map, next.0, next.1);
        if want >> 1 != self.dir >> 1
            && self.wheels.run > 0
            && self.wheels.coast < COAST
            && !company
            && !shut(self, self.dir)
            && m.ent(ahead.0, ahead.1).is_none()
        {
            self.wheels.coast += 1;
            return Some(self.dir);
        }
        self.wheels.run = 0;
        Some(want)
    }

    /// A with nothing in front of you. Townsfolk look round.
    pub(crate) fn ring(&mut self) {
        if self.cycling() {
            self.wheels.bell = 70;
            self.synth.sfx(Sfx::Ting);
        }
    }

    /// Who has something new to say, for the mark over their head.
    pub(crate) fn wants_word(&self, who: usize) -> bool {
        match who {
            TANSY => !self.flags[F_RUN] || self.wheels.errand.is_some(),
            HESPER => !self.flags[F_BIKE],
            _ => self.flags[F_BIKE] && self.wheels.best == 0 && self.wheels.errand.is_none(),
        }
    }

    /// How much further the lamp reaches in the dark. A kin that shines still reaches further.
    pub(crate) fn headlamp(&self) -> f32 {
        if self.cycling() {
            8.0 + 34.0 * self.wheels.glow
        } else {
            0.0
        }
    }

    /// Which way somebody nearby turns when the bell rings.
    pub(crate) fn heed(&self, x: i32, y: i32) -> Option<u8> {
        let (dx, dy) = (self.x - x, self.y - y);
        if self.wheels.bell == 0 || dx.abs() + dy.abs() > 7 {
            return None;
        }
        Some(if dx.abs() > dy.abs() {
            if dx > 0 {
                RIGHT
            } else {
                LEFT
            }
        } else if dy > 0 {
            DOWN
        } else {
            UP
        })
    }

    /// The end of a step on dry land. True if somebody has something to say.
    pub(crate) fn rolled(&mut self) -> bool {
        if self.cycling() {
            self.stones();
        }
        let (m, x, y) = (self.map, self.x, self.y);
        if m == WICK && self.flags[F_START] && (9..=12).contains(&x) && (1..=3).contains(&y) {
            if self.wheels.errand.is_some() {
                self.delivered();
                return true;
            }
            if !self.flags[F_RUN] {
                self.hail(TANSY);
                self.teach_running();
                return true;
            }
        }
        // One new friend at a time: Hesper doesn't call out while Corrie is still about, but can be spoken to.
        if m == MOSS
            && self.flags[F_BEACON]
            && self.flags[crate::story::corrie::LAKE]
            && !self.flags[F_BIKE]
            && (16..=20).contains(&x)
            && (7..=10).contains(&y)
        {
            self.hail(HESPER);
            self.offer();
            return true;
        }
        false
    }

    fn hail(&mut self, who: usize) {
        self.synth.sfx(Sfx::Alert);
        self.events.push_back(Event::Emote(FOLK[who].x, FOLK[who].y, 0));
    }

    fn stones(&mut self) {
        let Some((r, road)) = ROADS.iter().enumerate().find(|(_, r)| r.map == self.map) else {
            return;
        };
        let now = self.ticks;
        let old = self.wheels.streak.filter(|s| s.road == r && now - s.at <= PATIENCE);
        let Some(i) = road.stone_at(self.x, self.y).filter(|_| self.wheels.run > 0) else {
            return;
        };
        let s = match old {
            Some(s) if s.last == i => return,
            Some(s) if (s.last - i).abs() == 1 && (s.way == 0 || s.way == i - s.last) => {
                Streak { last: i, way: i - s.last, n: s.n + 1, at: now, road: r }
            }
            _ => Streak { road: r, last: i, way: 0, n: 1, at: now },
        };
        self.synth.note(note(s.n - 1));
        self.wheels.streak = Some(s);
        if s.n < road.n {
            return;
        }
        self.synth.sfx(Sfx::Solve);
        let first = self.wheels.roads >> r & 1 == 0;
        self.wheels.roads |= 1 << r;
        let all = self.wheels.roads.count_ones() as usize;
        self.toast = (
            150,
            if first {
                format!("Every glintstone awake! Roads: {all}/{}", ROADS.len())
            } else {
                "Every glintstone awake!".into()
            },
        );
        // The gift is in the bag before anything is said, so nothing can come between them.
        if first {
            let (it, n) = road.gift;
            self.bag[it] = (self.bag[it] + n).min(99);
            self.say(&format!(
                "The whole road is shining. Something rolls out from under the last stone.\nYou found {} x{n}!",
                ITEMS[it].name
            ));
            self.autosave();
        }
    }

    // ------------------------------------------------------------ talking
    fn teach_running(&mut self) {
        self.flags[F_RUN] = true;
        self.say(
            "Tansy: Wait, wait! You can run, you know. Everybody walks everywhere, looking worried.\n\
            Hold down the button you'd use to say no, and off you go. Me, I never stop.",
        );
        self.events.push_back(Event::Ask(
            "Shall we say you ALWAYS run? Then holding that button walks instead.\n\
            You can change your mind in the menu, under Options."
                .into(),
            vec![Event::Wheels(Act::Always)],
        ));
    }

    fn offer(&mut self) {
        self.say(
            "Hesper: Hold up, lamplighter! Was that you, waking the Moss Light?\n\
            I'm Hesper. Thirty-one years I rode the lamp round, from here to the sea. Then the Hush took the road, \
            and left me the bicycle.\n\
            My knees have retired. She hasn't. A lamp like hers ought to be going somewhere, so take her.",
        );
        self.events.push_back(Event::Wheels(Act::Own));
    }

    /// A in front of somebody from here, or their bicycle.
    pub(crate) fn wheel_talk(&mut self, x: i32, y: i32) -> bool {
        let Some(s) = at(self.map, x, y, &self.flags) else { return false };
        let f = |i: usize| self.flags[i];
        match s {
            Spot::Bicycle => self.offer(),
            Spot::Who(HESPER) if !f(F_BIKE) => self.offer(),
            Spot::Who(HESPER) => {
                let done = self.wheels.roads.count_ones() as usize;
                self.say(if done == ROADS.len() {
                    "Hesper: All four roads awake! I saw the sky go gold from my window, and I rang a saucepan.\n\
                    She was never mine, you know. I was only keeping her warm for you."
                } else if f(F_BEACON + 2) {
                    "Hesper: There are glintstones out on the isles, too. The north road at Rimeholm, and right \
                    across Thunder Flats.\n\
                    Mind the gulls. They think they have right of way."
                } else {
                    "Hesper: We set glintstones in the long roads, so we could find our way home. They only wake for \
                    a lamp in a hurry.\n\
                    The road over Buttercup Down has some, and Gullstep Shore. Wake a whole road in one go, and see \
                    what it was keeping."
                });
                if done > 0 && done < ROADS.len() {
                    self.say(&format!("Roads awake: {done} of {}.", ROADS.len()));
                }
            }
            Spot::Who(TANSY) if self.wheels.errand.is_some() => self.delivered(),
            Spot::Who(TANSY) if !f(F_RUN) => self.teach_running(),
            Spot::Who(TANSY) => self.say(if f(F_BUNS) {
                "Tansy: Barm's buns are the best thing in the world. Tell him I said so. Tell him quickly."
            } else if f(F_BIKE) {
                "Tansy: That's Hesper's bicycle! Ring the bell! Ring it again!\n\
                Barm in Kilnrow bakes buns, but nobody ever got one here warm. You could."
            } else if f(F_BEACON) {
                "Tansy: Old Hesper is out by the houses in Mossmere, holding on to her bicycle. She says she's \
                waiting for somebody with good knees.\n\
                You've got knees!"
            } else {
                "Tansy: I've run round the pond eleven times today. The fish are dizzy."
            }),
            Spot::Who(_) => {
                self.say(if self.wheels.errand.is_some() {
                    "Barm: You're still here? They're cooling! I'll wrap you some fresh ones."
                } else if self.wheels.best > 0 {
                    "Barm: Another tray's just out. Tansy writes every day, you know. Mostly the word 'bun'."
                } else if f(F_BIKE) {
                    "Barm: Is that Hesper's bicycle? Then listen. There's a girl in Wickhollow, Tansy, who has never \
                    had a bun that was still warm.\n\
                    It's Cinder Hollow, Mossmere, Fernway, and she'll be by the north road."
                } else {
                    "Barm: There's a girl in Wickhollow who has never had a bun that was still warm. It's too far to \
                    walk before they cool.\n\
                    Old Hesper in Mossmere could have done it, on that bicycle of hers."
                });
                self.events.push_back(Event::Ask(
                    "Barm: Buns, straight from the oven! Will you race them to Tansy, before they go cold?".into(),
                    vec![Event::Wheels(Act::Buns)],
                ));
            }
        }
        true
    }

    fn delivered(&mut self) {
        let Some(t) = self.wheels.errand.take() else { return };
        let record = self.wheels.best == 0 || t < self.wheels.best;
        if record {
            self.wheels.best = t;
        }
        self.hail(TANSY);
        let (say, pay) = if t <= HOT {
            ("Tansy: They're HOT! Hot hot hot. Oh, they're wonderful. Hot!", 40)
        } else if t <= WARM {
            ("Tansy: Still warm in the middle! Next time I want it to steam.", 25)
        } else {
            ("Tansy: It's stone cold. I'm having it anyway. Thank you!", 10)
        };
        self.say(say);
        self.say(&format!(
            "From oven to Tansy in {} seconds.{}",
            clock(t),
            if record { " Your best yet!" } else { "" }
        ));
        self.coins += pay;
        self.toast = (150, format!("+{pay} coins"));
        if t <= HOT && !self.flags[F_BUNS] {
            self.say("Tansy: You should have this. It fell off a cart. I'm far too fast to need it.");
            self.events.extend([Event::Flag(F_BUNS), Event::Charm(SWIFT_BELL)]);
        }
        self.autosave();
    }
    pub(crate) fn wheels_act(&mut self, a: Act) {
        match a {
            Act::Own => {
                self.flags[F_BIKE] = true;
                self.synth.sfx(Sfx::Level);
                self.synth.sfx(Sfx::Ting);
                self.open(
                    "The Lamplighter's Bicycle is yours!\n\
                    Outdoors, tap B to get on, and tap it again to get off. Hold it to ride gently.\n\
                    With a clear road ahead, A rings the bell. And the faster you pedal, the brighter she shines.",
                    None,
                );
                self.autosave();
            }
            Act::Always => {
                self.wheels.always = true;
                self.synth.sfx(Sfx::Ok);
                self.autosave();
            }
            Act::Buns => {
                self.wheels.errand = Some(0);
                self.synth.sfx(Sfx::Ting);
            }
        }
    }

    /// Called on every arrival, before anything else hears of it.
    pub(crate) fn wheels_arrive(&mut self) {
        self.wheels.streak = None;
        let flew = matches!(self.events.front(), Some(Event::Skill(skills::Act::Fly(..))));
        if self.wheels.errand.is_some() && (flew || !ROUTE.contains(&self.map)) {
            self.wheels.errand = None;
            self.toast = (
                150,
                if flew {
                    "The wind up there cooled the buns."
                } else {
                    "The buns went cold on the way."
                }
                .into(),
            );
        }
    }
}

/// Frames as seconds, to a tenth.
pub fn clock(t: i32) -> String {
    format!("{}.{}", t / 60, t % 60 / 6)
}
