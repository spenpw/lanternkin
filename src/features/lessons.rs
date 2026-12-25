//! Teaching moves to kin. A lesson is a scroll that teaches one move and never wears out; lessons are found, sold or
//! won. Tutors in the villages teach a few moves of their own, for coins and materials each time.
//! What a kin was taught sits in `Kin::taught`, beside what it learned by growing, and is never forgotten.
use crate::battle::Kin;
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::game::{draw_types, Ev, Game, Pad};
use crate::kin;
use crate::world::maps::*;

/// Story flags: lessons explained, tutors explained.
pub const F_TOLD_LESSON: usize = 177;
pub const F_TOLD_TUTOR: usize = 178;

// ---------------------------------------------------------------------------- what there is to learn
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Got {
    /// Lying about: map and tile.
    Found(usize, i32, i32),
    /// In a hearth shop: map and price.
    Sold(usize, i32),
    /// Handed over by a keeper you have beaten, and what they say.
    Gift(usize, &'static str),
    /// For holding out this many rounds of the endless trial.
    Trial(u32),
}
use Got::*;
pub struct Lesson {
    pub mv: u8,
    pub from: Got,
    pub hint: &'static str,
}
const fn l(mv: u8, from: Got, hint: &'static str) -> Lesson {
    Lesson { mv, from, hint }
}

/// Saves refer to lessons by their place here, so new ones go at the end.
#[rustfmt::skip]
pub const LESSONS: &[Lesson] = &[
    l(92, Found(FERN, 13, 20), "Lying beside the road in Fernway."),
    l(72, Found(DOWNS, 16, 3), "On the north side of Buttercup Down."),
    l(94, Sold(HMOSS, 500), "Sold at the hearth in Mossmere."),
    l(80, Sold(HMOSS, 600), "Sold at the hearth in Mossmere."),
    l(47, Gift(2, "You'll want this. It's how I keep the brambles off the hill. The hill has never thanked me."),
        "Warden Brindle knows it."),
    l(76, Found(CAVE, 17, 17), "Deep in Cinder Hollow, in the corner by the way down."),
    l(60, Found(WHISPER, 8, 20), "Far down in the south of Whisperwood."),
    l(66, Sold(HKILN, 900), "Sold at the hearth in Kilnrow."),
    l(93, Sold(HKILN, 1200), "Sold at the hearth in Kilnrow."),
    l(64, Gift(5, "A flame should be shared. I wrote this down by firelight, so mind the scorch marks."),
        "Warden Sable knows it."),
    l(68, Found(SHORE, 17, 14), "At the water's edge on Gullstep Shore."),
    l(73, Found(FELL, 20, 3), "On the highest ledge of Skyreach Fell."),
    l(90, Sold(HSALT, 1500), "Sold at the hearth in Saltspire."),
    l(69, Gift(8, "My sister taught me this one. She'd want it to go somewhere."), "Warden Marlo knows it."),
    l(77, Found(VAULT, 14, 25), "In a corner of the Sunken Vault."),
    l(85, Gift(15, "The vault has one shelf of lessons, and nobody has borrowed from it in a century. Please do."),
        "Archivist Nerith keeps it."),
    l(86, Found(MARSH, 4, 12), "By the western shore of Hush Causeway."),
    l(45, Gift(20, "It says how to breathe out slowly. The cold does the rest."), "Warden Frith knows it."),
    l(89, Found(RIME, 5, 6), "In the snow in a corner of Rimeholm."),
    l(61, Found(CIDER, 4, 12), "At the far west of Cider Isle."),
    l(81, Gift(24, "Count to one, then let go. That's the whole lesson. I wrote it out for you anyway."),
        "Warden Tolla knows it."),
    l(67, Gift(26, "The mountain dictated this and I took notes. Only teach it to somebody sensible."),
        "Warden Cole knows it."),
    l(79, Found(FOUNDRY, 22, 2), "On the top floor of the Old Foundry."),
    l(87, Found(NIGHT, 23, 20), "Where the Nightgarden path turns, by the trees."),
    l(91, Found(STAR, 29, 3), "Beyond the lake at Starfall."),
    l(36, Gift(33, "This is what your light looked like from out there. I drew it so I'd never forget."),
        "Sister Maren wrote it."),
    l(75, Sold(HLOW, 4500), "Sold at the hearth in Low Harbour."),
    l(71, Sold(HLOW, 4500), "Sold at the hearth in Low Harbour."),
    l(63, Sold(HLOW, 4500), "Sold at the hearth in Low Harbour."),
    l(83, Trial(5), "For lasting five rounds of the Endless Trial."),
];
pub const N: usize = LESSONS.len();

/// What a tutor teaches: move, coins, materials.
type Trade = (u8, i32, [i32; 4]);
pub struct Tutor {
    pub at: (usize, i32, i32),
    pub look: Look,
    pub dir: u8,
    pub name: &'static str,
    pub talk: &'static str,
    pub teach: [Trade; 3],
}
pub const TUTORS: &[Tutor] = &[
    Tutor {
        at: (MOSS, 10, 12),
        look: [0x5a7a40, 0xd8b060, 0xc98f68, 0x4a4a3a],
        dir: DOWN,
        name: "Old Fennick",
        talk: "Old Fennick, retired rambler. I know three small tricks and I've had sixty years to practise them.",
        teach: [(96, 300, [2, 0, 0, 1]), (97, 300, [1, 0, 2, 0]), (9, 450, [3, 0, 0, 0])],
    },
    Tutor {
        at: (KILN, 23, 13),
        look: [0xe8dcc8, 0xb0503f, 0xe0b08a, 0x3f3f55],
        dir: LEFT,
        name: "Potter Agnes",
        talk: "Potter Agnes. Wheel's drying, so I've time to teach. Wipe your feet. All of them.",
        teach: [(98, 500, [0, 0, 0, 3]), (100, 700, [0, 4, 0, 0]), (103, 700, [0, 2, 2, 0])],
    },
    Tutor {
        at: (SALT, 8, 6),
        look: [0x3a3f5a, 0x6f9fb0, 0x9a6a4a, 0x2f3f66],
        dir: DOWN,
        name: "Netmaker Tobiah",
        talk: "Shh. Netmaker Tobiah. I teach kin to be somewhere else before anybody notices. You didn't see me.",
        teach: [(99, 700, [0, 0, 1, 3]), (101, 700, [3, 1, 0, 0]), (70, 900, [1, 0, 4, 0])],
    },
    Tutor {
        at: (LOW, 22, 8),
        look: [0xf2f0e8, 0x8f6fb0, 0x7a5038, 0x5a4a40],
        dir: DOWN,
        name: "Captain Isolde",
        talk: "Captain Isolde. I've sailed round every isle twice and picked up something worth teaching on each.",
        teach: [(104, 1200, [0, 0, 0, 5]), (102, 1200, [0, 5, 0, 0]), (59, 2000, [3, 3, 3, 3])],
    },
];

/// Every move that can be taught, lessons first.
pub fn all_moves() -> impl Iterator<Item = u8> {
    LESSONS.iter().map(|l| l.mv).chain(TUTORS.iter().flat_map(|t| t.teach.iter().map(|t| t.0)))
}

// ---------------------------------------------------------------------------- who can learn what
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Can {
    Yes,
    Knows,
    /// Once it has grown to this level.
    Later(u8),
    NotItsKind,
    /// One of its types is on the other side of a match-up from the move.
    AtOdds(Ty),
    /// Too strong for a kin of another type.
    TooMighty,
    TooSlow,
    TooLight,
}
impl Can {
    pub fn text(self) -> String {
        match self {
            Can::Yes => "Can learn it".into(),
            Can::Knows => "Knows it".into(),
            Can::Later(l) => format!("At level {l}"),
            Can::NotItsKind => "Not its kind".into(),
            Can::AtOdds(t) => format!("Its {} side objects", t.name()),
            Can::TooMighty => "Too mighty".into(),
            Can::TooSlow => "Too slow".into(),
            Can::TooLight => "Too light".into(),
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Can::Yes => AMBER,
            Can::Knows => 0x9ff0b0,
            Can::Later(_) => CREAM,
            _ => DIM,
        }
    }
}
/// Types that get along, so that a kin of one can pick up the other: every pair that has no edge in battle.
/// Glow goes with what grows and burns, Gloom with what is deep, high or buried.
pub fn akin(a: Ty, b: Ty) -> bool {
    use Ty::*;
    let one = |a, b| {
        matches!(
            (a, b),
            (Moss, Stone) | (Ember, Spark) | (Tide, Gale) | (Glow, Moss | Ember | Spark) | (Gloom, Tide | Gale | Stone)
        )
    };
    one(a, b) || one(b, a)
}
/// The level a move asks for, by what it costs to use.
pub fn level_for(m: u8) -> u8 {
    match MOVES[m as usize].cost {
        0..=2 => 1,
        3 => 12,
        4 => 24,
        _ => 36,
    }
}
/// Moves that are all shoving, and want some weight behind them.
const HEFTY: [u8; 7] = [4, 25, 53, 79, 93, 95, 98];

/// Can this kind of kin ever learn a move? Worked out from its types and its build. `Yes` or the reason why not.
pub fn suits(sp: &Species, m: u8) -> Can {
    use Ty::*;
    let mv = &MOVES[m as usize];
    let own = sp.types();
    if mv.ty != Plain && !own.contains(&mv.ty) {
        // Neighbours borrow from each other, as long as both of its types get along with the move. Plain gets along
        // with all.
        for t in own {
            if t != Plain && !akin(t, mv.ty) {
                return if sp.ty2.is_some() && (t.against(mv.ty) > 1.0 || mv.ty.against(t) > 1.0) {
                    Can::AtOdds(t)
                } else {
                    Can::NotItsKind
                };
            }
        }
        if mv.cost > if own.contains(&Plain) { 2 } else { 3 } {
            return Can::TooMighty;
        }
    }
    // Then its build: a slow kin can't dart in first, and a slight one has nothing to shove with.
    let all: i32 = sp.base.iter().sum();
    if matches!(mv.fx, Fx::First | Fx::Raise(2, _)) && sp.base[3] * 16 < all * 3 {
        return Can::TooSlow;
    }
    if HEFTY.contains(&m) && (sp.base[0] + sp.base[2]) * 20 < all * 9 {
        return Can::TooLight;
    }
    Can::Yes
}
pub fn can(k: &Kin, m: u8) -> Can {
    if k.known().contains(&m) {
        return Can::Knows;
    }
    match suits(k.species(), m) {
        Can::Yes if k.lvl < level_for(m) => Can::Later(level_for(m)),
        c => c,
    }
}
impl Kin {
    /// Learns a move for good. With a slot it is used at once, in place of what was there, which is still known.
    pub fn teach(&mut self, m: u8, slot: Option<usize>) {
        if !self.known().contains(&m) {
            self.taught.push(m);
        }
        if self.moves.contains(&m) {
            return;
        }
        match slot {
            Some(i) if i < self.moves.len() => self.moves[i] = m,
            Some(_) if self.moves.len() < 4 => self.moves.push(m),
            _ => {}
        }
    }
    /// Makes sure all of these count as known. Used when a kin blazes up into a form that would not have learned them.
    pub fn keep(&mut self, moves: &[u8]) {
        for &m in moves {
            if !self.known().contains(&m) {
                self.taught.push(m);
            }
        }
    }
}

// ---------------------------------------------------------------------------- saving
/// One line for the lessons owned, then one for every kin that was taught something: 0 party or 1 lodge, its place, its
/// moves.
pub fn to_save(have: &[bool; N], party: &[Kin], lodge: &[Kin]) -> String {
    let mut s = format!("lessons {}\n", have.iter().map(|b| if *b { '1' } else { '0' }).collect::<String>());
    for (side, list) in [party, lodge].into_iter().enumerate() {
        for (i, k) in list.iter().enumerate().filter(|(_, k)| !k.taught.is_empty()) {
            s += &format!("taught {side} {i}{}\n", k.taught.iter().map(|m| format!(" {m}")).collect::<String>());
        }
    }
    s
}
/// Applies those lines once every kin has been read. Anything that makes no sense is skipped, never fatal.
/// A move in use counts as known whatever the lines say.
pub fn load(s: &str, have: &mut [bool; N], party: &mut [Kin], lodge: &mut [Kin]) {
    *have = [false; N];
    for (key, val) in s.lines().filter_map(|l| l.split_once(' ')) {
        match key {
            "lessons" => {
                for (h, c) in have.iter_mut().zip(val.chars()) {
                    *h = c == '1'
                }
            }
            "taught" => {
                let n: Vec<Option<usize>> = val.split_whitespace().map(|v| v.parse().ok()).collect();
                let [Some(side), Some(i), moves @ ..] = &n[..] else { continue };
                let Some(k) = (match side {
                    0 => party.get_mut(*i),
                    1 => lodge.get_mut(*i),
                    _ => None,
                }) else {
                    continue;
                };
                for m in moves.iter().flatten().filter(|m| **m < MOVES.len()) {
                    if !k.taught.contains(&(*m as u8)) {
                        k.taught.push(*m as u8);
                    }
                }
            }
            _ => {}
        }
    }
    for k in party.iter_mut().chain(lodge) {
        let used = k.moves.clone();
        k.keep(&used);
    }
}

// ---------------------------------------------------------------------------- in the world
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    Scroll(usize),
    Tutor(usize),
}
/// Lessons still lying about on a map, and its tutor.
pub fn standing(map: usize, have: &[bool; N]) -> impl Iterator<Item = (i32, i32, Spot)> + '_ {
    let found = LESSONS.iter().enumerate().filter_map(move |(i, l)| match l.from {
        Found(m, x, y) if m == map && !have[i] => Some((x, y, Spot::Scroll(i))),
        _ => None,
    });
    found.chain(
        TUTORS
            .iter()
            .enumerate()
            .filter(move |(_, t)| t.at.0 == map)
            .map(|(i, t)| (t.at.1, t.at.2, Spot::Tutor(i))),
    )
}
pub fn at(map: usize, x: i32, y: i32, have: &[bool; N]) -> Option<Spot> {
    standing(map, have).find(|s| (s.0, s.1) == (x, y)).map(|s| s.2)
}
/// What a hearth shop still has to sell.
pub fn on_sale(map: usize, have: &[bool; N]) -> impl Iterator<Item = usize> + '_ {
    LESSONS
        .iter()
        .enumerate()
        .filter(move |(i, l)| matches!(l.from, Sold(m, _) if m == map) && !have[*i])
        .map(|(i, _)| i)
}
pub fn price(i: usize) -> i32 {
    if let Sold(_, p) = LESSONS[i].from {
        p
    } else {
        0
    }
}
/// For the shop: what it teaches and to whom.
pub fn about(i: usize, party: &[Kin]) -> String {
    let m = &MOVES[LESSONS[i].mv as usize];
    format!(
        "{}\n{}, {}. {}",
        m.desc,
        m.ty.name(),
        if m.pow > 0 { power(m) } else { format!("Focus {}", m.cost) },
        takers(party, LESSONS[i].mv)
    )
}
pub fn name(i: usize) -> String {
    format!("Lesson: {}", MOVES[LESSONS[i].mv as usize].name)
}

