//! Battle rules. No drawing here: each turn yields a list of `Step`s the UI plays back.
pub mod arena;
use crate::data::*;
use crate::story::{self, Trick};

#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 32) as u32
    }
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
    pub fn pct(&mut self, p: u32) -> bool {
        self.below(100) < p
    }
}

pub const MAX_LVL: u8 = 50;

#[derive(Clone, Debug, PartialEq)]
pub struct Kin {
    pub sp: u16,
    pub lvl: u8,
    pub xp: i32,
    pub hp: i32,
    pub status: Status,
    pub moves: Vec<u8>,
    /// Personality: index into TEMPERS.
    pub temper: u8,
    /// Inborn gifts for HP, Attack, Guard, Speed: 0 to 15, 7 being ordinary.
    pub gift: [u8; 4],
    /// Training points spent, up to 20 in each; one is earned per level.
    pub train: [u8; 4],
    pub charm: u8,
    pub gild: bool,
    /// Which of the species' two traits it was born with.
    pub knack: u8,
    /// Moves it was taught, on top of those it learns by growing. See lessons.rs.
    pub taught: Vec<u8>,
    /// The name painted on its lantern, if it has one. Made by names.rs only, so it is always safe to draw and save.
    pub nick: Option<&'static str>,
    /// Its flame has been read, so its page shows its gifts. See flame.rs.
    pub read: bool,
}