/// A rolled lesson tied with a ribbon in its type's colour, laid out from the tile's corner.
pub fn draw_scroll(c: &mut Canvas, i: usize, t: i32) {
    let y = 5 - t / 20 % 2;
    let ty = MOVES[LESSONS[i].mv as usize].ty.color();
    c.ellipse(8, 13, 6, 2, INK, 0.25);
    c.rounded(2, y * RES - 1, 28, 14, 5, INK);
    c.rounded(4, y * RES + 1, 24, 10, 4, 0xf4e6c6);
    c.fine(4, y * RES + 8, 24, 2, 0xd8bc8c);
    for x in [4, 25] {
        c.fine(x, y * RES + 2, 3, 8, 0xc79a5e);
    }
    c.fine(13, y * RES - 1, 6, 14, INK);
    c.fine(14, y * RES, 4, 12, ty);
}

impl Game {
    /// Walked up to a scroll or a tutor and pressed A.
    pub(crate) fn lesson_meet(&mut self, s: Spot) {
        match s {
            Spot::Scroll(i) => self.ev.push_back(Ev::Lesson(i)),
            Spot::Tutor(i) => {
                self.say(TUTORS[i].talk);
                if !self.flags[F_TOLD_TUTOR] {
                    self.say(
                        "A tutor teaches a move to one kin at a time, for coins and materials. The kin keeps it for \
                        good.\n\
                        Kin take to Plain moves and their own types, and borrow from types that get along: Moss and \
                        Stone, Ember and Spark, Tide and Gale.",
                    );
                    self.ev.push_back(Ev::Flag(F_TOLD_TUTOR));
                }
                self.ev.push_back(Ev::Tutor(i));
            }
        }
    }
    /// A beaten keeper, or the host of the trial, may have a lesson waiting. True if they did.
    pub(crate) fn lesson_gift(&mut self, e: &Ent) -> bool {
        let due = |l: &Lesson| match (l.from, e) {
            (Gift(k, _), Ent::Keeper(j, _)) => k == *j && self.flags[k],
            (Trial(r), Ent::Trial) => self.trial >= r,
            _ => false,
        };
        let Some(i) = (0..N).find(|&i| !self.lessons[i] && due(&LESSONS[i])) else {
            return false;
        };
        match LESSONS[i].from {
            Gift(k, s) => self.say(&format!("{}: {s}", KEEPERS[k].name)),
            _ => self.say(&format!(
                "Your best is {} rounds, and I only ever had one lesson to give for that. It has a bit of a kick.",
                self.trial
            )),
        }
        self.ev.push_back(Ev::Lesson(i));
        true
    }
    pub(crate) fn lesson_get(&mut self, i: usize) {
        self.lessons[i] = true;
        self.synth.sfx(Sfx::Level);
        let m = &MOVES[LESSONS[i].mv as usize];
        let mut s = format!("You received a lesson: {}! {} {}, Focus {}.", m.name, m.desc, m.ty.name(), m.cost);
        if !self.flags[F_TOLD_LESSON] {
            self.flags[F_TOLD_LESSON] = true;
            s += "\n\
                Choose Lessons in the menu to teach it to a kin. A lesson never wears out, and a kin never forgets \
                what it was taught.";
        }
        self.open(&s, None);
        self.autosave();
    }
    /// Buys lesson `i` from a hearth shop.
    pub(crate) fn lesson_buy(&mut self, i: usize) {
        if self.lessons[i] || self.coins < price(i) {
            return self.synth.sfx(Sfx::Bump);
        }
        self.coins -= price(i);
        self.lesson_get(i);
    }
}

// ---------------------------------------------------------------------------- the pages of the menu
/// Where a move comes from while it is being taught.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Lesson(usize),
    Tutor(usize, usize),
}
impl Source {
    pub fn mv(self) -> u8 {
        match self {
            Source::Lesson(i) => LESSONS[i].mv,
            Source::Tutor(t, i) => TUTORS[t].teach[i].0,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    /// Every lesson, owned ones first. With a party slot, what that kin makes of them.
    Book(usize, Option<usize>),
    Tutor(usize, usize),
    /// Who should learn it: cursor over the party.
    Who(Source, usize),
    /// Which move it replaces, or none: party slot, cursor.
    Slot(Source, usize, usize),
}
#[derive(Default)]
pub struct Turn {
    pub moved: bool,
    pub close: bool,
    pub push: Option<Page>,
}

/// Lessons in the order the book shows them.
pub fn order(have: &[bool; N]) -> Vec<usize> {
    (0..N).filter(|i| have[*i]).chain((0..N).filter(|i| !have[*i])).collect()
}
fn slots(k: &Kin) -> usize {
    if k.moves.len() < 4 {
        2
    } else {
        k.moves.len() + 1
    }
}

impl Game {
    fn affords(&self, s: Source) -> bool {
        match s {
            Source::Lesson(i) => self.lessons[i],
            Source::Tutor(t, i) => {
                let (_, coins, need) = TUTORS[t].teach[i];
                self.coins >= coins && (0..4).all(|m| self.mats[m] >= need[m])
            }
        }
    }
    pub(crate) fn lesson_page(&mut self, page: &mut Page, p: &Pad) -> Turn {
        let mut t = Turn { close: p.hit(Pad::B), ..Default::default() };
        let mut steer = |cur: &mut usize, n: usize| {
            let old = *cur;
            if p.hit(Pad::DOWN) {
                *cur = (*cur + 1) % n;
            }
            if p.hit(Pad::UP) {
                *cur = (*cur + n - 1) % n;
            }
            t.moved = old != *cur;
        };
        let a = p.hit(Pad::A) && !t.close;
        let mut bump = false;
        match page {
            Page::Book(cur, kin) => {
                steer(cur, N);
                if p.hit(Pad::RIGHT) {
                    *cur = (*cur + 8).min(N - 1);
                    t.moved = true;
                }
                if p.hit(Pad::LEFT) {
                    *cur = cur.saturating_sub(8);
                    t.moved = true;
                }
                let i = order(&self.lessons)[*cur];
                if a {
                    match *kin {
                        _ if !self.lessons[i] || self.party.is_empty() => bump = true,
                        Some(k) => {
                            if can(&self.party[k], LESSONS[i].mv) == Can::Yes {
                                t.push = Some(Page::Slot(Source::Lesson(i), k, 0))
                            } else {
                                bump = true
                            }
                        }
                        None => t.push = Some(Page::Who(Source::Lesson(i), 0)),
                    }
                }
            }
            Page::Tutor(who, cur) => {
                steer(cur, TUTORS[*who].teach.len());
                if a {
                    if self.party.is_empty() {
                        bump = true
                    } else {
                        t.push = Some(Page::Who(Source::Tutor(*who, *cur), 0))
                    }
                }
            }
            Page::Who(s, cur) => {
                steer(cur, self.party.len().max(1));
                if a {
                    if self.affords(*s) && self.party.get(*cur).is_some_and(|k| can(k, s.mv()) == Can::Yes) {
                        t.push = Some(Page::Slot(*s, *cur, 0))
                    } else {
                        bump = true
                    }
                }
            }
            Page::Slot(s, who, cur) => {
                let (s, m) = (*s, s.mv());
                let Some(k) = self.party.get(*who) else {
                    t.close = true;
                    return t;
                };
                let n = slots(k);
                steer(cur, n);
                if a {
                    if can(k, m) != Can::Yes || !self.affords(s) {
                        self.synth.sfx(Sfx::Bump);
                        return t;
                    }
                    if let Source::Tutor(w, i) = s {
                        let (_, coins, need) = TUTORS[w].teach[i];
                        self.coins -= coins;
                        for j in 0..4 {
                            self.mats[j] -= need[j];
                        }
                    }
                    let k = &mut self.party[*who];
                    let old = k.moves.get(*cur).map(|m| MOVES[*m as usize].name).filter(|_| n > 2 && *cur + 1 < n);
                    // With room to spare, the first choice fills an empty place. Either way the last choice only
                    // remembers.
                    k.teach(
                        m,
                        if *cur + 1 == n {
                            None
                        } else if n == 2 {
                            Some(k.moves.len())
                        } else {
                            Some(*cur)
                        },
                    );
                    let mut said = format!("{} learned {}! It won't ever forget it.", k.name(), MOVES[m as usize].name);
                    if let Some(old) = old {
                        said += &format!(
                            "\nIt still knows {old}, too. Swap moves any time from the Kin menu, under Details."
                        );
                    } else if *cur + 1 == n {
                        said += "\nIt isn't using it yet. Swap it in from the Kin menu, under Details.";
                    }
                    self.synth.sfx(Sfx::Level);
                    self.open(&said, None);
                    self.autosave();
                    t.close = true;
                }
            }
        }
        if bump {
            self.synth.sfx(Sfx::Bump);
        }
        t
    }
}

/// What the pages need to know.
pub struct View<'a> {
    pub party: &'a [Kin],
    pub have: &'a [bool; N],
    pub coins: i32,
    pub mats: &'a [i32; 4],
}

fn paper(c: &mut Canvas, title: &str) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 8, title, AMBER);
}
fn power(m: &Move) -> String {
    match (m.pow, m.fx) {
        (0, _) => "-".into(),
        (p, Fx::Spend) => format!("Pow {p} each"),
        (p, _) => format!("Pow {p}"),
    }
}
/// A move's type, power, cost and description, in a panel 48 high.
fn describe(c: &mut Canvas, y: i32, id: u8) {
    let m = &MOVES[id as usize];
    c.panel(8, y, 304, 48);
    c.chip(18, y + 8, m.ty.color());
    c.text(30, y + 8, m.name, CREAM);
    c.text(136, y + 8, m.ty.name(), m.ty.color());
    c.text(182, y + 8, &power(m), CREAM);
    c.text_right(302, y + 8, &format!("Focus {}", m.cost), AMBER);
    c.text(18, y + 27, m.desc, DIM);
}
/// Who in the party could learn a move right now, in a few words.
pub fn takers(party: &[Kin], m: u8) -> String {
    let v: Vec<&str> = party.iter().filter(|k| can(k, m) == Can::Yes).map(|k| k.name()).collect();
    match v.len() {
        0 => "Nobody with you can learn it now.".into(),
        1 => format!("{} can learn it.", v[0]),
        2 => format!("{} and {} can learn it.", v[0], v[1]),
        n => format!("{n} of your party can learn it."),
    }
}