impl Kin {
    pub fn new(sp: u16, lvl: u8) -> Self {
        let mut k = Kin {
            sp,
            lvl,
            xp: 0,
            hp: 0,
            status: Status::Fine,
            moves: vec![],
            temper: 0,
            gift: [7; 4],
            train: [0; 4],
            charm: 0,
            gild: false,
            knack: 0,
            taught: vec![],
            nick: None,
            read: false,
        };
        let known = k.known();
        k.moves = known[known.len().saturating_sub(4)..].to_vec();
        // Always keep a free attack available.
        if !k.moves.iter().any(|&m| MOVES[m as usize].cost == 0 && MOVES[m as usize].pow > 0) {
            let free = known.iter().rev().find(|&&m| MOVES[m as usize].cost == 0 && MOVES[m as usize].pow > 0);
            if let Some(&f) = free {
                k.moves[0] = f;
            }
        }
        k.hp = k.max_hp();
        k
    }
    /// A kin met in the wild, with its own temper, gifts and trait. About one in two hundred is gilded.
    pub fn wild(sp: u16, lvl: u8, r: &mut Rng) -> Self {
        let mut k = Kin::new(sp, lvl);
        k.temper = r.below(TEMPERS.len() as u32) as u8;
        k.gild = r.below(200) == 0;
        k.gift = std::array::from_fn(|_| if k.gild { 10 + r.below(6) } else { r.below(16) } as u8);
        k.knack = r.below(2) as u8;
        k.hp = k.max_hp();
        k
    }
    pub fn talent(&self) -> Trait {
        self.species().traits[self.knack as usize & 1]
    }
    pub fn points_left(&self) -> i32 {
        self.lvl as i32 - self.train.iter().map(|t| *t as i32).sum::<i32>()
    }
    pub fn species(&self) -> &'static Species {
        &SPECIES[self.sp as usize]
    }
    /// What it is called: its own name, or else its species. For the species alone, ask `species().name`.
    pub fn name(&self) -> &'static str {
        self.nick.unwrap_or(self.species().name)
    }
    /// All moves this kin has learned so far, oldest first, then those it was taught.
    pub fn known(&self) -> Vec<u8> {
        let mut v = vec![];
        for (l, m) in learnset(self.sp as usize) {
            if l <= self.lvl && !v.contains(&m) {
                v.push(m);
            }
        }
        for &m in &self.taught {
            if !v.contains(&m) {
                v.push(m);
            }
        }
        v
    }
    pub fn max_hp(&self) -> i32 {
        let (b, l) = (self.species().base[0], self.lvl as i32);
        let b = b + (self.gift[0] as i32 - 7) / 2;
        (10 + l + b * (l + 6) / 42) * (100 + self.train[0] as i32) / 100
    }
    pub fn stat(&self, i: usize) -> i32 {
        let b = self.species().base[i + 1] + (self.gift[i + 1] as i32 - 7) / 2;
        let t = TEMPERS[self.temper as usize % TEMPERS.len()];
        let mood = 100 + if t.1 == i { 10 } else { 0 } - if t.2 == i { 10 } else { 0 };
        (4 + b * (self.lvl as i32 + 10) / 32) * (100 + self.train[i + 1] as i32) / 100 * mood / 100
    }
    pub fn xp_need(&self) -> i32 {
        let l = self.lvl as i32;
        10 + 5 * l + l * l * 6 / 10
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn heal_full(&mut self) {
        self.hp = self.max_hp();
        self.status = Status::Fine;
    }
    /// Can this item do anything right now?
    pub fn can_use(&self, item: usize) -> bool {
        match item {
            DEW | HONEY => self.alive() && self.hp < self.max_hp(),
            BALM => self.alive() && self.status != Status::Fine,
            EMBERSEED => !self.alive(),
            FERNHEART..=DAYHEART => self.alive() && self.species().alt.iter().any(|a| a.0 == item),
            _ => false,
        }
    }
    pub fn apply(&mut self, item: usize) {
        match item {
            DEW => self.hp = (self.hp + 25).min(self.max_hp()),
            HONEY => self.hp = (self.hp + 70).min(self.max_hp()),
            BALM => self.status = Status::Fine,
            EMBERSEED => self.hp = self.max_hp() / 2,
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foe {
    Wild,
    Keeper(usize),
    Boss,
    /// One of a kind; the number is its story flag.
    Rare(usize),
    /// A round of the endless trial.
    Trial(u32),
}
impl Foe {
    pub fn wild(self) -> bool {
        matches!(self, Foe::Wild | Foe::Rare(_))
    }
    /// The story flag this battle is about, if any.
    pub fn flag(self) -> Option<usize> {
        match self {
            Foe::Keeper(f) | Foe::Rare(f) => Some(f),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Won,
    Lost,
    Fled,
    Caught,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Move(usize),
    Brace,
    Item(usize, usize),
    Swap(usize),
    Flee,
}

/// Sides: 0 is the player, 1 is the foe.
#[derive(Clone, Debug)]
pub enum Step {
    Say(String),
    Strike(usize, Ty),
    Aura(usize, u32),
    Hp(usize, i32),
    Focus(usize, i32),
    Mood(usize, Status),
    Faint(usize),
    Enter(usize, usize),
    Lantern(u32, bool),
    Xp(f32),
    Level(u8),
    Sky(Weather),
}

#[derive(Clone, Copy, Default)]
pub struct Side {
    pub at: usize,
    pub stage: [i32; 3],
    pub focus: i32,
    pub brace: bool,
    pub fresh: bool,
    pub ribbon: bool,
}

pub struct Battle {
    pub foe: Foe,
    pub mine: Vec<Kin>,
    pub theirs: Vec<Kin>,
    pub side: [Side; 2],
    pub steps: Vec<Step>,
    pub over: Option<Outcome>,
    pub need_swap: bool,
    /// For each foe, which of my kin have faced it. They earn full glow when it is beaten.
    pub fought: Vec<Vec<bool>>,
    flee_tries: u32,
    pub sky: Weather,
    sky_left: i32,
    /// Weather native to the place, which returns when called weather passes.
    home_sky: Weather,
    foe_swaps: u32,
    foe_heals: u32,
    phase: u32,
    /// Species beaten, for quests and materials.
    pub downed: Vec<u16>,
    /// Which of my kin gained a level.
    pub grew: Vec<bool>,
    /// Added to the rival's skill by the difficulty setting.
    pub edge: i32,

    // What a trick (see story::Trick) needs to know, kept for every battle. Index 0 is the player.
    pub trick: Option<&'static Trick>,
    /// Turns finished so far.
    pub turns: i32,
    /// What each side chose this turn, the move it really got to use, and the HP that moves took from it.
    pub acts: [Option<Action>; 2],
    pub used: [Option<u8>; 2],
    pub took: [i32; 2],
    /// The trick's own memory.
    pub notes: [i32; 8],
    /// How many more things may be taken from the bag, where that is counted.
    pub ration: Option<i32>,
    /// Shows a wild kin's temper and trait.
    pub reveal: bool,
    /// How well lanterns work, in per cent. With 0 they don't: this one can't be befriended.
    pub warmth: i32,
}

const MAX_FOCUS: i32 = 6;

/// Glow slows down for a kin ahead of its foe and speeds up for one behind, 15 per cent a level. That way keepers met
/// late or in any number don't carry a party past the story. Wild kin never fall below `WILD_LEAST`: they are always
/// some levels behind the next Warden, and training on them has to stay worth the walk.
pub fn glow_pct(foe: i32, mine: i32, wild: bool) -> i32 {
    (100 + 15 * (foe - mine)).clamp(if wild { WILD_LEAST } else { 10 }, 130)
}
const WILD_LEAST: i32 = 70;

impl Battle {
    pub fn new(foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Self {
        Self::under(Weather::Clear, foe, mine, theirs)
    }
    pub fn under(sky: Weather, foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Self {
        let at = mine.iter().position(|k| k.alive()).expect("battle needs a healthy kin");
        let s = Side { focus: 2, ..Default::default() };
        let mut b = Battle {
            foe,
            side: [Side { at, ..s }, s],
            steps: vec![],
            over: None,
            need_swap: false,
            fought: vec![vec![false; mine.len()]; theirs.len()],
            grew: vec![false; mine.len()],
            edge: 0,
            mine,
            flee_tries: 0,
            sky,
            sky_left: 0,
            home_sky: sky,
            foe_swaps: 0,
            foe_heals: 0,
            phase: 0,
            downed: vec![],
            theirs,
            trick: foe.flag().and_then(story::trick),
            turns: 0,
            acts: [None; 2],
            used: [None; 2],
            took: [0; 2],
            notes: [0; 8],
            ration: None,
            reveal: false,
            warmth: 100,
        };
        let n = b.kin(1).name();
        if b.kin(1).gild {
            b.say("Something glitters...");
        }
        b.say(match foe {
            Foe::Rare(_) => format!("The air goes very still. {n} is watching you."),
            Foe::Trial(r) => format!("Round {r}! {n} steps out of the lamplight!"),
            Foe::Wild => format!("A wild {n} wanders into the light!"),
            Foe::Keeper(k) => format!("{} calls on {n}!", keeper(k).map_or("Someone", |k| k.name)),
            Foe::Boss => "The Hush gathers itself into the shape of a stag. Umbrahart!".into(),
        });
        if sky != Weather::Clear {
            b.steps.push(Step::Sky(sky));
        }
        b.enter(1, 0);
        b.enter(0, at);
        if let Some(t) = b.trick {
            (t.start)(&mut b);
        }
        b
    }
    /// The weather this battle settles back to, from now on.
    pub fn set_sky(&mut self, w: Weather) {
        if w == self.home_sky && w == self.sky {
            return;
        }
        (self.home_sky, self.sky, self.sky_left) = (w, w, 0);
        self.steps.push(Step::Sky(w));
    }
    pub fn kin(&self, s: usize) -> &Kin {
        if s == 0 {
            &self.mine[self.side[0].at]
        } else {
            &self.theirs[self.side[1].at]
        }
    }
    pub(crate) fn kin_mut(&mut self, s: usize) -> &mut Kin {
        if s == 0 {
            &mut self.mine[self.side[0].at]
        } else {
            &mut self.theirs[self.side[1].at]
        }
    }
    pub(crate) fn say(&mut self, s: impl Into<String>) {
        self.steps.push(Step::Say(s.into()))
    }
    pub(crate) fn label(&self, s: usize) -> String {
        let n = self.kin(s).name();
        if s == 0 || matches!(self.foe, Foe::Boss | Foe::Rare(_)) {
            n.into()
        } else if self.foe == Foe::Wild {
            format!("Wild {n}")
        } else {
            format!("Rival {n}")
        }
    }
    pub(crate) fn enter(&mut self, s: usize, at: usize) {
        let k = if s == 0 { &self.mine[at] } else { &self.theirs[at] };
        let (t, charm) = (k.talent(), k.charm);
        let focus = 2 + if t == Trait::Hoarder { 2 } else { 0 } + if charm == FOCUS_KNOT { 1 } else { 0 };
        self.side[s] = Side { at, focus, fresh: true, ribbon: charm == RIBBON, ..Default::default() };
        if self.kin(0).alive() {
            self.fought[self.side[1].at][self.side[0].at] = true;
        }
        if s == 0 {
            let n = self.kin(0).name();
            self.say(format!("Shine, {n}!"));
        }
        self.steps.push(Step::Enter(s, at));
        self.steps.push(Step::Focus(s, focus));
        let l = self.label(s);
        let sky = match t {
            Trait::Sunbringer => Weather::Sun,
            Trait::Rainbringer => Weather::Rain,
            Trait::Windcaller => Weather::Gale,
            Trait::Fogweaver => Weather::Fog,
            _ => Weather::Clear,
        };
        if sky != Weather::Clear && sky != self.sky {
            self.say(format!("{l}'s {}!", t.info().0));
            self.call_sky(sky, charm == VANE);
        }
        if t == Trait::Quickstep {
            self.side[s].stage[2] = 1;
            self.say(format!("{l}'s Quickstep! It darts in."));
        }
    }
    pub(crate) fn call_sky(&mut self, w: Weather, long: bool) {
        self.sky = w;
        self.sky_left = if long { 9 } else { 5 };
        self.steps.push(Step::Sky(w));
        self.say(match w {
            Weather::Sun => "The sun blazes down.",
            Weather::Rain => "Rain begins to fall.",
            Weather::Gale => "A high wind picks up.",
            Weather::Fog => "Fog rolls across the field.",
            _ => "The sky clears.",
        });
    }
    pub(crate) fn set_focus(&mut self, s: usize, f: i32) {
        self.side[s].focus = f.clamp(0, MAX_FOCUS);
        self.steps.push(Step::Focus(s, self.side[s].focus));
    }
    pub(crate) fn stat(&self, s: usize, i: usize) -> f32 {
        let st = self.side[s].stage[i] as f32;
        let m = if st >= 0.0 { 1.0 + st * 0.35 } else { 1.0 / (1.0 - st * 0.35) };
        let c = if i == 2 && self.kin(s).status == Status::Chill { 0.5 } else { 1.0 };
        let k = self.kin(s);
        let charm = match (i, k.charm) {
            (0, WHETSTONE) => 1.16,
            (1, OAK_BUTTON) | (2, SWIFT_BELL) => 1.2,
            _ => 1.0,
        };
        let run = if i == 2
            && matches!((k.talent(), self.sky), (Trait::SunRunner, Weather::Sun) | (Trait::WindRider, Weather::Gale))
        {
            1.5
        } else {
            1.0
        };
        k.stat(i) as f32 * m * c * charm * run
    }
    pub fn cost(&self, s: usize, mv: &Move) -> i32 {
        mv.cost - if mv.cost >= 2 && self.kin(s).talent() == Trait::Frugal { 1 } else { 0 }
    }
    pub fn estimate(&self, s: usize, mv: &Move) -> f32 {
        if mv.pow == 0 {
            return 0.0;
        }
        let (a, d) = (self.kin(s), self.kin(1 - s));
        let own = if a.species().types().contains(&mv.ty) { 1.25 } else { 1.0 };
        let eff = d.species().takes(mv.ty);
        let pow = if mv.fx == Fx::Spend { mv.pow * self.side[s].focus.max(1) } else { mv.pow };
        let mut k = own * eff * self.sky.boost(mv.ty);
        if eff > 1.0 && a.charm == PRISM {
            k *= 1.2;
        }
        if own > 1.0 && a.talent() == Trait::Kindled && a.hp * 3 < a.max_hp() {
            k *= 1.35;
        }
        if reaction(d.status, mv.ty).is_some() {
            k *= 1.4;
        }
        if self.side[1 - s].fresh && d.talent() == Trait::RoundShell {
            k *= 0.5;
        }
        pow as f32 * self.stat(s, 0) / self.stat(1 - s, 1) * (14.0 + 2.2 * a.lvl as f32) / 125.0 * k
    }
    pub fn affordable(&self, s: usize, i: usize) -> bool {
        self.kin(s).moves.get(i).is_some_and(|&m| self.cost(s, &MOVES[m as usize]) <= self.side[s].focus)
            && self.trick.is_none_or(|t| (t.allowed)(self, s, i))
    }

    fn foe_choice(&self, rng: &mut Rng) -> Action {
        let skill = match self.foe {
            Foe::Wild => 10,
            Foe::Keeper(k) => keeper(k).map_or(50, |k| k.skill),
            Foe::Boss => 85,
            Foe::Rare(_) => 70,
            Foe::Trial(r) => (45 + r * 3).min(95),
        };
        let skill = (skill as i32 + if self.foe.wild() { 0 } else { self.edge }).clamp(5, 98) as u32;
        let me = self.kin(1);
        if let Some(a) = self.trick.and_then(|t| (t.choose)(self, rng)) {
            return a;
        }
        if skill >= 75
            && !self.foe.wild()
            && self.foe != Foe::Boss
            && self.foe_heals == 0
            && me.hp * 10 < me.max_hp() * 3
            && rng.pct(70)
        {
            return Action::Item(HONEY, self.side[1].at);
        }
        if skill >= 60 && self.foe_swaps < 2 && !self.foe.wild() {
            // Pull a badly matched kin out if a friend would do better.
            let you = self.kin(0).species();
            let grade = |k: &Kin| {
                k.species().types().iter().map(|t| you.takes(*t)).fold(0.0, f32::max)
                    - you.types().iter().map(|t| k.species().takes(*t)).fold(0.0, f32::max)
            };
            let now = grade(me);
            let best = (0..self.theirs.len())
                .filter(|&i| i != self.side[1].at && self.theirs[i].alive())
                .max_by(|&a, &b| grade(&self.theirs[a]).total_cmp(&grade(&self.theirs[b])));
            if let Some(i) = best {
                if now < -0.3 && grade(&self.theirs[i]) > now + 0.6 && rng.pct(55) {
                    return Action::Swap(i);
                }
            }
        }
        let opts: Vec<usize> = (0..me.moves.len()).filter(|&i| self.affordable(1, i)).collect();
        if opts.is_empty() {
            return Action::Brace;
        }
        if !rng.pct(skill) {
            return Action::Move(opts[rng.below(opts.len() as u32) as usize]);
        }
        let hp = self.kin(0).hp as f32;
        let mut best = (f32::MIN, Action::Brace);
        for i in opts {
            let mv = &MOVES[me.moves[i] as usize];
            let dmg = self.estimate(1, mv).min(hp);
            let mut v = dmg * mv.acc as f32 / 100.0 - self.cost(1, mv) as f32 * 0.4;
            if dmg >= hp {
                v += 40.0;
            }
            let early = me.hp * 3 > me.max_hp() * 2;
            v += match mv.fx {
                Fx::Mend(p) if me.hp * 2 < me.max_hp() => (me.max_hp() * p / 100) as f32,
                Fx::Inflict(_, p) if self.kin(0).status == Status::Fine => p as f32 * 0.12,
                Fx::Raise(st, n) if early && self.side[1].stage[st] < 2 => 7.0 * n as f32,
                Fx::Lower(st, n) if self.side[0].stage[st] > -2 => 4.0 * n as f32,
                Fx::Gather(_) if self.side[1].focus < 2 => 11.0,
                Fx::Siphon => 2.0,
                Fx::Drain => dmg * 0.4,
                Fx::Recoil => -dmg * 0.25,
                Fx::Sky(w) if w != self.sky && early => {
                    if me.species().types().iter().any(|t| w.boost(*t) > 1.0) {
                        12.0
                    } else {
                        -10.0
                    }
                }
                Fx::Cleanse if me.status != Status::Fine || self.side[1].stage.iter().any(|s| *s < 0) => 12.0,
                _ if mv.pow == 0 => -20.0,
                _ => 0.0,
            };
            v += rng.below(5) as f32;
            if v > best.0 {
                best = (v, Action::Move(i));
            }
        }
        best.1
    }

    pub fn turn(&mut self, act: Action, rng: &mut Rng) {
        if self.over.is_some() || self.need_swap {
            return;
        }
        let theirs = self.foe_choice(rng);
        (self.acts, self.used, self.took) = ([Some(act), Some(theirs)], [None; 2], [0; 2]);
        if let Some(t) = self.trick {
            if !(t.before)(self, act, rng) {
                return;
            }
        }
        match theirs {
            Action::Swap(i) => {
                self.foe_swaps += 1;
                let (n, m) = (self.kin(1).name(), self.theirs[i].name());
                let who = self.rival();
                self.say(format!("{who} calls {n} back and sends {m}!"));
                self.enter(1, i);
            }
            Action::Item(it, i) => {
                self.foe_heals += 1;
                self.theirs[i].apply(it);
                let (who, n, hp) = (self.rival(), self.theirs[i].name(), self.theirs[i].hp);
                self.say(format!("{who} gives {n} some Honeyglow."));
                self.steps.push(Step::Aura(1, 0x9ff0b0));
                self.steps.push(Step::Hp(1, hp));
            }
            _ => {}
        }
        match act {
            Action::Swap(i) => {
                let n = self.kin(0).name();
                self.say(format!("{n}, come back and rest."));
                self.enter(0, i);
            }
            Action::Item(it, i) => {
                if it == LANTERN || it == BRIGHT {
                    if self.offer(it, rng) {
                        return;
                    }
                } else {
                    self.mine[i].apply(it);
                    let n = self.mine[i].name();
                    self.say(format!("You used {} on {n}.", ITEMS[it].name));
                    if i == self.side[0].at {
                        let (hp, st) = (self.mine[i].hp, self.mine[i].status);
                        self.steps.push(Step::Aura(0, 0x9ff0b0));
                        self.steps.push(Step::Hp(0, hp));
                        self.steps.push(Step::Mood(0, st));
                    }
                }
            }
            Action::Flee => {
                self.flee_tries += 1;
                if !self.foe.wild() {
                    self.say("There's no slipping away from this one!");
                } else if rng.pct(50 + 25 * self.flee_tries) || self.stat(0, 2) > self.stat(1, 2) {
                    self.say("You slipped away safely.");
                    self.over = Some(Outcome::Fled);
                    return;
                } else {
                    self.say("Couldn't get away!");
                }
            }
            Action::Brace => self.brace(0),
            Action::Move(_) => {}
        }
        if let Action::Brace = theirs {
            self.brace(1);
        }
        let prio = |b: &Battle, s: usize, a: Action| match a {
            Action::Move(i) => {
                let f = b.kin(s).moves.get(i).is_some_and(|&m| MOVES[m as usize].fx == Fx::First);
                b.stat(s, 2) + if f { 10000.0 } else { 0.0 } + b.trick.map_or(0.0, |t| (t.speed)(b, s))
            }
            _ => -1.0,
        };
        let (pa, pb) = (prio(self, 0, act), prio(self, 1, theirs));
        let first = if pa == pb { rng.below(2) as usize } else { (pb > pa) as usize };
        for s in [first, 1 - first] {
            if let Action::Move(i) = [act, theirs][s] {
                if self.kin(0).alive() && self.kin(1).alive() {
                    self.act(s, i, rng);
                }
            }
        }
        for s in 0..2 {
            self.turn_end(s);
        }
        if self.sky_left > 0 {
            self.sky_left -= 1;
            if self.sky_left == 0 {
                self.sky = self.home_sky;
                self.steps.push(Step::Sky(self.sky));
                self.say("The weather settles.");
            }
        }
        if self.foe == Foe::Boss && self.phase == 0 && self.kin(1).alive() && self.kin(1).hp * 2 < self.kin(1).max_hp()
        {
            self.phase = 1;
            self.say("Umbrahart's antlers flare cold blue. The Hush pours in from every corner!");
            self.kin_mut(1).status = Status::Fine;
            self.steps.push(Step::Mood(1, Status::Fine));
            self.steps.push(Step::Aura(1, 0x7fe8ff));
            self.side[1].stage = [1, 0, 0];
            self.set_focus(1, 3);
            self.call_sky(Weather::Fog, false);
        }
        self.turns += 1;
        if let Some(t) = self.trick {
            (t.after)(self, rng);
            if self.over.is_some() {
                return;
            }
        }
        self.settle();
    }

    fn turn_end(&mut self, s: usize) {
        self.side[s].brace = false;
        if !self.kin(s).alive() {
            return;
        }
        let l = self.label(s);
        if self.kin(1 - s).alive() {
            let (hp, max) = (self.kin(s).hp, self.kin(s).max_hp());
            if self.kin(s).status == Status::Scorch {
                self.say(format!("{l} smarts from the scorch."));
                self.hurt(s, (max / 14).max(1));
                if !self.kin(s).alive() {
                    return;
                }
            }
            if hp < max && self.kin(s).talent() == Trait::DewDrinker && self.sky == Weather::Rain {
                self.mend(s, (max / 12).max(1));
                self.say(format!("{l} drinks in the rain."));
            }
            if self.kin(s).hp < max && self.kin(s).charm == WARM_STONE {
                self.mend(s, (max / 18).max(1));
                self.say(format!("{l}'s Warm Stone glows."));
            }
        }
        let f = self.side[s].focus + 1;
        self.set_focus(s, f);
    }
    pub(crate) fn mend(&mut self, s: usize, n: i32) {
        let k = self.kin_mut(s);
        k.hp = (k.hp + n).min(k.max_hp());
        let hp = k.hp;
        self.steps.push(Step::Aura(s, 0x9ff0b0));
        self.steps.push(Step::Hp(s, hp));
    }
    fn rival(&self) -> String {
        match self.foe {
            Foe::Keeper(k) => keeper(k).map_or("Someone", |k| k.name).into(),
            _ => "The trial".into(),
        }
    }
    /// Try to give `o` a status. `bounce` stops two Mirror Hides trading it forever.
    pub(crate) fn afflict(&mut self, o: usize, st: Status, bounce: bool) -> bool {
        let l = self.label(o);
        if !self.kin(o).alive() || self.kin(o).status != Status::Fine {
            return false;
        }
        if self.kin(o).talent() == Trait::Steadfast {
            self.say(format!("{l} is Steadfast. It shrugs that off."));
            return true;
        }
        if self.side[o].ribbon {
            self.side[o].ribbon = false;
            self.say(format!("{l}'s Clear Ribbon keeps it safe!"));
            return true;
        }
        self.kin_mut(o).status = st;
        self.steps.push(Step::Mood(o, st));
        self.say(match st {
            Status::Scorch => format!("{l} was scorched!"),
            Status::Chill => format!("{l} is chilled and slow!"),
            Status::Snooze => format!("{l} nodded off!"),
            _ => format!("{l} is dazed!"),
        });
        if bounce && self.kin(o).talent() == Trait::MirrorHide && self.kin(1 - o).status == Status::Fine {
            self.say(format!("{l}'s Mirror Hide flashes!"));
            self.afflict(1 - o, st, false);
        }
        true
    }

    fn brace(&mut self, s: usize) {
        self.side[s].brace = true;
        let l = self.label(s);
        self.say(format!("{l} braces and gathers Focus."));
        self.steps.push(Step::Aura(s, 0x8fb8ff));
        let f = self.side[s].focus + if self.kin(s).talent() == Trait::Patient { 2 } else { 1 };
        self.set_focus(s, f);
    }

    pub(crate) fn hurt(&mut self, s: usize, d: i32) {
        let k = self.kin_mut(s);
        k.hp = (k.hp - d).max(0);
        let hp = k.hp;
        self.steps.push(Step::Hp(s, hp));
    }

    fn act(&mut self, s: usize, i: usize, rng: &mut Rng) {
        let l = self.label(s);
        match self.kin(s).status {
            Status::Snooze => {
                if rng.pct(40) {
                    self.kin_mut(s).status = Status::Fine;
                    self.steps.push(Step::Mood(s, Status::Fine));
                    self.say(format!("{l} woke up!"));
                } else {
                    self.say(format!("{l} is snoozing..."));
                    return;
                }
            }
            Status::Daze if rng.pct(30) => {
                self.say(format!("{l} is too dazed to act!"));
                return;
            }
            _ => {}
        }
        let Some(&mi) = self.kin(s).moves.get(i) else { return };
        let mv = &MOVES[mi as usize];
        let cost = self.cost(s, mv);
        if cost > self.side[s].focus {
            self.say(format!("{l} can't find the Focus!"));
            return;
        }
        self.used[s] = Some(mi);
        self.say(format!("{l} used {}!", mv.name));
        let o = 1 - s;
        let raw = self.estimate(s, mv);
        if cost > 0 {
            let f = if mv.fx == Fx::Spend { 0 } else { self.side[s].focus - cost };
            self.set_focus(s, f);
        }
        let mut acc = mv.acc as f32;
        if self.sky == Weather::Fog && !self.kin(s).species().types().contains(&Ty::Gloom) {
            acc *= 0.88;
        }
        if self.sky == Weather::Fog && self.kin(o).talent() == Trait::FogBorn {
            acc *= 0.75;
        }
        let aimed = mv.pow > 0 || matches!(mv.fx, Fx::Inflict(..) | Fx::Lower(..));
        if aimed && !rng.pct(acc as u32) {
            self.say("But it missed!");
            return;
        }
        let ol = self.label(o);
        let mut dealt = 0;
        if mv.pow > 0 {
            self.steps.push(Step::Strike(s, mv.ty));
            let lucky = if self.kin(s).talent() == Trait::Lucky { 14 } else { 0 }
                + if self.kin(s).charm == CLOVER { 9 } else { 0 };
            let crit = rng.pct(6 + lucky);
            let mut d = raw * (0.9 + rng.below(21) as f32 / 100.0);
            if crit {
                d *= 1.5;
            }
            if self.side[o].brace {
                d *= 0.5;
            }
            let hp = self.kin(o).hp;
            dealt = (d.round() as i32).max(1).min(hp);
            let wick = dealt >= hp && hp == self.kin(o).max_hp() && hp > 1 && self.kin(o).charm == LAST_WICK;
            if wick {
                dealt = hp - 1;
            }
            let shell = self.side[o].fresh && self.kin(o).talent() == Trait::RoundShell;
            self.side[o].fresh = false;
            self.hurt(o, dealt);
            self.took[o] += dealt;
            if crit {
                self.say("A brilliant hit!");
            }
            if shell {
                self.say(format!("{ol}'s Round Shell softened the blow."));
            }
            if wick {
                self.say(format!("{ol} holds on by its Last Wick!"));
            }
            let e = self.kin(o).species().takes(mv.ty);
            if e > 1.0 {
                self.say("It burns bright! Strong match-up.");
            }
            if e < 1.0 {
                self.say("It barely flickers. Weak match-up.");
            }
            if let Some(msg) = reaction(self.kin(o).status, mv.ty) {
                self.say(msg);
                self.kin_mut(o).status = Status::Fine;
                self.steps.push(Step::Mood(o, Status::Fine));
            }
            if self.kin(o).alive()
                && self.kin(s).talent() == Trait::HotTouch
                && self.kin(o).status == Status::Fine
                && rng.pct(14)
            {
                self.afflict(o, Status::Scorch, true);
            }
            let prick = if self.kin(o).talent() == Trait::Spiny {
                14
            } else if self.kin(o).charm == THORN_BAND {
                11
            } else {
                0
            };
            if prick > 0 {
                let d = (self.kin(s).max_hp() / prick).min(self.kin(s).hp - 1);
                if d > 0 {
                    self.hurt(s, d);
                    self.say(format!("{l} was pricked!"));
                }
            }
        }
        match mv.fx {
            Fx::Inflict(st, p) if self.kin(o).alive() => {
                let done = rng.pct(p) && self.afflict(o, st, true);
                if !done && mv.pow == 0 {
                    self.say("But nothing came of it.");
                }
            }
            Fx::Sky(w) => {
                if self.sky == w && self.sky_left != 1 {
                    self.say("The weather is already so.");
                } else {
                    let v = self.kin(s).charm == VANE;
                    self.call_sky(w, v);
                }
            }
            Fx::Cleanse => {
                self.kin_mut(s).status = Status::Fine;
                for v in self.side[s].stage.iter_mut() {
                    *v = (*v).max(0);
                }
                self.steps.push(Step::Aura(s, 0xfff0b0));
                self.steps.push(Step::Mood(s, Status::Fine));
                self.say(format!("{l} feels clear again."));
            }
            Fx::Recoil if dealt > 0 => {
                let d = (dealt / 4).max(1).min(self.kin(s).hp - 1);
                if d > 0 {
                    self.hurt(s, d);
                    self.say(format!("{l} is hurt by its own charge."));
                }
            }
            Fx::Raise(st, n) | Fx::Lower(st, n) => {
                let up = matches!(mv.fx, Fx::Raise(..));
                let (t, tl) = if up { (s, &l) } else { (o, &ol) };
                if !up && self.kin(t).alive() && self.kin(t).talent() == Trait::Unshaken {
                    self.say(format!("{tl} is Unshaken."));
                } else if self.kin(t).alive() {
                    let old = self.side[t].stage[st];
                    let new = (old + if up { n } else { -n }).clamp(-3, 3);
                    self.side[t].stage[st] = new;
                    if new == old {
                        self.say(format!("{tl}'s {} won't budge.", STAT[st]));
                    } else {
                        self.steps.push(Step::Aura(t, if up { 0xffc14d } else { 0x6a5fb0 }));
                        self.say(format!("{tl}'s {} {}!", STAT[st], if up { "rose" } else { "fell" }));
                    }
                }
            }
            Fx::Mend(p) => {
                let k = self.kin_mut(s);
                k.hp = (k.hp + k.max_hp() * p / 100).min(k.max_hp());
                let hp = k.hp;
                self.steps.push(Step::Aura(s, 0x9ff0b0));
                self.steps.push(Step::Hp(s, hp));
                self.say(format!("{l} feels better."));
            }
            Fx::Drain => {
                let k = self.kin_mut(s);
                k.hp = (k.hp + dealt / 2).min(k.max_hp());
                let hp = k.hp;
                self.steps.push(Step::Aura(s, 0x9ff0b0));
                self.steps.push(Step::Hp(s, hp));
            }
            Fx::Gather(n) => {
                let f = self.side[s].focus + n;
                self.steps.push(Step::Aura(s, 0xffc14d));
                self.set_focus(s, f);
            }
            Fx::Siphon if self.side[o].focus > 0 => {
                let (a, b) = (self.side[o].focus - 1, self.side[s].focus + 1);
                self.set_focus(o, a);
                self.set_focus(s, b);
            }
            _ => {}
        }
        if mv.pow > 0 && self.kin(o).alive() && self.kin(o).status == Status::Snooze && rng.pct(50) {
            self.kin_mut(o).status = Status::Fine;
            self.steps.push(Step::Mood(o, Status::Fine));
            self.say(format!("{ol} was jolted awake!"));
        }
    }

    /// Resolve anyone who guttered out this turn.
    fn settle(&mut self) {
        if !self.kin(1).alive() {
            let l = self.label(1);
            self.steps.push(Step::Faint(1));
            self.say(if self.foe == Foe::Boss {
                "The fog tears open, and light pours in!".into()
            } else {
                format!("{l} guttered out.")
            });
            self.award();
        }
        let mine_down = !self.kin(0).alive();
        if mine_down {
            let l = self.label(0);
            self.steps.push(Step::Faint(0));
            self.say(format!("{l} guttered out!"));
        }
        if !self.kin(1).alive() {
            let Some(next) = self.theirs.iter().position(|k| k.alive()) else {
                self.over = Some(Outcome::Won);
                return;
            };
            if let Foe::Keeper(_) = self.foe {
                self.say(format!("{} calls on {}!", self.rival(), self.theirs[next].name()));
            }
            self.enter(1, next);
        }
        if mine_down {
            if self.mine.iter().any(|k| k.alive()) {
                self.need_swap = true
            } else {
                self.over = Some(Outcome::Lost)
            }
        }
    }

    pub fn send_in(&mut self, i: usize) {
        self.need_swap = false;
        self.enter(0, i);
    }

    fn award(&mut self) {
        let sp = self.kin(1).sp;
        self.downed.push(sp);
        let mult = if self.foe.wild() { 10 } else { 15 };
        let l = self.theirs[self.side[1].at].lvl as i32;
        let full = (10 + 6 * l) * mult / 10;
        let (foe, out) = (self.side[1].at, self.side[0].at);
        let mut gains: Vec<(usize, i32)> = (0..self.mine.len())
            .filter(|&i| self.mine[i].alive() && self.mine[i].lvl < MAX_LVL)
            .map(|i| {
                let gain = if self.fought[foe][i] { full } else { full / 2 };
                let gain = (gain * glow_pct(l, self.mine[i].lvl as i32, self.foe.wild()) / 100).max(1);
                (i, if self.mine[i].charm == LOCKET { gain * 3 / 2 } else { gain })
            })
            .collect();
        // The kin on the field goes first, then everyone else, with equal shares told together.
        gains.sort_by_key(|g| (g.0 != out, -g.1));
        let mut told = None;
        for &(i, gain) in &gains {
            let active = i == out;
            let n = self.mine[i].name();
            if active {
                self.say(format!("{n} gained {gain} glow."));
            } else if told != Some(gain) {
                told = Some(gain);
                let names: Vec<&str> =
                    gains.iter().filter(|g| g.0 != out && g.1 == gain).map(|g| self.mine[g.0].name()).collect();
                self.say(match names.split_last() {
                    Some((last, rest)) if !rest.is_empty() => {
                        format!("{} and {last} gained {gain} glow each.", rest.join(", "))
                    }
                    _ => format!("{n} gained {gain} glow."),
                });
            }
            self.mine[i].xp += gain;
            while self.mine[i].lvl < MAX_LVL && self.mine[i].xp >= self.mine[i].xp_need() {
                self.grew[i] = true;
                let k = &mut self.mine[i];
                let (before, known) = (k.max_hp(), k.known());
                k.xp -= k.xp_need();
                k.lvl += 1;
                k.hp += k.max_hp() - before;
                let (lvl, hp) = (k.lvl, k.hp);
                let mut msgs = vec![format!("{n} grew to level {lvl}!")];
                for m in k.known().into_iter().filter(|m| !known.contains(m)) {
                    let mn = MOVES[m as usize].name;
                    if k.moves.len() < 4 {
                        k.moves.push(m);
                        msgs.push(format!("{n} learned {mn}!"));
                    } else {
                        msgs.push(format!("{n} learned {mn}! Swap it in from the Kin menu."));
                    }
                }
                if active {
                    self.steps.push(Step::Xp(1.0));
                    self.steps.push(Step::Level(lvl));
                    self.steps.push(Step::Hp(0, hp));
                }
                for m in msgs {
                    self.say(m);
                }
            }
            if active {
                let f = self.mine[i].xp as f32 / self.mine[i].xp_need() as f32;
                self.steps.push(Step::Xp(f));
            }
        }
    }

    pub fn bond_chance(&self, item: usize) -> u32 {
        if self.warmth == 0 {
            return 0;
        }
        let k = self.kin(1);
        let tired = 1.0 - 0.7 * k.hp as f32 / k.max_hp() as f32;
        let lamp = if item == BRIGHT { 1.8 } else { 1.0 };
        let mood = if k.status != Status::Fine { 1.35 } else { 1.0 };
        let c =
            ((k.species().catch as f32 * 1.25 * tired * lamp * mood * self.warmth as f32 / 100.0) as u32).clamp(3, 100);
        self.trick.map_or(c, |t| (t.bond)(self, item, c))
    }

    /// Returns true when the battle ended.
    fn offer(&mut self, item: usize, rng: &mut Rng) -> bool {
        self.say(format!("You hold out {}...", a(ITEMS[item].name)));
        if !self.foe.wild() {
            self.say("That kin already travels with someone!");
            return false;
        }
        if self.warmth == 0 {
            self.say("It's only made of light. There's nothing here for a lantern to hold.");
            return false;
        }
        let c = self.bond_chance(item);
        let ok = rng.pct(c);
        let flickers = if ok { 3 } else { rng.below(3) };
        self.steps.push(Step::Lantern(flickers, ok));
        let n = self.kin(1).name();
        if ok {
            self.say(format!("{n} stepped into the light. You've made a friend!"));
            self.over = Some(Outcome::Caught);
        } else {
            self.say(
                ["Not even a glance.", "It leaned in, then shied away.", "So close! It almost stayed."]
                    [flickers as usize],
            );
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Level with their foes and far from the next level, so xp is exactly what was earned.
    fn trio() -> Battle {
        Battle::new(
            Foe::Keeper(8),
            vec![Kin::new(0, 40), Kin::new(2, 40), Kin::new(4, 40)],
            vec![Kin::new(6, 40), Kin::new(8, 40)],
        )
    }
    fn beat(b: &mut Battle) -> Vec<i32> {
        let old: Vec<i32> = b.mine.iter().map(|k| k.xp).collect();
        b.steps.clear();
        b.kin_mut(1).hp = 0;
        b.settle();
        b.mine.iter().zip(old).map(|(k, x)| k.xp - x).collect()
    }
    fn said(b: &Battle) -> Vec<String> {
        b.steps
            .iter()
            .filter_map(|s| if let Step::Say(t) = s { t.contains("glow").then(|| t.clone()) } else { None })
            .collect()
    }

    #[test]
    fn glow_goes_to_those_who_faced_each_foe() {
        // Alone: full for the one out, half for reserves, and everyone is told.
        let mut b = trio();
        assert_eq!(beat(&mut b), [375, 187, 187]);
        assert_eq!(said(&b), ["Cobbin gained 375 glow.", "Crickle and Tuffet gained 187 glow each."]);
        // The one still out faces the next foe too; a switch adds the newcomer.
        b.enter(0, 1);
        assert_eq!(beat(&mut b), [375, 375, 187]);

        // The keeper swaps before and after my switch, so each foe was faced by different kin.
        let mut b = trio();
        b.enter(1, 1); // Cobbin has faced both
        b.enter(0, 1); // Crickle only the second
        b.enter(0, 2); // Tuffet only the second
        b.mine[2].hp = 0;
        b.enter(0, 1);
        assert_eq!(beat(&mut b), [375, 375, 0]); // Tuffet guttered out; the first foe returns to face Crickle
        assert_eq!(b.side[1].at, 0);
        assert_eq!(beat(&mut b), [375, 375, 0]);

        // Someone who only faced the foe that is still standing gets a reserve's share for the other.
        let mut b = trio();
        b.enter(0, 1);
        b.enter(1, 1);
        b.enter(0, 2);
        assert_eq!(beat(&mut b), [187, 375, 375]);
        assert_eq!(beat(&mut b), [375, 375, 375]);
    }

    #[test]
    fn glow_respects_lockets_the_level_cap_and_fallen_kin() {
        let mut b = trio();
        b.mine[1].charm = LOCKET;
        b.mine[2].lvl = MAX_LVL;
        assert_eq!(beat(&mut b), [375, 280, 0]);
        assert_eq!(said(&b), ["Cobbin gained 375 glow.", "Crickle gained 280 glow."]);
        // Both fall at once: no glow for the fallen, and it hasn't faced whoever comes next.
        let mut b = trio();
        b.mine[0].hp = 0;
        assert_eq!(beat(&mut b), [0, 187, 187]);
        assert!(b.need_swap && !b.fought[1][0]);
    }

    #[test]
    fn glow_slows_down_when_ahead_and_speeds_up_when_behind() {
        assert_eq!(
            [(20, 20), (21, 20), (22, 20), (30, 20), (19, 20), (16, 20), (14, 20), (5, 20), (2, 50)]
                .map(|(f, m)| glow_pct(f, m, false)),
            [100, 115, 130, 130, 85, 40, 10, 10, 10]
        );
        assert_eq!(
            [(20, 20), (22, 20), (19, 20), (18, 20), (5, 20)].map(|(f, m)| glow_pct(f, m, true)),
            [100, 130, 85, 70, 70]
        );
        // The same foe: a kin ten levels above it, one level with it, and one far below.
        let mut b = Battle::new(
            Foe::Keeper(8),
            vec![Kin::new(0, 30), Kin::new(2, 20), Kin::new(4, 19)],
            vec![Kin::new(6, 20), Kin::new(8, 20)],
        );
        for k in &mut b.mine {
            k.xp = -9999;
        }
        assert_eq!(beat(&mut b), [19, 97, 111]);
        // Wild kin are worth meeting at any level.
        let mut b = Battle::new(Foe::Wild, vec![Kin::new(0, 49)], vec![Kin::new(6, 2)]);
        assert_eq!(beat(&mut b), [15]);
    }

    /// The message box shows three lines.
    #[test]
    fn a_full_party_of_long_names_fits_the_message_box() {
        let widest = (0..SPECIES.len()).max_by_key(|&i| crate::engine::gfx::text_w(SPECIES[i].name)).unwrap() as u16;
        let mut b = Battle::new(Foe::Trial(9), vec![Kin::new(widest, 49); 6], vec![Kin::new(6, 50)]);
        beat(&mut b);
        for t in said(&b) {
            assert!(crate::engine::gfx::wrap(&t, 296).len() <= 3, "{t}");
        }
    }
}