pub fn draw(c: &mut Canvas, page: &Page, v: &View) {
    match *page {
        Page::Book(cur, kin) => {
            let k = kin.and_then(|i| v.party.get(i));
            paper(c, &k.map_or("Lessons".into(), |k| format!("Lessons for {}", k.name())));
            c.text_right(308, 8, &format!("Found {}/{N}", v.have.iter().filter(|h| **h).count()), CREAM);
            c.panel(8, 24, 304, 136);
            let list = order(v.have);
            let top = cur.saturating_sub(4).min(N - 8);
            for (r, &i) in list.iter().enumerate().skip(top).take(8) {
                let y = 31 + (r - top) as i32 * 16;
                if r == cur {
                    c.select(12, y - 3, 296, 16);
                }
                let m = &MOVES[LESSONS[i].mv as usize];
                if !v.have[i] {
                    c.text(30, y, "- - -", 0x7a6f98);
                    continue;
                }
                c.chip(18, y, m.ty.color());
                c.text(30, y, m.name, CREAM);
                if let Some(k) = k {
                    let s = can(k, LESSONS[i].mv);
                    c.text_right(300, y, &s.text(), s.color());
                    continue;
                }
                c.text(136, y, m.ty.name(), m.ty.color());
                c.text(182, y, &power(m), DIM);
                c.text_right(300, y, &format!("Focus {}", m.cost), AMBER);
            }
            if top > 0 {
                c.text(302, 26, "^", DIM);
            }
            c.panel(8, 164, 304, 50);
            let i = list[cur.min(N - 1)];
            if v.have[i] {
                let m = LESSONS[i].mv;
                c.text(18, 174, MOVES[m as usize].desc, CREAM);
                match k {
                    Some(_) => {
                        let m = &MOVES[m as usize];
                        c.text(18, 192, &format!("{}, {}, Focus {}", m.ty.name(), power(m), m.cost), DIM);
                    }
                    None => {
                        c.text(18, 192, &takers(v.party, m), DIM);
                    }
                }
                c.text(12, 222, "A: teach it   Left/Right: page   B: back", DIM);
            } else {
                c.text(18, 174, "You haven't found this one yet.", CREAM);
                c.text(18, 192, LESSONS[i].hint, DIM);
                c.text(12, 222, "Lessons never wear out   B: back", DIM);
            }
        }
        Page::Tutor(who, cur) => {
            let tu = &TUTORS[who];
            paper(c, tu.name);
            c.text_right(308, 8, &format!("$ {}", v.coins), AMBER);
            c.panel(8, 24, 304, 26);
            for (m, n) in MATS.iter().enumerate() {
                c.text(18 + m as i32 * 74, 32, &format!("{n} {}", v.mats[m]), CREAM);
            }
            c.panel(8, 54, 304, 88);
            for (r, &(m, coins, need)) in tu.teach.iter().enumerate() {
                let y = 62 + r as i32 * 26;
                if r == cur {
                    c.select(12, y - 4, 296, 26);
                }
                let mv = &MOVES[m as usize];
                c.chip(18, y + 5, mv.ty.color());
                c.text(30, y + 5, mv.name, CREAM);
                c.text_right(300, y, &format!("$ {coins}"), if v.coins >= coins { AMBER } else { RED });
                let mut x = 300;
                for j in (0..4).rev().filter(|&j| need[j] > 0) {
                    let s = format!("{} {}{}", need[j], MATS[j], if need[j] > 1 { "s" } else { "" });
                    c.text_right(x, y + 11, &s, if v.mats[j] >= need[j] { DIM } else { RED });
                    x -= text_w(&s) + 8;
                }
            }
            describe(c, 146, tu.teach[cur].0);
            c.text(12, 200, &takers(v.party, tu.teach[cur].0), CREAM);
            c.text(12, 222, "A: choose who learns it   B: done", DIM);
        }
        Page::Who(s, cur) => {
            paper(c, "Who should learn this?");
            if let Source::Tutor(t, i) = s {
                c.text_right(
                    308,
                    8,
                    &format!("$ {}", TUTORS[t].teach[i].1),
                    if v.coins >= TUTORS[t].teach[i].1 { AMBER } else { RED },
                );
            }
            describe(c, 22, s.mv());
            c.panel(8, 71, 304, 152);
            for (i, k) in v.party.iter().enumerate() {
                let y = 75 + i as i32 * 24;
                if i == cur {
                    c.select(12, y, 296, 23);
                }
                let st = can(k, s.mv());
                c.blit_fx(
                    &kin::art::finish(k.sp as usize, 22, k.gild),
                    15,
                    y,
                    false,
                    INK,
                    if matches!(st, Can::Yes | Can::Knows) { 0.0 } else { 0.45 },
                    22,
                );
                c.text(42, y + 3, k.name(), CREAM);
                draw_types(c, 42, y + 13, k.species());
                c.text(142, y + 8, &format!("Lv{}", k.lvl), DIM);
                c.text_right(302, y + 8, &st.text(), st.color());
            }
            let hint = match s {
                Source::Tutor(t, i)
                    if v.coins < TUTORS[t].teach[i].1 || (0..4).any(|m| v.mats[m] < TUTORS[t].teach[i].2[m]) =>
                {
                    "You can't pay for this yet   B: back"
                }
                _ => "A: teach   B: back",
            };
            c.text(12, 227, hint, DIM);
        }
        Page::Slot(s, who, cur) => {
            let Some(k) = v.party.get(who) else { return };
            let mv = &MOVES[s.mv() as usize];
            paper(c, &format!("Teach {} to {}?", mv.name, k.name()));
            describe(c, 22, s.mv());
            c.panel(8, 74, 304, 112);
            let n = slots(k);
            c.text(
                18,
                82,
                if n > 2 {
                    "It uses four moves at a time. Which should make way?"
                } else {
                    "It has room for another move."
                },
                CREAM,
            );
            for r in 0..n {
                let y = 101 + r as i32 * 16;
                if r == cur {
                    c.select(12, y - 3, 296, 16);
                }
                if r + 1 == n {
                    c.text(30, y, if n > 2 { "None of them, just learn it" } else { "Not yet, just learn it" }, CREAM);
                } else if n == 2 {
                    c.text(30, y, "Use it straight away", CREAM);
                } else {
                    let m = &MOVES[k.moves[r] as usize];
                    c.chip(18, y, m.ty.color());
                    c.text(30, y, m.name, CREAM);
                    c.text(136, y, m.ty.name(), m.ty.color());
                    c.text(182, y, &power(m), DIM);
                    c.text_right(300, y, &format!("Focus {}", m.cost), AMBER);
                }
            }
            if n > 2 && cur + 1 < n {
                c.text(12, 192, MOVES[k.moves[cur] as usize].desc, DIM);
            }
            c.text(12, 208, "It keeps everything it already knows.", CREAM);
            c.text(12, 224, "A: teach it   B: not now", DIM);
        }
    }
}
