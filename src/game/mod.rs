//! Game state, overworld, story events, menus and saving. Platform-independent:
//! call `tick(buttons)` 60 times a second, then show `cv.px` and pull audio from `synth`.
use crate::battle::arena::{weather, Arena};
use crate::battle::*;
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::features::bicycle;
use crate::features::candlewood;
use crate::features::flame::{self, Reading};
use crate::features::gather;
use crate::features::leaf;
use crate::features::lessons;
use crate::features::names::{self, Naming};
use crate::features::puzzle::{self, Live};
use crate::features::rekindle;
use crate::features::skills;
use crate::features::village::{self, Gain, Good, Play, Village};
use crate::kin;
use crate::platform::host::{Host, Word};
use crate::story::{self, Show};
use crate::world::maps::*;
use crate::world::tiles::{self, Props, P};
use crate::world::worldmap;
use std::collections::VecDeque;
use std::rc::Rc;

/// Buttons: current, newly pressed (with auto-repeat on directions).
#[derive(Default, Clone)]
pub struct Pad {
    now: u16,
    new: u16,
    rep: u32,
}

impl Pad {
    pub const UP: u16 = 1;
    pub const DOWN: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const A: u16 = 16;
    pub const B: u16 = 32;
    pub const START: u16 = 64;
    pub const SELECT: u16 = 128;
    pub fn feed(&mut self, b: u16) {
        self.new = b & !self.now;
        if b & 15 != 0 && b & 15 == self.now & 15 {
            self.rep += 1;
            if self.rep > 20 && self.rep % 6 == 0 {
                self.new |= b & 15;
            }
        } else {
            self.rep = 0;
        }
        self.now = b;
    }

    pub fn hit(&self, b: u16) -> bool {
        self.new & b != 0
    }

    /// A direction held down long enough to repeat.
    pub fn repeating(&self) -> bool {
        self.rep > 0
    }

    pub fn held(&self, b: u16) -> bool {
        self.now & b != 0
    }
}

pub enum Ev {
    Say(String),
    Ask(String, Vec<Ev>),
    Emote(i32, i32, i32),
    Fight(Foe, Vec<Kin>),
    Flag(usize),
    Give(usize, i32),
    Pay(i32),
    Join(u16, u8),
    Heal,
    Light(usize, i32),
    Shop,
    Lodge,
    /// Party slot, frame, new form, and whether a heartstone did it.
    Evolve(usize, i32, u16, bool),
    Accept(usize),
    Reward(usize),
    Charm(u8),
    Puzzle(puzzle::Act),
    Skill(skills::Act),
    Ending,
    /// Stand still for this many frames.
    Wait(i32),
    /// Fade out and wake up elsewhere: map, x, y, facing.
    Go(usize, i32, i32, u8),
    /// Anything else. Not for results: see `Game::to_save`.
    Do(fn(&mut Game)),
    /// A full-screen scene.
    Show(&'static Show),
    /// Start a pastime, or browse a market cart.
    Play(usize),
    Market(usize),
    /// Receive a lesson, or see what a tutor teaches.
    Lesson(usize),
    Tutor(usize),
    /// Offer to name a kin that has just joined.
    Name(names::Who),
    /// Choose a kin whose flame the lantern folder will read.
    Flame,
    Wheels(bicycle::Act),
    /// Something the keeper of Candlewood offers.
    Wood(candlewood::Act),
}

struct Dialog {
    pages: Vec<Vec<String>>,
    page: usize,
    typed: usize,
    yes: Option<Vec<Ev>>,
    cur: usize,
}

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

enum Menu {
    Main(usize),
    Party(usize, Option<usize>),
    PartyAct(usize, usize),
    Info(usize, usize),
    Teach(usize, usize, usize),
    Bag(usize),
    Journal(usize),
    /// One of the pages behind the journal, by its number in `story::pages`.
    Page(usize),
    Map,
    Options(usize),
    Controls,
    Craft(usize),
    Quests(usize),
    Train(usize, usize),
    Charm(usize, usize),
    Shop(usize),
    Lodge(usize, usize),
    Market(usize, usize),
    Lesson(lessons::Page),
    Name(Naming),
    Leaf(usize),
    Flame(Reading),
}

enum Mode {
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
    step: i32,
    turn_wait: i32,
    pub(crate) tail: (i32, i32, u8),
    tail_from: (i32, i32),
    pub(crate) grace: i32,
    fast_text: bool,
    pad: Pad,
    mode: Mode,
    menu: Vec<Menu>,
    pub(crate) ev: VecDeque<Ev>,
    dlg: Option<Dialog>,
    fade: Option<(i32, Option<Go>)>,
    banner: i32,
    pub(crate) toast: (i32, String),
    saved: Option<String>,
    ground: [Sprite; 2],
    /// The map it shows, and which conditional things were there.
    ground_map: (usize, u64),
    props: Props,
    pub(crate) people: Vec<(Look, [[Sprite; 3]; 3])>,
    chart: worldmap::Chart,
}

const N_CHARMS: usize = CHARMS.len();
const N_QUESTS: usize = QUESTS.len();
pub fn types_w(s: &Species) -> i32 {
    text_w(s.ty.name()) + s.ty2.map_or(0, |t| text_w(t.name()) + 8)
}

pub fn draw_types(c: &mut Canvas, x: i32, y: i32, s: &Species) {
    let x = x + {
        c.text(x, y, s.ty.name(), s.ty.color());
        text_w(s.ty.name())
    };
    if let Some(t) = s.ty2 {
        c.text(x + 2, y, "/", DIM);
        c.text(x + 8, y, t.name(), t.color());
    }
}

/// The slice of a long list to show so that `cur` stays in view.
fn window(cur: usize, len: usize, rows: usize) -> usize {
    cur.saturating_sub(rows / 2).min(len.saturating_sub(rows))
}

pub fn draw_party(c: &mut Canvas, list: &[Kin], cur: usize, title: &str, t: u64) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 8, title, AMBER);
    for (i, k) in list.iter().enumerate() {
        let y = 24 + i as i32 * 35;
        c.panel(8, y, 304, 34);
        if i == cur {
            c.select(11, y + 4, 298, 27);
        }
        let bob = if i == cur && t / 12 % 2 == 0 { 1 } else { 0 };
        let ic = icon(k);
        c.blit_fx(&ic, 15, y + 4 - bob, false, INK, if k.alive() { 0.0 } else { 0.6 }, 28);
        c.text(48, y + 6, k.name(), CREAM);
        draw_types(c, 48, y + 18, k.species());
        c.text(136, y + 6, &format!("Lv{}", k.lvl), AMBER);
        if !k.alive() {
            c.text(136, y + 18, "GUTTERED", RED);
        } else {
            c.text(136, y + 18, k.status.tag(), k.status.color());
        }
        c.hp_bar(204, y + 10, 94, k.hp as f32 / k.max_hp() as f32);
        c.text_right(299, y + 18, &format!("{}/{}", k.hp, k.max_hp()), CREAM);
    }
}

const MAIN: [&str; 10] = ["Kin", "Bag", "Craft", "Lessons", "Favours", "Journal", "Map", "Save", "Options", "Close"];
/// What can be done with a kin. Gilding takes a brush.
fn acts(brush: bool) -> &'static [&'static str] {
    if brush {
        &["Details", "Train", "Charm", "Teach", "Name", "Lead party", "Gild", "Cancel"]
    } else {
        &["Details", "Train", "Charm", "Teach", "Name", "Lead party", "Cancel"]
    }
}

/// Name, amount made and materials for a row of the crafting list: items first, then charms.
fn recipe(i: usize) -> (&'static str, i32, [i32; 4]) {
    if i < RECIPES.len() {
        let r = &RECIPES[i];
        (ITEMS[r.0].name, r.1, r.2)
    } else {
        let c = &CHARMS[i - RECIPES.len() + 1];
        (c.name, 1, c.mats)
    }
}

/// Where to look for a kin, for the journal.
fn habitat(sp: usize) -> String {
    let at: Vec<&str> = MAPS
        .iter()
        .enumerate()
        .filter(|(i, m)| {
            skills::lives_in_water(*i, sp)
                || m.wild.iter().any(|w| w.0 as usize == sp)
                || m.ents.iter().any(|e| matches!(e.2.core(), Ent::Guardian(s, ..) if *s as usize == sp))
        })
        .map(|(_, m)| m.name)
        .collect();
    if !at.is_empty() {
        return format!("Found: {}", at.join(", "));
    }
    for s in SPECIES.iter() {
        if let Some((l, to)) = s.evo {
            if to as usize == sp {
                return format!("From {} at level {l}", s.name);
            }
        }
        if let Some(a) = s.alt.iter().find(|a| a.1 as usize == sp) {
            return format!("From {} with {}", s.name, crate::data::a(ITEMS[a.0].name));
        }
    }
    match sp as u16 {
        WICKERLORN => return "Found: Farwick".into(),
        STILLWICK => return "Found: Wickhollow".into(),
        _ => {}
    }
    if matches!(sp, 0 | 2 | 4) {
        "Found: Nana Tallow's hearth".into()
    } else {
        String::new()
    }
}

fn icon(k: &Kin) -> Rc<Sprite> {
    kin::art::finish(k.sp as usize, 26, k.gild)
}

/// Everything a scene can still hand out, for `to_save`.
struct Owed {
    flags: [bool; N_FLAGS],
    lessons: [bool; lessons::N],
    coins: i32,
    bag: [i32; N_ITEMS],
    charms: [i32; N_CHARMS],
    mats: [i32; 4],
    quests: [(u8, i32); N_QUESTS],
    seen: Vec<bool>,
    friend: Vec<bool>,
    party: Vec<Kin>,
    lodge: Vec<Kin>,
    rng: Rng,
}

impl Owed {
    fn prize(&mut self, p: &Prize) {
        match *p {
            Prize::Item(i, n) => self.bag[i] = (self.bag[i] + n).min(99),
            Prize::Charm(c) => self.charms[c as usize] = (self.charms[c as usize] + 1).min(99),
        }
    }

    fn take(&mut self, e: &Ev) {
        match e {
            Ev::Flag(f) => self.flags[*f] = true,
            Ev::Lesson(i) => self.lessons[*i] = true,
            Ev::Pay(n) => self.coins += n,
            Ev::Give(i, n) => self.prize(&Prize::Item(*i, *n)),
            Ev::Charm(c) => self.prize(&Prize::Charm(*c)),
            Ev::Light(n, _) if *n < 3 => self.flags[F_BEACON + n] = true,
            Ev::Skill(skills::Act::Learn(k)) => self.flags[skills::F_SKILL + k] = true,
            Ev::Reward(q) => {
                self.quests[*q].0 = 2;
                if let Goal::Bring(m, n) = QUESTS[*q].goal {
                    self.mats[m] = (self.mats[m] - n).max(0);
                }
                self.coins += QUESTS[*q].coins;
                self.prize(&QUESTS[*q].prize);
            }
            Ev::Join(sp, l) => {
                let k = newcomer(*sp, *l, &mut self.rng);
                (self.seen[*sp as usize], self.friend[*sp as usize]) = (true, true);
                if self.party.len() < 6 {
                    self.party.push(k)
                } else {
                    self.lodge.push(k)
                }
            }
            _ => {}
        }
    }

    /// The first kin, if they are only just joining.
    fn first(&self) -> Option<u16> {
        if self.party.len() == 1 && self.lodge.is_empty() {
            Some(self.party[0].sp).filter(|s| matches!(s, 0 | 2 | 4))
        } else {
            None
        }
    }
}

/// A kin that joins as part of the story, so none of its gifts is poor.
fn newcomer(sp: u16, l: u8, rng: &mut Rng) -> Kin {
    let mut k = Kin::wild(sp, l, rng);
    for g in &mut k.gift {
        *g = (*g).max(6);
    }
    k.hp = k.max_hp();
    k
}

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

    // ------------------------------------------------------------ saving
    /// The game as text. Whatever a scene has already decided but not yet shown is written as if it had been, so
    /// closing the game in the middle of one never takes back a win or its prize.
    pub fn to_save(&self) -> String {
        let mut o = Owed {
            flags: self.flags,
            lessons: self.lessons,
            coins: self.coins,
            bag: self.bag,
            charms: self.charms,
            mats: self.mats,
            quests: self.quests,
            seen: self.seen.clone(),
            friend: self.friend.clone(),
            party: self.party.clone(),
            lodge: self.lodge.clone(),
            rng: self.rng.clone(),
        };
        for e in &self.ev {
            o.take(e);
        }
        let story = story::State { first: self.story.first.or(o.first()), ..self.story.clone() };
        let dots = |v: &[u8]| v.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(".");
        let kin = |k: &Kin| {
            format!(
                "{},{},{},{},{},{},{}.{}.{}.{}.{}.{}",
                k.sp,
                k.lvl,
                k.xp,
                k.hp,
                k.status as u8,
                dots(&k.moves),
                k.temper,
                dots(&k.gift),
                dots(&k.train),
                k.charm,
                k.gild as u8,
                k.knack
            )
        };
        let bits = |v: &[bool]| v.iter().map(|b| if *b { '1' } else { '0' }).collect::<String>();
        let mut s = format!(
            "lanternkin 1\n\
            pos {} {} {} {}\n\
            home {} {} {}\n\
            coins {}\n\
            bag {}\n\
            flags {}\n\
            seen {}\n\
            friend {}\n\
            opts {} {} {}\n",
            self.map,
            self.x,
            self.y,
            self.dir,
            self.home.0,
            self.home.1,
            self.home.2,
            o.coins,
            o.bag.map(|b| b.to_string()).join(" "),
            bits(&o.flags),
            bits(&o.seen),
            bits(&o.friend),
            (self.synth.music_vol * 10.0).round() as i32,
            (self.synth.sfx_vol * 10.0).round() as i32,
            self.fast_text as i32
        );
        s += &format!(
            "charms {}\nmats {}\nquests {}\nmore {} {}\n",
            o.charms.map(|b| b.to_string()).join(" "),
            o.mats.map(|b| b.to_string()).join(" "),
            o.quests.map(|q| format!("{} {}", q.0, q.1)).join(" "),
            self.trial,
            self.level
        );
        s += &self.village.to_save();
        s += &self.embers.to_save();
        s += &self.gathering.to_save();
        s += &format!("leaf {}\n", bits(&self.leaf));
        s += &self.wood.to_save();
        s += &format!("been {}\ncleared {}\n", bits(&self.been), bits(&self.cleared));
        s += &self.wheels.to_save();
        s += &story.to_save();
        for k in &o.party {
            s += &format!("party {}\n", kin(k));
        }
        for k in &o.lodge {
            s += &format!("lodge {}\n", kin(k));
        }
        s += &lessons::to_save(&o.lessons, &o.party, &o.lodge);
        s += &names::to_save(&o.party, &o.lodge);
        s += &flame::to_save(&o.party, &o.lodge);
        s
    }

    /// Loads a save; returns false (possibly partly applied, so the title offers only New Game) if malformed.
    pub fn load(&mut self, s: &str) -> bool {
        let mut lines = s.lines();
        // Zero bytes are what a power cut leaves in a half-written file.
        if lines.next() != Some("lanternkin 1") || s.contains('\0') {
            return false;
        }
        let (mut party, mut lodge, mut counted) = (vec![], vec![], false);
        self.wheels = Default::default();
        self.wood = Default::default();
        self.village = Village::new(0); // what a save from before village life gets
        self.story = Default::default();
        for l in lines {
            let Some((key, val)) = l.split_once(' ') else { continue };
            let n: Vec<i32> = val.split(' ').filter_map(|v| v.parse().ok()).collect();
            let bits = |out: &mut [bool]| {
                for (o, c) in out.iter_mut().zip(val.chars()) {
                    *o = c == '1'
                }
            };
            match key {
                "pos" if n.len() == 4 => {
                    (self.map, self.x, self.y, self.dir) = (n[0] as usize, n[1], n[2], n[3] as u8 & 3)
                }
                "home" if n.len() == 3 => self.home = (n[0] as usize, n[1], n[2]),
                "coins" if n.len() == 1 => self.coins = n[0].max(0),
                "bag" if n.len() >= 6 => {
                    for (b, v) in self.bag.iter_mut().zip(&n) {
                        *b = (*v).clamp(0, 99)
                    }
                }
                "charms" => {
                    for (b, v) in self.charms.iter_mut().zip(&n) {
                        *b = (*v).clamp(0, 99)
                    }
                }
                "mats" => {
                    for (b, v) in self.mats.iter_mut().zip(&n) {
                        *b = (*v).clamp(0, 999)
                    }
                }
                "quests" => {
                    for (q, v) in self.quests.iter_mut().zip(n.chunks_exact(2)) {
                        *q = (v[0].clamp(0, 2) as u8, v[1].clamp(0, 9999))
                    }
                }
                "more" if n.len() == 2 => {
                    self.trial = n[0].clamp(0, 99999) as u32;
                    self.level = n[1].clamp(0, 2) as u8;
                }
                "flags" => bits(&mut self.flags),
                "embers" => self.embers.load(&n),
                "gather" => self.gathering.load(&n),
                "leaf" => bits(&mut self.leaf),
                "seen" => bits(&mut self.seen),
                "friend" => bits(&mut self.friend),
                "cleared" => bits(&mut self.cleared),
                "wheels" => self.wheels.load(&n),
                "been" => {
                    bits(&mut self.been);
                    counted = true;
                }
                "opts" if n.len() == 3 => {
                    self.synth.music_vol = n[0] as f32 / 10.0;
                    self.synth.sfx_vol = n[1] as f32 / 10.0;
                    self.fast_text = n[2] == 1;
                }
                "party" | "lodge" => {
                    let f: Vec<&str> = val.split(',').collect();
                    if !(6..=7).contains(&f.len()) {
                        return false;
                    }
                    let v: Vec<i32> = f[..5].iter().filter_map(|x| x.parse().ok()).collect();
                    let moves: Vec<u8> = f[5]
                        .split('.')
                        .filter_map(|m| m.parse().ok())
                        .filter(|&m| (m as usize) < MOVES.len())
                        .take(4)
                        .collect();
                    if v.len() != 5 || !(0..SPECIES.len() as i32).contains(&v[0]) || moves.is_empty() {
                        return false;
                    }
                    let mut k = Kin::new(v[0] as u16, v[1].clamp(1, MAX_LVL as i32) as u8);
                    // Saves from before tempers and training simply leave these at their neutral values.
                    if let Some(x) = f.get(6) {
                        let x: Vec<u8> = x.split('.').filter_map(|m| m.parse().ok()).collect();
                        if x.len() != 12 || x[0] as usize >= TEMPERS.len() || x[9] as usize >= CHARMS.len() {
                            return false;
                        }
                        (k.temper, k.charm, k.gild, k.knack) = (x[0], x[9], x[10] == 1, x[11] & 1);
                        for i in 0..4 {
                            k.gift[i] = x[1 + i].min(15);
                            k.train[i] = x[5 + i].min(20);
                        }
                        if k.points_left() < 0 {
                            k.train = [0; 4];
                        }
                    }
                    k.xp = v[2].max(0);
                    k.hp = v[3].clamp(0, k.max_hp());
                    k.status = [Status::Fine, Status::Scorch, Status::Chill, Status::Snooze, Status::Daze]
                        [v[4].clamp(0, 4) as usize];
                    k.moves = moves;
                    if key == "party" {
                        party.push(k)
                    } else {
                        lodge.push(k)
                    }
                }
                "candlewood" => self.wood.load(&n),
                _ => {
                    self.village.load(key, &n);
                    self.story.load(key, &n);
                }
            }
        }
        lessons::load(s, &mut self.lessons, &mut party, &mut lodge);
        names::load(s, &mut party, &mut lodge);
        flame::load(s, &mut party, &mut lodge);
        if self.map >= MAPS.len() || self.home.0 >= MAPS.len() || party.len() > 6 {
            return false;
        }
        // Nobody travels alone once they have set out, so the rest of this file is missing.
        if self.flags[F_START] && party.is_empty() {
            return false;
        }
        self.flags[F_ALWAYS] = true;
        self.flags[F_NONE] = false;
        // A win is saved a few seconds before its beacon lights. Closing the game in between left the road fogged for
        // good.
        for (k, kp) in KEEPERS.iter().enumerate() {
            if let Some(n) = kp.beacon {
                if self.flags[k] {
                    self.flags[F_BEACON + n] = true;
                }
            }
        }
        skills::settle(self);
        self.embers.settle(&self.flags, self.village.day());
        if !counted {
            self.been = worldmap::retrace(&self.flags, &self.quests, &[self.map, self.home.0]);
        }
        self.party = party;
        self.lodge = lodge;
        // A newer version may have built something where the player stood.
        let (m, x, y) = self.home;
        self.home = self.open_spot(m, x, y).map_or((LODGE, 7, 7), |(x, y)| (m, x, y));
        (self.map, self.x, self.y) =
            self.open_spot(self.map, self.x, self.y).map_or(self.home, |(x, y)| (self.map, x, y));
        if self.story.first.is_none() && self.flags[F_START] {
            self.story.first = story::guess_first(self);
        }
        self.settle_pos();
        story::loaded(self);
        true
    }

    /// Saves before the page reloads. Returns false when saving now would lose or overwrite something:
    /// mid-battle, mid-conversation, or in a new game that has not earned its first save.
    pub fn save_now(&mut self) -> bool {
        match self.mode {
            Mode::Title(_) => true,
            // The world stands still behind a pastime, and prizes are banked as they are won.
            Mode::Play(_) | Mode::Wood(_) => {
                self.autosave();
                true
            }
            Mode::World if self.flags[F_START] && self.ev.is_empty() && self.dlg.is_none() && self.fade.is_none() => {
                self.autosave();
                true
            }
            _ => false,
        }
    }

    /// Whether there is a game to continue, which is false if the save given to `new` could not be loaded.
    pub fn has_save(&self) -> bool {
        self.saved.is_some()
    }

    /// The shell's answer to `save_out`: written, or why not.
    pub fn save_done(&mut self, r: Result<(), String>) {
        match self.host.report(r) {
            Some(Word::Toast(s)) => self.toast = (90, s.into()),
            // The title screen shows the reason itself.
            Some(Word::Say(s)) if !matches!(self.mode, Mode::Title(_)) => self.say(&s),
            _ => {}
        }
    }
    pub(crate) fn autosave(&mut self) {
        self.save_out = Some(self.to_save());
    }

    /// This spot if someone can stand there, or else the nearest one that isn't walled in. None if the whole map is.
    fn open_spot(&self, m: usize, x: i32, y: i32) -> Option<(i32, i32)> {
        let live = Live::new(m, &self.flags);
        let open = |x: i32, y: i32| {
            !solid(self.tile(m, x, y))
                && !live.solid(x, y)
                && !self.here(m, x, y).is_some_and(|e| self.present(e))
                && lessons::at(m, x, y, &self.lessons).is_none()
                && bicycle::at(m, x, y, &self.flags).is_none()
        };
        // In an unsolved puzzle room, `settle_pos` goes to the bell from wherever this is.
        if open(x, y) || live.safe(x, y).is_some() || skills::swimmable(m, x, y) {
            return Some((x, y));
        }
        let (w, h) = (MAPS[m].w(), MAPS[m].h());
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        // Everywhere that someone coming in through a door could walk to.
        let mut q: Vec<(i32, i32)> = (0..w * h)
            .map(|i| (i % w, i / w))
            .filter(|p| open(p.0, p.1) && matches!(self.here(m, p.0, p.1), Some(Ent::Warp(..))))
            .collect();
        let mut seen = q.clone();
        let mut new = vec![true; (w * h) as usize];
        for p in &q {
            new[(p.1 * w + p.0) as usize] = false;
        }
        while let Some(p) = q.pop() {
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if open(n.0, n.1) && std::mem::take(&mut new[(n.1 * w + n.0) as usize]) {
                    seen.push(n);
                    q.push(n);
                }
            }
        }
        seen.into_iter()
            .filter(|p| !matches!(self.here(m, p.0, p.1), Some(Ent::Warp(..))))
            .min_by_key(|p| ((p.0 - x).pow(2) + (p.1 - y).pow(2), p.1, p.0))
    }

    fn settle_pos(&mut self) {
        self.been[self.map] = true;
        self.story.rested.clear();
        self.puzzle = Live::new(self.map, &self.flags);
        if let Some(p) = self.puzzle.safe(self.x, self.y) {
            (self.x, self.y) = p;
        }
        self.from = (self.x, self.y);
        self.tail = (self.x, self.y, self.dir);
        self.tail_from = (self.x, self.y);
        self.prog = 0;
    }

    // ------------------------------------------------------------ queries
    pub fn m(&self) -> &'static Map {
        &MAPS[self.map]
    }

    pub fn in_battle(&self) -> bool {
        matches!(self.mode, Mode::Battle(_))
    }

    /// One-line description of what the game is waiting on, for tests and bug reports.
    pub fn debug(&self) -> String {
        let b = if let Mode::Battle(a) = &self.mode { a.debug() } else { String::new() };
        format!(
            "menus {} events {} dialog {} fade {} prog {} {b}",
            self.menu.len(),
            self.ev.len(),
            self.dlg.is_some(),
            self.fade.is_some(),
            self.prog
        )
    }

    /// Queue a story event directly; used by the screenshot gallery.
    pub fn debug_event(&mut self, e: Ev) {
        self.ev.push_back(e);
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

    /// Terrain as it is at this point in the story.
    pub fn tile(&self, m: usize, x: i32, y: i32) -> char {
        MAPS[m].tile_in(x, y, &self.flags)
    }

    /// Who or what is at this spot at this point in the story, seen through any condition.
    pub fn here(&self, m: usize, x: i32, y: i32) -> Option<&'static Ent> {
        let mut e = MAPS[m].ent(x, y)?;
        while let Ent::If(w, _, inner) = e {
            if !w.holds(&self.flags) {
                return None;
            }
            e = inner;
        }
        Some(e)
    }

    /// Which entities currently stand on the map and block the way.
    fn present(&self, e: &Ent) -> bool {
        match e {
            Ent::Fog(f) => !self.flags[*f],
            Ent::Item(i, ..) => !self.flags[item_flag(*i)],
            Ent::Nook(i, _) => !self.cleared[*i],
            Ent::Guardian(_, _, f) => !self.flags[*f],
            Ent::Trial => self.flags[F_END],
            Ent::Starter(_) => !self.flags[F_START],
            Ent::Boss => !self.flags[F_END],
            Ent::Later(f, ..) | Ent::Stall(_, _, f) => self.flags[*f],
            Ent::If(w, _, e) => w.holds(&self.flags) && self.present(e),
            Ent::Mist(w, _) => !w.holds(&self.flags),
            Ent::Thing(t) => t.solid,
            Ent::Warp(..) | Ent::Piece(_) => false,
            _ => true,
        }
    }

    pub fn blocked(&self, m: usize, x: i32, y: i32) -> bool {
        solid(self.tile(m, x, y))
            || self.here(m, x, y).is_some_and(|e| self.present(e))
            || (m == self.puzzle.map && self.puzzle.solid(x, y))
            || (m == self.map && story::blocks(self, x, y))
            || lessons::at(m, x, y, &self.lessons).is_some()
            || bicycle::at(m, x, y, &self.flags).is_some()
    }

    // ------------------------------------------------------------ main loop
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
    pub(crate) fn fade_to(&mut self, g: Go) {
        if self.fade.is_none() {
            self.fade = Some((0, Some(g)));
        }
    }

    fn title(&mut self, p: &Pad) {
        if self.host.open {
            if p.hit(!0) {
                self.host.open = false;
                self.synth.sfx(Sfx::Ok);
            }
            return;
        }
        let Mode::Title(cur) = &mut self.mode else { return };
        let n = if self.saved.is_some() { 2 } else { 1 };
        if n == 2 && (p.hit(Pad::UP) || p.hit(Pad::DOWN)) {
            *cur = 1 - *cur;
            self.synth.sfx(Sfx::Blip);
        }
        if p.hit(Pad::A) || p.hit(Pad::START) {
            let cont = n == 2 && *cur == 0;
            self.synth.sfx(Sfx::Ok);
            self.host.notice.clear();
            if !cont {
                let (m, s, f) = (self.synth.music_vol, self.synth.sfx_vol, self.fast_text);
                let mut g = Game::new(self.rng.0 ^ self.ticks, None);
                (g.synth.music_vol, g.synth.sfx_vol, g.fast_text) = (m, s, f);
                g.level = self.level;
                g.wheels.always = self.wheels.always;
                g.drawing = self.drawing;
                g.pad = p.clone();
                g.host = std::mem::take(&mut self.host);
                *self = g;
                self.say(
                    "Long ago, the island of Tarnholm kept three beacons, and the kin of light came gladly to its \
                    shores.\n\
                    Then the Hush rolled in from the sea. One by one, the beacons went dark.\n\
                    This morning, Nana Tallow has asked for you.",
                );
            }
            let (m, x, y, d) = (self.map, self.x, self.y, self.dir);
            self.fade_to(Go::Warp(m, x, y, d));
        }
    }

    fn go(&mut self, g: Go) {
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

    /// A rival's team, nudged by the difficulty setting.
    pub(crate) fn rivals(&self, team: &[(u16, u8)]) -> Vec<Kin> {
        team.iter()
            .map(|t| {
                let l = t.1 as i32 + if t.1 < 6 { 0 } else { self.level as i32 * 2 - 2 };
                let mut k = Kin::new(t.0, l.clamp(2, MAX_LVL as i32) as u8);
                if self.level == 2 {
                    k.gift = [11; 4];
                    k.hp = k.max_hp();
                }
                k
            })
            .collect()
    }

    /// Each round of the trial brings more kin, stronger ones, and in the end the grown forms.
    fn trial_team(&mut self, round: u32) -> Vec<Kin> {
        let top = self.party.iter().map(|k| k.lvl).max().unwrap_or(5) as i32;
        let lvl = (top - 4 + round as i32 / 2).clamp(5, MAX_LVL as i32) as u8;
        (0..(1 + round / 3).min(5))
            .map(|_| {
                let sp = loop {
                    let i = self.rng.below(N_COMMON as u32) as usize;
                    let s = &SPECIES[i];
                    let grown = s.evo.is_none_or(|e| e.0 > lvl);
                    if i != 24 && (grown || round < 4) && (s.base.iter().sum::<i32>() < 270 + round as i32 * 8) {
                        break i as u16;
                    }
                };
                Kin::wild(sp, lvl, &mut self.rng)
            })
            .collect()
    }

    fn progress(&self, q: usize) -> (i32, i32) {
        match QUESTS[q].goal {
            Goal::Bring(m, n) => (self.mats[m].min(n), n),
            Goal::Befriend(sp) => (self.friend[sp as usize] as i32, 1),
            Goal::Friends(n) => ((self.friend.iter().filter(|f| **f).count() as i32).min(n as i32), n as i32),
            Goal::Defeat(_, n) | Goal::Blaze(n) => (self.quests[q].1.min(n), n),
        }
    }

    fn chart_view(&self) -> worldmap::View {
        let favours = (0..N_QUESTS)
            .map(|q| {
                let (a, b) = self.progress(q);
                worldmap::Favour {
                    quest: q,
                    state: self.quests[q].0,
                    ready: a >= b,
                    line: format!("{} - {}", QUESTS[q].name, self.goal_line(q)),
                }
            })
            .collect();
        worldmap::View {
            flags: self.flags.to_vec(),
            been: self.been.clone(),
            map: self.map,
            favours,
            gathered: self.gathered().map(|(m, sp)| (worldmap::place_of(m), sp)),
            relit: (0..MAPS.len())
                .filter(|&m| self.been[m])
                .flat_map(|m| self.relit_on(m).map(move |n| (worldmap::place_of(m), n)))
                .collect(),
        }
    }

    fn goal_line(&self, q: usize) -> String {
        let (a, b) = self.progress(q);
        let what = match QUESTS[q].goal {
            Goal::Bring(m, _) => format!("{}s gathered", MATS[m]),
            Goal::Befriend(sp) => format!("{} befriended", SPECIES[sp as usize].name),
            Goal::Friends(_) => "Kinds befriended".into(),
            Goal::Defeat(t, _) => format!("{} kin bested", t.name()),
            Goal::Blaze(_) => "Kin blazed up".into(),
        };
        format!("{what}: {a}/{b}")
    }

    /// What the shop here sells: items, then lessons, numbered from N_ITEMS. Heartstones appear as the journey goes on.
    fn stock(&self) -> Vec<usize> {
        let hearts: &[usize] = match self.map {
            HKILN => &[FERNHEART, COALHEART, CRAGHEART],
            HSALT => &[RILLHEART, GALEHEART, BOLTHEART],
            HLOW => &[6, 7, 8, 9, 10, 11, 12, 13],
            _ => &[],
        };
        (0..N_BATTLE)
            .chain(lessons::on_sale(self.map, &self.lessons).map(|l| N_ITEMS + l))
            .chain(hearts.iter().copied())
            .collect()
    }

    /// Materials and favours for every kin bested.
    fn spoils(&mut self, downed: &[u16]) {
        let mut got = [0; 4];
        for &sp in downed {
            let s = &SPECIES[sp as usize];
            for t in std::iter::once(s.ty).chain(s.ty2) {
                if self.rng.pct(65) {
                    got[mat_of(t)] += 1;
                }
            }
            for (i, q) in QUESTS.iter().enumerate() {
                if let Goal::Defeat(t, _) = q.goal {
                    if self.quests[i].0 == 1 && s.types().contains(&t) {
                        self.quests[i].1 += 1;
                    }
                }
            }
        }
        for i in 0..4 {
            self.mats[i] = (self.mats[i] + got[i]).min(999);
        }
        let s: Vec<String> = (0..4)
            .filter(|&i| got[i] > 0)
            .map(|i| format!("+{} {}{}", got[i], MATS[i], if got[i] > 1 { "s" } else { "" }))
            .collect();
        if !s.is_empty() {
            self.toast = (150, s.join(", "));
        }
    }

    fn end_fight(&mut self, b: Battle) {
        self.spoils(&b.downed);
        self.village.pass(30);
        self.gather();
        let grew = b.grew.clone();
        self.party = b.mine.clone();
        self.grace = 5;
        self.synth.play(self.m().tune);
        if !story::ended(self, &b) {
            self.outcome(&b);
            let kind = matches!(b.foe, Foe::Trial(_))
                || b.foe.flag().and_then(story::duel).is_some_and(|d| d.friendly.is_some());
            if b.over == Some(Outcome::Lost) && !kind {
                return self.autosave();
            }
        }
        for (i, k) in self.party.iter().enumerate() {
            if let Some((l, to)) = k.species().evo {
                if k.alive() && k.lvl >= l && grew.get(i) == Some(&true) {
                    self.ev.push_front(Ev::Evolve(i, 0, to, false));
                }
            }
        }
        self.autosave();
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

    /// What a battle usually leads to.
    fn outcome(&mut self, b: &Battle) {
        match b.over {
            Some(Outcome::Caught) => {
                if let Foe::Rare(f) = b.foe {
                    self.flags[f] = true;
                }
                let mut k = b.theirs[b.side[1].at].clone();
                let n = k.name();
                let first = !self.friend[k.sp as usize];
                self.friend[k.sp as usize] = true;
                if first {
                    self.ev.push_back(Ev::Say(format!("{n}'s page was added to your journal!")));
                    self.leaf_news();
                }
                let lodge = self.party.len() >= 6;
                if lodge {
                    k.heal_full();
                    self.lodge.push(k);
                    self.ev.push_back(Ev::Say(format!("Your party is full, so {n} went ahead to the hearth lodge.")));
                } else {
                    self.party.push(k);
                }
                self.ev.push_back(Ev::Name((lodge, if lodge { self.lodge.len() } else { self.party.len() } - 1)));
            }
            Some(Outcome::Lost) if matches!(b.foe, Foe::Trial(_)) => {
                let Foe::Trial(r) = b.foe else { return };
                for k in &mut self.party {
                    k.heal_full();
                }
                self.say(&format!(
                    "The trial lamps dim. You held out for {} round{}!\n\
                    Nothing is lost, and your kin are already warming up.",
                    r - 1,
                    if r == 2 { "" } else { "s" }
                ));
            }
            Some(Outcome::Lost) if b.foe.flag().and_then(story::duel).is_some_and(|d| d.friendly.is_some()) => {
                let Some(d) = b.foe.flag().and_then(story::duel) else { return };
                for k in &mut self.party {
                    k.heal_full();
                }
                self.story.rested.push(d.flag);
                self.say(&format!("{}: {}", d.who.name, d.friendly.unwrap_or_default()));
            }
            Some(Outcome::Lost) => {
                let fee = self.coins / 10;
                self.coins -= fee;
                self.go_home();
                self.say(&format!(
                    "Your lantern guttered out...\n\
                    Kind hands carried you back to the hearth. You're {fee} coins lighter, but everyone is warm and \
                    well."
                ));
            }
            Some(Outcome::Won) => match b.foe {
                Foe::Keeper(k) if self.flags[k] => self.rematch_won(k),
                Foe::Keeper(k) => {
                    self.flags[k] = true;
                    self.embers.beaten(k, self.village.day());
                    let Some(kp) = keeper(k) else { return };
                    self.synth.play(Tune::Win);
                    self.ev.push_back(Ev::Say(format!("{}: {}", kp.name, kp.beaten)));
                    if kp.pay > 0 {
                        self.ev.push_back(Ev::Pay(kp.pay));
                    }
                    self.lesson_gift(&Ent::Keeper(k, 0));
                    if let Some(n) = kp.beacon {
                        self.ev.push_back(Ev::Light(n, 0));
                        self.warden_teaches(n);
                    }
                    if let Some(f) = story::duel(k).and_then(|d| d.then) {
                        f(self);
                    }
                }
                Foe::Boss => {
                    self.synth.play(Tune::Dawn);
                    self.friend[24] = true;
                    self.say(
                        "The fog falls away. Beneath it stands a stag, blinking at your lantern as if it had never \
                        seen anything so kind.\n\
                        It was never wicked. It was only left alone in the dark.\n\
                        You lift your light to the old lamp, and the Tallow Light wakes.",
                    );
                    self.ev.push_back(Ev::Light(3, 0));
                    self.ev.push_back(Ev::Flag(F_END));
                    self.ev.push_back(Ev::Join(25, 25));
                    self.ev.push_back(Ev::Ending);
                }
                Foe::Rare(_) => self.say(&format!(
                    "{} fades into the light, unhurt. It will be back. Perhaps a lantern would say more than a battle.",
                    b.theirs[0].name()
                )),
                Foe::Trial(r) => {
                    self.trial = self.trial.max(r);
                    self.coins += 30 + r as i32 * 10;
                    for k in &mut self.party {
                        if k.alive() {
                            k.hp = (k.hp + k.max_hp() * 3 / 10).min(k.max_hp());
                        }
                    }
                    if r % 5 == 0 {
                        for k in &mut self.party {
                            k.heal_full();
                        }
                        let c = 1 + self.rng.below(N_CHARMS as u32 - 1) as u8;
                        self.say(&format!("Round {r}! The lamps flare, and your whole party is made whole."));
                        self.ev.push_back(Ev::Charm(c));
                    }
                    let team = self.trial_team(r + 1);
                    self.ev.push_back(Ev::Ask(
                        format!("Round {r} is yours. The next lamp is lit. Go on?"),
                        vec![Ev::Fight(Foe::Trial(r + 1), team)],
                    ));
                }
                Foe::Wild => self.coins += 4 + b.theirs[0].lvl as i32 * 2,
            },
            _ => {}
        }
    }

    /// Ends the current battle at once.
    #[cfg(test)]
    pub(crate) fn finish(&mut self, o: Outcome) {
        let Mode::Battle(mut a) = std::mem::replace(&mut self.mode, Mode::World) else {
            panic!("no battle: {}", self.debug())
        };
        a.b.over = Some(o);
        self.end_fight(a.b);
    }

    /// The player's kin in the current battle.
    #[cfg(test)]
    pub(crate) fn arena_mine(&mut self) -> Option<&mut Vec<Kin>> {
        if let Mode::Battle(a) = &mut self.mode {
            Some(&mut a.b.mine)
        } else {
            None
        }
    }

    /// How many rows the journal has.
    #[cfg(test)]
    pub(crate) fn debug_kinds(&self) -> usize {
        self.kinds().len()
    }

    pub fn say(&mut self, s: &str) {
        self.ev.push_back(Ev::Say(s.to_string()));
    }
    pub(crate) fn open(&mut self, s: &str, yes: Option<Vec<Ev>>) {
        debug_assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "the font can't print this: {s}");
        let mut pages = vec![];
        for part in s.split('\n') {
            for ch in wrap(part, 292).chunks(3) {
                pages.push(ch.to_vec());
            }
        }
        self.dlg = Some(Dialog { pages, page: 0, typed: 0, yes, cur: 0 });
    }

    fn world(&mut self, p: &Pad) {
        self.banner = (self.banner - 1).max(0);
        self.toast.0 = (self.toast.0 - 1).max(0);
        self.puzzle_frame();
        story::tick(self);
        if let Some(d) = &mut self.dlg {
            let total: usize = d.pages[d.page].iter().map(|l| l.len()).sum();
            let last = d.page + 1 == d.pages.len();
            if d.typed < total {
                if d.typed % 3 == 0 {
                    self.synth.sfx(Sfx::Blip);
                }
                d.typed += if self.fast_text || p.held(Pad::B) { 4 } else { 1 };
                if p.hit(Pad::A) {
                    d.typed = total;
                }
            } else {
                let ask = last && d.yes.is_some();
                if ask && (p.hit(Pad::UP) || p.hit(Pad::DOWN)) {
                    d.cur = 1 - d.cur;
                    self.synth.sfx(Sfx::Blip);
                }
                if p.hit(Pad::A) || (p.hit(Pad::B)) {
                    if !last {
                        d.page += 1;
                        d.typed = 0;
                    } else {
                        let yes = d.yes.take().filter(|_| d.cur == 0 && !p.hit(Pad::B));
                        self.dlg = None;
                        if let Some(v) = yes {
                            self.synth.sfx(Sfx::Ok);
                            for e in v.into_iter().rev() {
                                self.ev.push_front(e);
                            }
                        }
                    }
                }
            }
            return;
        }
        if !self.menu.is_empty() {
            return self.menus(p);
        }
        self.wheels_frame(p);
        if self.prog > 0 {
            return self.walk(p);
        }
        if let Some(e) = self.ev.pop_front() {
            return self.event(e, p);
        }
        if p.hit(Pad::START) || p.hit(Pad::SELECT) {
            self.menu.push(Menu::Main(0));
            self.synth.sfx(Sfx::Ok);
            return;
        }
        if p.hit(Pad::A) {
            return self.interact();
        }
        self.turn_wait = (self.turn_wait - 1).max(0);
        let want = if self.cycling() {
            self.steer()
        } else {
            [(Pad::UP, UP), (Pad::DOWN, DOWN), (Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT)]
                .iter()
                .find(|b| p.held(b.0))
                .map(|b| b.1)
        };
        let Some(d) = want else {
            self.step = 0;
            return;
        };
        if d != self.dir {
            self.dir = d;
            if self.step == 0 {
                self.turn_wait = 5;
            }
        }
        if self.turn_wait > 0 {
            return;
        }
        let (dx, dy) = delta(d);
        let (nx, ny) = (self.x + dx, self.y + dy);
        // Something solid may give way: `None` if it doesn't, `Some(false)` while it is thinking about it.
        let gives = if !self.blocked(self.map, nx, ny) || self.paddles(nx, ny) || self.lean(nx, ny, d) {
            Some(true)
        } else {
            story::shove(self, nx, ny, d)
        };
        if gives != Some(true) {
            if gives.is_none()
                && p.hit(Pad::UP | Pad::DOWN | Pad::LEFT | Pad::RIGHT)
                && !self.puzzle.can_push(nx, ny, d)
            {
                self.synth.sfx(Sfx::Bump);
                if matches!(self.here(self.map, nx, ny), Some(Ent::Fog(_) | Ent::Mist(..)))
                    || self.across_the_road(nx, ny)
                {
                    self.interact();
                }
            }
            self.step = 0;
            return;
        }
        self.glide(nx, ny);
        self.step += 1;
        self.walk(p);
    }

    /// Sets off for the next tile, with the lead kin close behind.
    pub(crate) fn glide(&mut self, nx: i32, ny: i32) {
        self.tail_from = (self.tail.0, self.tail.1);
        let (tx, ty) = (self.x - self.tail.0, self.y - self.tail.1);
        let td = if tx > 0 {
            RIGHT
        } else if tx < 0 {
            LEFT
        } else if ty > 0 {
            DOWN
        } else if ty < 0 {
            UP
        } else {
            self.tail.2
        };
        self.tail = (self.x, self.y, td);
        self.from = (self.x, self.y);
        (self.x, self.y) = (nx, ny);
        self.prog = 1;
    }

    fn walk(&mut self, p: &Pad) {
        self.prog += if self.puzzle.rolling() { 3 } else { self.pace(p) };
        if self.prog < 48 {
            return;
        }
        self.prog = 0;
        self.village.pass(1);
        self.gather();
        self.from = (self.x, self.y);
        self.tail_from = (self.tail.0, self.tail.1);
        if let Some(Ent::Warp(to, mk, d)) = self.here(self.map, self.x, self.y) {
            let (mx, my) = MAPS[*to].find(*mk).expect("checked by tests");
            let (dx, dy) = delta(*d);
            self.synth.sfx(Sfx::Door);
            return self.fade_to(Go::Warp(*to, mx + dx, my + dy, *d));
        }
        if story::step(self) {
            return;
        }
        if self.party.iter().any(|k| k.alive()) && self.spotted() {
            return;
        }
        self.grace -= 1;
        if self.afloat() {
            return self.bob();
        }
        if self.rolled() {
            return;
        }
        let m = self.m();
        if self.grace < 0
            && wild_tile(self.tile(self.map, self.x, self.y))
            && !m.wild.is_empty()
            && self.party.iter().any(|k| k.alive())
            && !story::quiet(self)
            && self.rng.pct(10)
        {
            let mut r = self.rng.below(m.wild.iter().map(|w| w.1).sum());
            let sp = m
                .wild
                .iter()
                .find(|w| {
                    if r < w.1 {
                        true
                    } else {
                        r -= w.1;
                        false
                    }
                })
                .unwrap()
                .0;
            let l = m.lvls.0 + self.rng.below((m.lvls.1 - m.lvls.0 + 1) as u32) as u8;
            self.synth.sfx(Sfx::Alert);
            let k = Kin::wild(sp, l, &mut self.rng);
            let k = self.flock(k);
            self.fade_to(Go::Fight(Foe::Wild, vec![k]));
        }
    }

    /// Keepers challenge anyone who crosses their line of sight.
    fn spotted(&mut self) -> bool {
        let m = self.m();
        for y in 0..m.h() {
            for x in 0..m.w() {
                let Some(Ent::Keeper(k, d)) = self.here(self.map, x, y) else { continue };
                if self.flags[*k] || self.story.rested.contains(k) || story::waits(*k, &self.flags).is_some() {
                    continue;
                }
                let (dx, dy) = delta(*d);
                for i in 1..=story::duel(*k).map_or(4, |d| d.sight) {
                    let (sx, sy) = (x + dx * i, y + dy * i);
                    if (sx, sy) == (self.x, self.y) {
                        self.synth.sfx(Sfx::Alert);
                        self.ev.push_back(Ev::Emote(x, y, 0));
                        self.duel(*k);
                        return true;
                    }
                    if self.blocked(self.map, sx, sy) {
                        break;
                    }
                }
            }
        }
        false
    }

    /// A keeper's words and then their battle, wherever they are and whether or not they stand on the map.
    pub fn duel(&mut self, k: usize) {
        let Some(kp) = keeper(k) else { return };
        if !kp.intro.is_empty() {
            self.say(&format!("{}: {}", kp.name, kp.intro));
        }
        let team = match story::duel(k) {
            Some(d) => d.line_up(self),
            None => kp.team.to_vec(),
        };
        let team = self.rivals(&team);
        self.ev.push_back(Ev::Fight(Foe::Keeper(k), team));
    }

    fn interact(&mut self) {
        let (dx, dy) = delta(self.dir);
        let (x, y) = (self.x + dx, self.y + dy);
        // What the road needs comes before any scene: a skill still to learn, or a kin to lend.
        if self.offers(x, y) && self.field_skill(x, y) {
            return;
        }
        if story::poke(self, x, y) {
            return;
        }
        if self.puzzle.solid(x, y) {
            return self.poke(x, y);
        }
        if self.wood_meet(x, y) {
            return;
        }
        if let Some(s) = lessons::at(self.map, x, y, &self.lessons) {
            return self.lesson_meet(s);
        }
        if self.wheel_talk(x, y) {
            return;
        }
        if self.field_skill(x, y) {
            return;
        }
        let m = self.m();
        let tile = self.tile(self.map, x, y);
        // A thing that lies flat can be looked at too.
        let ent = self.here(self.map, x, y).filter(|e| self.present(e) || matches!(e, Ent::Thing(_)));
        // Talk across shop counters.
        let (x, y) = if ent.is_none() && tile == 'c' { (x + dx, y + dy) } else { (x, y) };
        let ent = ent.or_else(|| if tile == 'c' { self.here(self.map, x, y) } else { None });
        let Some(e) = ent else {
            match tile {
                'h' => {
                    self.say("The hearth is warm. You and your kin rest a while.");
                    self.ev.push_back(Ev::Heal);
                }
                'k' => self.say("Rows of well-loved books. One is titled 'Moths: A Defence'."),
                '~' => self.say("The water is cold and clear."),
                'L' => self.say("A lamp post. It hums a little when you stand close."),
                _ => self.ring(),
            }
            return;
        };
        if self.lesson_gift(e) {
            return;
        }
        // Someone from the old story with something new to say.
        if let (Some(s), Ent::Npc(..) | Ent::Later(..) | Ent::Sign(_)) =
            (story::line(self.map, m.raw(x, y), &self.flags), e)
        {
            return self.say(s);
        }
        match *e {
            Ent::Npc(_, _, talk) | Ent::Later(_, _, _, talk) => {
                let s = talk.iter().rev().find(|t| self.flags[t.0]).map_or("...", |t| t.1);
                self.say(s);
                if self.hears_gossip(x, y) {
                    if let Some(s) = self.gossip() {
                        self.say(&s);
                    }
                }
                self.folder();
            }
            Ent::Sign(s) => self.say(s),
            Ent::Fog(f) => self.say(if f == F_START {
                "The Hush lies thick on the road. You'd need a kin's light to get through."
            } else {
                match f {
                    f if keeper(f).is_some() => {
                        return self.say(&format!(
                            "A bank of fog hangs here, listening. It's waiting to hear that you've bested {}.",
                            keeper(f).map_or("someone", |k| k.name)
                        ))
                    }
                    F_BEACON => "A wall of cold fog. It won't part until the Moss Light burns again.",
                    82 => "A wall of cold fog. It won't part until the Kiln Light burns again.",
                    _ => "A wall of cold fog. It won't part until the Salt Light burns again.",
                }
            }),
            Ent::Item(i, it, n) => {
                self.ev.push_back(Ev::Flag(item_flag(i)));
                self.ev.push_back(Ev::Give(it, n));
            }
            Ent::Keeper(k, _) => {
                let Some(kp) = keeper(k) else { return };
                if self.rematch_ask(k) {
                } else if self.flags[k] {
                    self.say(&format!(
                        "{}: {}",
                        kp.name,
                        story::line(self.map, m.raw(x, y), &self.flags).unwrap_or(kp.after)
                    ))
                } else if let Some(s) = story::waits(k, &self.flags) {
                    self.say(&format!("{}: {s}", kp.name))
                } else if self.party.iter().any(|k| k.alive()) {
                    self.duel(k)
                }
            }
            Ent::Mist(_, s) => self.say(s),
            Ent::Actor(_, _, f) => f(self, (x, y)),
            Ent::Thing(t) => (t.act)(self, (x, y)),
            Ent::Beacon(n) => {
                self.say(if self.flags[F_BEACON + n] {
                    "The beacon burns steadily. Moths and small kin circle the glow."
                } else {
                    "The great brazier is cold and wet with fog."
                });
                self.say(puzzle::BEACON_STONES[n])
            }
            Ent::Host(_) => {
                self.say("Welcome to the hearth! Come in, sit down, get warm.");
                if let Some(s) = self.gossip() {
                    self.say(&s);
                }
                self.ev.push_back(Ev::Heal);
                if !self.lodge.is_empty() || self.party.len() > 1 {
                    self.ev
                        .push_back(Ev::Ask("Would you like to visit the kin lodge out back?".into(), vec![Ev::Lodge]));
                }
            }
            Ent::Shop(_) => {
                self.say("Lamp oil, honey, lanterns! What'll it be?");
                self.ev.push_back(Ev::Shop);
            }
            Ent::Starter(sp) => {
                let s = &SPECIES[sp as usize];
                self.ev.push_back(Ev::Ask(
                    format!(
                        "{}, {} kin. {}\nIt looks up at your lantern. Travel together?",
                        s.name,
                        a(s.ty.name()),
                        s.note
                    ),
                    vec![
                        Ev::Flag(F_START),
                        Ev::Join(sp, 5),
                        Ev::Say(
                            "The other two curl up by Nana's hearth, quite content.\n\
                            Nana Tallow: What a pair you make! Now, bouts. The dots by a kin's name are its Focus. \
                            Strong moves spend it, and every turn brings a little back. Brace to gather more.\n\
                            Go north through Fernway to Mossmere. Find Warden Brindle, and wake the Moss Light. I'll \
                            keep the fire in."
                                .into(),
                        ),
                    ],
                ));
            }
            Ent::Boss => {
                self.say("The great lamp is dark. The fog in the room breathes in...\n...and turns to look at you.");
                let team = self.rivals(&[(24, 24)]);
                self.ev.push_back(Ev::Fight(Foe::Boss, team));
            }
            Ent::Guardian(sp, l, f) => {
                if !self.party.iter().any(|k| k.alive()) {
                    return;
                }
                self.say(&format!("{} looks up. It doesn't seem afraid of you at all.", SPECIES[sp as usize].name));
                let mut k = Kin::wild(sp, l, &mut self.rng);
                for g in &mut k.gift {
                    *g = (*g).max(9);
                }
                k.hp = k.max_hp();
                self.ev.push_back(Ev::Fight(Foe::Rare(f), vec![k]));
            }
            Ent::Asker(q, ..) => {
                let (a, b) = self.progress(q);
                match self.quests[q].0 {
                    0 => self.ev.push_back(Ev::Ask(QUESTS[q].ask.into(), vec![Ev::Accept(q)])),
                    1 if a >= b => {
                        self.say(QUESTS[q].done);
                        self.ev.push_back(Ev::Reward(q));
                    }
                    1 => {
                        let s = format!("Any luck?\n{}.", self.goal_line(q));
                        self.say(&s)
                    }
                    _ => self.say("Hello again! I still tell everyone about the lamplighter who helped me."),
                }
            }
            Ent::Trial => {
                for k in &mut self.party {
                    k.heal_full();
                }
                let team = self.trial_team(1);
                self.say(&format!(
                    "I walk these stairs so you don't have to. Care for the Endless Trial? One round after another, \
                    as long as your light lasts.{}",
                    if self.trial > 0 {
                        format!("\nYour best is {} rounds.", self.trial)
                    } else {
                        String::new()
                    }
                ));
                self.ev.push_back(Ev::Ask(
                    "Your kin are rested and ready. Begin the trial?".into(),
                    vec![Ev::Fight(Foe::Trial(1), team)],
                ));
            }
            Ent::Pastime(n, _, _, talk) => {
                self.say(talk.iter().rev().find(|t| self.flags[t.0]).map_or("...", |t| t.1));
                if n == village::RECORDS {
                    let s = self.village.brag();
                    self.say(&s);
                    for (i, (done, charm, s)) in self.village.mastered().into_iter().enumerate() {
                        let f = village::F_KEEPSAKE + i;
                        if done && !self.flags[f] {
                            self.say(s);
                            self.ev.extend([Ev::Flag(f), Ev::Charm(charm)]);
                        }
                    }
                    return;
                }
                if n == village::RACE && !self.party.iter().any(|k| k.alive()) {
                    return self.say("Your kin are worn out, though. Come back when they've had a rest.");
                }
                if !self.flags[village::F_TOLD + n] {
                    self.say(village::TEACH[n]);
                    self.ev.push_back(Ev::Flag(village::F_TOLD + n));
                }
                self.ev.push_back(Ev::Ask(village::ASK[n].into(), vec![Ev::Play(n)]));
            }
            Ent::Stall(i, ..) => {
                if !self.flags[village::F_TOLD + village::MARKET] {
                    self.say(village::TEACH[village::MARKET]);
                    self.ev.push_back(Ev::Flag(village::F_TOLD + village::MARKET));
                }
                self.ev.push_back(Ev::Market(i));
            }
            Ent::Warp(..) | Ent::Piece(_) | Ent::If(..) | Ent::Nook(..) => {}
        }
    }

    fn event(&mut self, e: Ev, p: &Pad) {
        match e {
            Ev::Say(s) => self.open(&s, None),
            Ev::Ask(s, v) => self.open(&s, Some(v)),
            Ev::Emote(x, y, t) => {
                if t < 36 {
                    self.ev.push_front(Ev::Emote(x, y, t + 1))
                }
            }
            Ev::Fight(f, k) => {
                self.synth.sfx(Sfx::Alert);
                self.fade_to(Go::Fight(f, k))
            }
            Ev::Flag(f) => self.flags[f] = true,
            Ev::Give(it, n) => {
                self.bag[it] = (self.bag[it] + n).min(99);
                self.synth.sfx(Sfx::Level);
                self.open(
                    &if n == 1 {
                        format!("You found {}!", a(ITEMS[it].name))
                    } else {
                        format!("You found {n} {}s!", ITEMS[it].name)
                    },
                    None,
                );
            }
            Ev::Pay(n) => {
                self.coins += n;
                self.synth.sfx(Sfx::Coin);
                self.open(&format!("You received {n} coins."), None);
            }
            Ev::Join(sp, l) => {
                let k = newcomer(sp, l, &mut self.rng);
                (self.seen[sp as usize], self.friend[sp as usize]) = (true, true);
                self.synth.sfx(Sfx::Catch);
                if self.party.is_empty() && self.lodge.is_empty() && matches!(sp, 0 | 2 | 4) {
                    self.story.first = Some(sp);
                }
                let n = k.name();
                let lodge = self.party.len() >= 6;
                if lodge {
                    self.lodge.push(k)
                } else {
                    self.party.push(k)
                }
                self.ev.push_front(Ev::Name((lodge, if lodge { self.lodge.len() } else { self.party.len() } - 1)));
                self.open(&format!("{n} joined you!"), None);
                self.autosave();
            }
            Ev::Heal => {
                for k in &mut self.party {
                    k.heal_full();
                }
                self.home = (self.map, self.x, self.y);
                self.synth.sfx(Sfx::Heal);
                if !self.party.is_empty() {
                    self.open("Everyone is rested and glowing.", None);
                    self.autosave();
                }
            }
            Ev::Light(n, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Beacon);
                }
                if t == 60 && n < 3 {
                    self.flags[F_BEACON + n] = true;
                }
                if t < 130 {
                    self.ev.push_front(Ev::Light(n, t + 1));
                } else if n < 3 {
                    self.open(
                        &format!(
                            "The {} Light burns again! Colour floods back, and somewhere nearby the fog lets go.",
                            ["Moss", "Kiln", "Salt"][n]
                        ),
                        None,
                    );
                    if F_BEACON + n == flame::F_ABLE {
                        self.ev.push_front(Ev::Say(flame::ABLE.into()));
                    }
                    self.autosave();
                }
            }
            Ev::Shop => self.menu.push(Menu::Shop(0)),
            Ev::Lodge => self.menu.push(Menu::Lodge(0, 0)),
            Ev::Accept(q) => {
                self.quests[q] = (1, 0);
                self.synth.sfx(Sfx::Level);
                self.open(&format!("Favour noted: {}.", QUESTS[q].name), None);
                self.autosave();
            }
            Ev::Reward(q) => {
                self.quests[q].0 = 2;
                if let Goal::Bring(m, n) = QUESTS[q].goal {
                    self.mats[m] = (self.mats[m] - n).max(0);
                }
                self.ev.push_front(Ev::Pay(QUESTS[q].coins));
                self.ev.push_front(match QUESTS[q].prize {
                    Prize::Item(i, n) => Ev::Give(i, n),
                    Prize::Charm(c) => Ev::Charm(c),
                });
                self.autosave();
            }
            Ev::Charm(c) => {
                self.charms[c as usize] = (self.charms[c as usize] + 1).min(99);
                self.synth.sfx(Sfx::Level);
                self.open(
                    &format!(
                        "You received {}! {}\nGive it to a kin from the Kin menu.",
                        a(CHARMS[c as usize].name),
                        CHARMS[c as usize].desc
                    ),
                    None,
                );
            }
            Ev::Evolve(i, t, to, stone) => {
                if i >= self.party.len() {
                    return;
                }
                if !stone && (30..150).contains(&t) && p.hit(Pad::B) {
                    self.synth.sfx(Sfx::Back);
                    return self.open(
                        &format!(
                            "{} settled back down. It can always try again after its next level.",
                            self.party[i].name()
                        ),
                        None,
                    );
                }
                if t == 0 {
                    self.synth.sfx(Sfx::Flicker);
                }
                if t == 150 {
                    let k = &mut self.party[i];
                    {
                        let (old, hp) = (k.name(), k.max_hp());
                        let knew = k.known();
                        k.sp = to;
                        k.keep(&knew);
                        k.hp += k.max_hp() - hp;
                        let new = k.species().name;
                        (self.seen[to as usize], self.friend[to as usize]) = (true, true);
                        self.synth.sfx(Sfx::Catch);
                        self.toast = (0, format!("{old} blazed up into {new}!"));
                        for (q, s) in QUESTS.iter().zip(&mut self.quests) {
                            if matches!(q.goal, Goal::Blaze(_)) && s.0 == 1 {
                                s.1 += 1;
                            }
                        }
                    }
                }
                if t > 200 && (p.hit(Pad::A) || t > 420) {
                    self.autosave();
                    return;
                }
                self.ev.push_front(Ev::Evolve(i, t + 1, to, stone));
            }
            Ev::Puzzle(a) => self.puzzle_act(a),
            Ev::Skill(a) => self.skill_act(a, p.hit(Pad::A | Pad::B)),
            Ev::Wheels(a) => self.wheels_act(a),
            Ev::Ending => self.fade_to(Go::Ending),
            Ev::Wait(n) => {
                if n > 1 {
                    self.ev.push_front(Ev::Wait(n - 1))
                }
            }
            Ev::Go(m, x, y, d) => self.fade_to(Go::Warp(m, x, y, d)),
            Ev::Do(f) => f(self),
            Ev::Show(s) => self.fade_to(Go::Show(s)),
            Ev::Play(n) => self.fade_to(Go::Play(n)),
            Ev::Wood(a) => self.wood_event(a),
            Ev::Market(i) => self.menu.push(Menu::Market(i, 0)),
            Ev::Lesson(i) => self.lesson_get(i),
            Ev::Tutor(i) => self.menu.push(Menu::Lesson(lessons::Page::Tutor(i, 0))),
            Ev::Flame => self.menu.push(Menu::Flame(Reading::choose())),
            Ev::Name(w) => {
                if let Some(k) = self.whose(w) {
                    let n = Naming::new(w, k, true, self.reads_flames());
                    self.menu.push(Menu::Name(n));
                }
            }
        }
    }

    // ------------------------------------------------------------ menus
    /// A page, a list or a question is open.
    #[cfg(test)]
    pub(crate) fn asked(&self) -> bool {
        !self.menu.is_empty()
    }
    pub(crate) fn name_screen(&self) -> Option<&Naming> {
        if let Some(Menu::Name(n)) = self.menu.last() {
            Some(n)
        } else {
            None
        }
    }

    fn menus(&mut self, p: &Pad) {
        // Something agreed to on a page, such as a flight, closes it.
        if let Some(Ev::Skill(_) | Ev::Go(..) | Ev::Do(_)) = self.ev.front() {
            return self.menu.clear();
        }
        let n_party = self.party.len();
        let Some(mut top) = self.menu.pop() else { return };
        let mv = |cur: &mut usize, n: usize| -> bool {
            if n == 0 {
                return false;
            }
            let o = *cur;
            if p.hit(Pad::DOWN) {
                *cur = (*cur + 1) % n
            }
            if p.hit(Pad::UP) {
                *cur = (*cur + n - 1) % n
            }
            o != *cur
        };
        let (a, b) = (p.hit(Pad::A), p.hit(Pad::B));
        let mut moved = false;
        let mut push = None;
        let mut keep = !b;
        match &mut top {
            Menu::Main(c) => {
                moved = mv(c, MAIN.len());
                if p.hit(Pad::START) {
                    keep = false;
                }
                let shut = if a { story::bars(self, MAIN[*c]) } else { None };
                if let Some(s) = shut {
                    self.toast = (150, s.into());
                    self.synth.sfx(Sfx::Bump);
                    keep = false;
                } else if a {
                    match *c {
                        0 if n_party > 0 => push = Some(Menu::Party(0, None)),
                        0 => {}
                        1 => push = Some(Menu::Bag(0)),
                        2 => push = Some(Menu::Craft(0)),
                        3 => push = Some(Menu::Lesson(lessons::Page::Book(0, None))),
                        4 => push = Some(Menu::Quests(0)),
                        5 => push = Some(Menu::Journal(0)),
                        6 => {
                            self.chart.open(self.map);
                            push = Some(Menu::Map);
                        }
                        7 => {
                            self.host.asked = true;
                            self.autosave();
                            keep = false;
                        }
                        8 => push = Some(Menu::Options(0)),
                        _ => keep = false,
                    }
                }
            }
            Menu::Party(c, item) => {
                moved = mv(c, n_party);
                if a {
                    match *item {
                        None => push = Some(Menu::PartyAct(*c, 0)),
                        Some(it) => {
                            let form = self.party[*c].species().alt.iter().find(|a| a.0 == it).map(|a| a.1);
                            if let (true, true, Some(to)) = (self.bag[it] > 0, self.party[*c].alive(), form) {
                                self.bag[it] -= 1;
                                story::used(self, it);
                                self.menu.clear();
                                self.ev.push_front(Ev::Evolve(*c, 0, to, true));
                                return;
                            } else if self.bag[it] > 0 && self.party[*c].can_use(it) {
                                self.bag[it] -= 1;
                                self.party[*c].apply(it);
                                story::used(self, it);
                                self.synth.sfx(Sfx::Heal);
                                if self.bag[it] == 0 || story::bars(self, "Bag").is_some() {
                                    keep = false;
                                }
                            } else {
                                self.synth.sfx(Sfx::Bump);
                            }
                        }
                    }
                }
            }
            Menu::PartyAct(i, c) => {
                moved = mv(c, acts(self.has_brush()).len());
                if a {
                    keep = false;
                    match *c {
                        0 => push = Some(Menu::Info(*i, 0)),
                        1 => push = Some(Menu::Train(*i, 0)),
                        2 => push = Some(Menu::Charm(*i, 0)),
                        3 => push = Some(Menu::Lesson(lessons::Page::Book(0, Some(*i)))),
                        4 => {
                            push =
                                Some(Menu::Name(Naming::new((false, *i), &self.party[*i], false, self.reads_flames())))
                        }
                        5 => {
                            let k = self.party.remove(*i);
                            self.party.insert(0, k);
                        }
                        6 => self.gild(*i),
                        _ => {}
                    }
                }
            }
            Menu::Info(i, c) => {
                let n = self.party[*i].moves.len();
                moved = mv(c, n + 5);
                if p.hit(Pad::RIGHT) {
                    *i = (*i + 1) % n_party;
                    *c = 0;
                    moved = true;
                }
                if p.hit(Pad::LEFT) {
                    *i = (*i + n_party - 1) % n_party;
                    *c = 0;
                    moved = true;
                }
                if a {
                    if *c < n {
                        push = Some(Menu::Teach(*i, *c, 0))
                    } else if *c == n + 1 {
                        push = Some(Menu::Charm(*i, 0))
                    } else if *c == n + 4 {
                        push = Some(Menu::Name(Naming::new((false, *i), &self.party[*i], false, self.reads_flames())))
                    } else if *c == n + 2 {
                        if self.party[*i].read || self.reads_flames() {
                            push = self.read_flame((false, *i)).map(Menu::Flame);
                        } else {
                            self.synth.sfx(Sfx::Bump);
                        }
                    }
                }
            }
            Menu::Train(i, c) => {
                moved = mv(c, 4);
                let k = &mut self.party[*i];
                let old = (k.train[*c], k.max_hp());
                if p.hit(Pad::RIGHT) && k.points_left() > 0 && k.train[*c] < 20 {
                    k.train[*c] += 1;
                }
                if p.hit(Pad::LEFT) && k.train[*c] > 0 {
                    k.train[*c] -= 1;
                }
                if k.alive() {
                    k.hp = (k.hp + k.max_hp() - old.1).clamp(1, k.max_hp());
                }
                if k.train[*c] != old.0 {
                    self.synth.sfx(Sfx::Coin);
                } else if p.hit(Pad::LEFT | Pad::RIGHT) {
                    self.synth.sfx(Sfx::Bump);
                }
            }
            Menu::Charm(i, c) => {
                let own: Vec<usize> = (0..N_CHARMS).filter(|&j| j == 0 || self.charms[j] > 0).collect();
                moved = mv(c, own.len());
                if a {
                    let (new, old) = (own[*c], self.party[*i].charm as usize);
                    if old > 0 {
                        self.charms[old] += 1;
                    }
                    if new > 0 {
                        self.charms[new] -= 1;
                    }
                    self.party[*i].charm = new as u8;
                    keep = false;
                }
            }
            Menu::Craft(c) => {
                moved = mv(c, RECIPES.len() + N_CHARMS - 1);
                if a {
                    let need = recipe(*c).2;
                    let room = if *c < RECIPES.len() {
                        self.bag[RECIPES[*c].0] + RECIPES[*c].1 <= 99
                    } else {
                        self.charms[*c - RECIPES.len() + 1] < 99
                    };
                    if room && (0..4).all(|m| self.mats[m] >= need[m]) {
                        for m in 0..4 {
                            self.mats[m] -= need[m];
                        }
                        let more = story::spare(self);
                        if *c < RECIPES.len() {
                            let b = &mut self.bag[RECIPES[*c].0];
                            *b = (*b + RECIPES[*c].1 + more).min(99);
                        } else {
                            let h = &mut self.charms[*c - RECIPES.len() + 1];
                            *h = (*h + 1 + more).min(99);
                        }
                        self.synth.sfx(Sfx::Level);
                    } else {
                        self.synth.sfx(Sfx::Bump);
                    }
                }
            }
            Menu::Quests(c) => moved = mv(c, self.quests.iter().filter(|q| q.0 > 0).count()),
            Menu::Teach(i, slot, c) => {
                let known = self.party[*i].known();
                moved = mv(c, known.len());
                if a && !known.is_empty() {
                    let m = known[*c];
                    let ms = &mut self.party[*i].moves;
                    if let Some(j) = ms.iter().position(|&x| x == m) {
                        ms.swap(*slot, j);
                    } else {
                        ms[*slot] = m;
                    }
                    keep = false;
                }
            }
            Menu::Bag(c) => {
                moved = mv(c, ITEMS.len());
                if a {
                    if self.bag[*c] > 0
                        && story::bars(self, MAIN[1]).is_none()
                        && *c != LANTERN
                        && *c != BRIGHT
                        && n_party > 0
                    {
                        push = Some(Menu::Party(0, Some(*c)))
                    } else {
                        self.synth.sfx(Sfx::Bump)
                    }
                }
            }
            Menu::Journal(c) => {
                let n = self.kinds().len();
                moved = mv(c, n);
                if p.hit(Pad::RIGHT) {
                    *c = (*c + 13).min(n - 1);
                    moved = true;
                }
                if p.hit(Pad::LEFT) {
                    *c = c.saturating_sub(13);
                    moved = true;
                }
                if a {
                    push = Some(Menu::Leaf(leaf::first(self)));
                }
            }
            // The gold leaf is the first of the pages at the back, and the pages turn round to it again.
            Menu::Page(n) => match self.turned(p) {
                0 => {
                    if keep {
                        (story::pages()[*n].keys)(self, p);
                    }
                }
                by => {
                    let open = self.open_pages();
                    let at = open.iter().position(|i| i == n).map_or(0, |i| i as i32) + by;
                    keep = false;
                    push = Some(
                        usize::try_from(at)
                            .ok()
                            .and_then(|i| open.get(i))
                            .map_or_else(|| Menu::Leaf(leaf::first(self)), |i| Menu::Page(*i)),
                    );
                }
            },
            Menu::Map => {
                let v = self.chart_view();
                moved = self.chart.steer(p, &v);
                self.chart.tick();
                if a {
                    self.fly_to(worldmap::PLACES[self.chart.cur].map);
                }
            }
            Menu::Options(c) => {
                let rows = 6 + !self.host.controls.is_empty() as usize;
                moved = mv(c, rows);
                let d = p.hit(Pad::RIGHT) as i32 - p.hit(Pad::LEFT) as i32;
                let adj = |v: f32| ((v * 10.0).round() + d as f32).clamp(0.0, 10.0) / 10.0;
                match *c {
                    0 => self.synth.music_vol = adj(self.synth.music_vol),
                    1 => self.synth.sfx_vol = adj(self.synth.sfx_vol),
                    2 => {
                        if d != 0 || a {
                            self.fast_text = !self.fast_text
                        }
                    }
                    3 => self.level = (self.level as i32 + d + if a { 1 } else { 0 }).rem_euclid(3) as u8,
                    4 => {
                        if d != 0 || a {
                            self.wheels.always = !self.wheels.always
                        }
                    }
                    5 if rows == 7 => {
                        if a {
                            push = Some(Menu::Controls)
                        }
                    }
                    _ => {
                        if a {
                            self.menu.clear();
                            self.fade_to(Go::Title);
                            return;
                        }
                    }
                }
                if d != 0 {
                    self.synth.sfx(Sfx::Blip);
                }
            }
            Menu::Controls => keep = !p.hit(!0),
            Menu::Shop(c) => {
                let stock = self.stock();
                moved = mv(c, stock.len());
                if a {
                    let i = stock[*c];
                    if i >= N_ITEMS {
                        self.lesson_buy(i - N_ITEMS);
                        *c = (*c).min(self.stock().len() - 1);
                    } else if self.coins >= ITEMS[i].price && self.bag[i] < 99 {
                        self.coins -= ITEMS[i].price;
                        self.bag[i] += 1;
                        self.synth.sfx(Sfx::Coin);
                    } else {
                        self.synth.sfx(Sfx::Bump);
                    }
                }
            }
            Menu::Market(stall, c) => {
                let tier = Village::tier(&self.flags);
                let goods = self.village.goods(*stall, tier);
                moved = mv(c, goods.len());
                if a {
                    let l = goods[*c];
                    let room = match l.good {
                        Good::Item(i) => self.bag[i] < 99,
                        Good::Mat(m, n) => self.mats[m] + n <= 999,
                        Good::Charm(i) => self.charms[i as usize] < 99,
                    };
                    if l.left > 0 && room && self.coins >= l.price {
                        self.coins -= l.price;
                        match l.good {
                            Good::Item(i) => self.bag[i] += 1,
                            Good::Mat(m, n) => self.mats[m] += n,
                            Good::Charm(i) => self.charms[i as usize] += 1,
                        }
                        self.village.bought(*stall, tier, *c);
                        self.synth.sfx(Sfx::Coin);
                        self.autosave();
                    } else {
                        self.synth.sfx(Sfx::Bump);
                    }
                }
            }
            Menu::Lesson(page) => {
                let t = self.lesson_page(page, p);
                (moved, keep, push) = (t.moved, !t.close, t.push.map(Menu::Lesson));
            }
            Menu::Name(n) => {
                keep = !self.naming(n, p);
                if std::mem::take(&mut n.look) {
                    push = self.read_flame(n.who).map(Menu::Flame);
                }
            }
            Menu::Flame(r) => keep = !self.reading(r, p),
            Menu::Leaf(_) if self.turned(p) != 0 && !self.open_pages().is_empty() => {
                let open = self.open_pages();
                keep = false;
                push = Some(Menu::Page(open[if self.turned(p) > 0 { 0 } else { open.len() - 1 }]));
            }
            Menu::Leaf(c) => {
                let (m, done) = self.leaf_page(c, p);
                moved = m;
                if done {
                    return self.menu.clear();
                }
            }
            Menu::Lodge(col, c) => {
                if (p.hit(Pad::LEFT) || p.hit(Pad::RIGHT)) && (*col == 1 || !self.lodge.is_empty()) {
                    *col = 1 - *col;
                    *c = 0;
                    moved = true;
                }
                moved |= mv(c, if *col == 0 { n_party } else { self.lodge.len() });
                if a {
                    let others = self.party.iter().enumerate().any(|(i, k)| i != *c && k.alive());
                    if *col == 0 && n_party > 1 && others {
                        let k = self.party.remove(*c);
                        self.lodge.push(k);
                        self.synth.sfx(Sfx::Ok);
                    } else if *col == 1 && n_party < 6 && *c < self.lodge.len() {
                        let k = self.lodge.remove(*c);
                        self.party.push(k);
                        self.synth.sfx(Sfx::Ok);
                    } else {
                        self.synth.sfx(Sfx::Bump);
                    }
                    let n = if *col == 0 { self.party.len() } else { self.lodge.len() };
                    if n == 0 {
                        *col = 0;
                    }
                    *c = (*c).min(n.max(1) - 1);
                }
            }
        }
        if moved {
            self.synth.sfx(Sfx::Blip);
        }
        if !keep {
            self.synth.sfx(Sfx::Back);
        }
        if keep {
            self.menu.push(top);
        }
        if let Some(m) = push {
            self.synth.sfx(Sfx::Ok);
            self.menu.push(m);
        }
    }

    // ------------------------------------------------------------ drawing
    fn draw(&mut self) {
        if !self.drawing {
            return;
        }
        let t = self.ticks;
        match std::mem::replace(&mut self.mode, Mode::World) {
            Mode::Title(c) => {
                self.draw_title(c);
                self.mode = Mode::Title(c);
            }
            Mode::Ending(e) => {
                self.draw_ending(e);
                self.mode = Mode::Ending(e);
            }
            Mode::Show(s, e) => {
                (s.draw)(self, e);
                self.mode = Mode::Show(s, e);
            }
            Mode::Play(a) => {
                let i = self.person(look::HERO);
                a.draw(&mut self.cv, &self.village, &self.people[i].1[2][0], t);
                self.mode = Mode::Play(a);
            }
            Mode::Wood(a) => {
                let i = self.person(look::HERO);
                candlewood::art::draw(&mut self.cv, &a, &self.wood, &self.people[i].1, t);
                self.mode = Mode::Wood(a);
            }
            Mode::Battle(a) => {
                a.draw(&mut self.cv, &self.bag, t);
                self.mode = Mode::Battle(a);
            }
            Mode::World => {
                self.draw_world();
                self.draw_menus();
                self.draw_dialog();
            }
        }
        if let Some((f, _)) = self.fade {
            self.cv.fade(0x120d24, 1.0 - (f - 16).abs() as f32 / 16.0);
        }
    }

    /// Hands the screen to something that also wants to read the game.
    fn lend(&mut self, f: impl FnOnce(&Game, &mut Canvas)) {
        let blank = Canvas { px: vec![], org: (0, 0) };
        let mut cv = std::mem::replace(&mut self.cv, blank);
        f(self, &mut cv);
        self.cv = cv;
    }

    /// Which conditional things are there, for the parts of the ground that change with them.
    fn changes(&self) -> u64 {
        self.m().ents.iter().fold(1, |h: u64, e| {
            if let Ent::If(w, ..) = &e.2 {
                h << 1 ^ h >> 60 ^ w.holds(&self.flags) as u64
            } else {
                h
            }
        })
    }

    /// Journal rows. A legend of the new story has none until the player has seen it.
    fn kinds(&self) -> Vec<usize> {
        (0..SPECIES.len()).filter(|&i| i < N_COMMON || self.seen[i]).collect()
    }

    /// One page on, one back, or neither.
    fn turned(&self, p: &Pad) -> i32 {
        p.hit(Pad::RIGHT) as i32 - p.hit(Pad::LEFT) as i32
    }

    fn open_pages(&self) -> Vec<usize> {
        story::pages().iter().enumerate().filter(|p| (p.1.open)(self)).map(|p| p.0).collect()
    }

    /// The standing figure of someone, ready to blit at a tile's (-4, -9): front, back and side by three steps.
    pub fn figure(&mut self, l: Look) -> [[Sprite; 3]; 3] {
        let i = self.person(l);
        self.people[i].1.clone()
    }
    pub(crate) fn person(&mut self, l: Look) -> usize {
        if let Some(i) = self.people.iter().position(|p| p.0 == l) {
            return i;
        }
        self.people.push((l, tiles::person(l, l == look::HERO)));
        self.people.len() - 1
    }

    fn draw_world(&mut self) {
        let m = self.m();
        let key = (self.map, self.changes());
        if self.ground_map != key {
            self.ground = tiles::ground(m, &self.flags);
            self.ground_map = key;
            (self.props.grass, self.props.reeds) = (tiles::tuft(false, m.biome), tiles::tuft(true, m.biome));
        }
        let t = self.ticks as i32;
        let lerp = |a: (i32, i32), b: (i32, i32), k: i32| {
            (a.0 * P + (b.0 - a.0) * P * k / 48, a.1 * P + (b.1 - a.1) * P * k / 48)
        };
        let k = if self.prog > 0 { self.prog } else { 48 };
        let (px, py) = lerp(self.from, (self.x, self.y), k);
        let cam = |p: i32, span: i32, view: i32| {
            if span <= view {
                (span - view) / 2
            } else {
                (p - view / 2 + P / 2).clamp(0, span - view)
            }
        };
        let ahead = self.wheels.lead;
        let (cx, cy) = (cam(px + ahead.0 as i32, m.w() * P, PW), cam(py + ahead.1 as i32, m.h() * P, PH));
        self.cv.clear(if matches!(m.biome, Biome::Indoor | Biome::Tower | Biome::Cave) {
            0x1a1430
        } else {
            0x3f7a55
        });
        self.cv.org = (-cx, -cy);
        self.cv.blit(&self.ground[(t / 32 % 2) as usize], 0, 0, false);
        self.puzzle.draw_floor(&mut self.cv);
        self.draw_stones();
        self.draw_gathering((cx, cy), t);
        self.lend(|g, c| story::floor(g, c, t));

        enum D {
            Tree(usize),
            Lamp,
            Sign,
            Item,
            Beacon(bool),
            Crystal,
            Person(Look, u8, i32, bool),
            Kin(u16, u8, i32, bool),
            Fog,
            Boss,
            Great(u16),
            Mark(bool),
            Stall(usize, Look),
            Bunting(i32),
            Puzzle(puzzle::art::Thing),
            Thing(&'static Thing, (i32, i32)),
            Lesson(usize),
            Nook(skills::Thing, i32),
            Afloat,
            Relit,
            Rider,
            Bicycle,
        }
        let mut list: Vec<(i32, i32, i32, D)> = vec![]; // depth, x, y in real pixels
        for ty in (cy / P - 2)..=(cy + PH) / P + 2 {
            for tx in (cx / P - 2)..=(cx + PW) / P + 2 {
                let (x, y) = (tx * P, ty * P);
                match self.tile(self.map, tx, ty) {
                    'T' => list.push((
                        y,
                        x,
                        y,
                        D::Tree(crate::world::houses::region(m.biome).trees[(tiles::hash(tx, ty) % 4 == 0) as usize]),
                    )),
                    'L' => list.push((y, x, y, D::Lamp)),
                    '^' => list.push((y, x, y, D::Crystal)),
                    _ => {}
                }
                let Some(e) = self.here(self.map, tx, ty) else { continue };
                if let Ent::Thing(t) = e {
                    list.push((if t.solid { y } else { i32::MIN }, x, y, D::Thing(t, (tx, ty))));
                    continue;
                }
                if !self.present(e) {
                    continue;
                }
                if self.beckons(tx, ty) {
                    list.push((y + 1, x, y, D::Mark(false)));
                }
                let d = match *e {
                    Ent::Actor(l, d, _) => D::Person(l, d, 0, false),
                    Ent::Mist(..) => D::Fog,
                    Ent::Npc(l, d, _) | Ent::Pastime(_, l, d, _) | Ent::Later(_, l, d, _) => D::Person(l, d, 0, false),
                    Ent::Stall(i, l, _) if m.raw(tx - 1, ty) != m.raw(tx, ty) => D::Stall(i, l),
                    Ent::Host(l) | Ent::Shop(l) => D::Person(l, DOWN, 0, false),
                    Ent::Keeper(k, d) => {
                        if self.relit(k) {
                            list.push((y + 1, x, y, D::Relit));
                        }
                        D::Person(keeper(k).map_or(look::HERO, |k| k.look), d, 0, false)
                    }
                    Ent::Item(..) | Ent::Nook(_, skills::Thing::Find(_)) => D::Item,
                    Ent::Nook(_, t) => D::Nook(t, tiles::hash(tx, ty) as i32 & 63),
                    Ent::Sign(_) if self.tile(self.map, tx, ty) != 'r' => D::Sign,
                    Ent::Beacon(n) => D::Beacon(self.flags[F_BEACON + n]),
                    Ent::Starter(s) => D::Kin(s, DOWN, (t / 18 + tx) % 2, false),
                    Ent::Guardian(s, ..) => D::Great(s),
                    Ent::Trial => D::Person(look::INDIGO, DOWN, 0, false),
                    Ent::Asker(q, l, d) => {
                        let (a, b) = self.progress(q);
                        if self.quests[q].0 == 0 || (self.quests[q].0 == 1 && a >= b) {
                            list.push((y + 1, x, y, D::Mark(self.quests[q].0 == 1)));
                        }
                        D::Person(l, d, 0, false)
                    }
                    Ent::Fog(_) => D::Fog,
                    Ent::Boss if m.raw(tx - 1, ty) != '3' && m.raw(tx, ty + 1) == '3' => D::Boss,
                    _ => continue,
                };
                // Townsfolk turn to face you while you talk to them.
                let d = match d {
                    D::Person(l, _, a, b)
                        if self.dlg.is_some() && {
                            let (dx, dy) = delta(self.dir);
                            (self.x + dx, self.y + dy) == (tx, ty)
                        } =>
                    {
                        D::Person(l, self.dir ^ 1, a, b)
                    }
                    D::Person(l, d, a, b) if !matches!(e, Ent::Keeper(..)) => {
                        D::Person(l, self.heed(tx, ty).unwrap_or(d), a, b)
                    }
                    d => d,
                };
                list.push((y, x, y, d));
            }
        }
        for &(at, bx, by, n, f) in village::BUNTING {
            if at == self.map && self.flags[f] {
                list.push((by * P, bx * P, by * P, D::Bunting(n)));
            }
        }
        for (x, y, s) in lessons::standing(self.map, &self.lessons) {
            let facing = {
                let (dx, dy) = delta(self.dir);
                (self.x + dx, self.y + dy) == (x, y)
            };
            list.push((
                y * P,
                x * P,
                y * P,
                match s {
                    lessons::Spot::Scroll(i) => D::Lesson(i),
                    lessons::Spot::Tutor(i) => {
                        let t = &lessons::TUTORS[i];
                        D::Person(t.look, if facing && self.dlg.is_some() { self.dir ^ 1 } else { t.dir }, 0, false)
                    }
                },
            ));
        }
        for (x, y, s) in bicycle::standing(self.map, &self.flags) {
            let facing = {
                let (dx, dy) = delta(self.dir);
                (self.x + dx, self.y + dy) == (x, y)
            };
            let bicycle::Spot::Who(i) = s else {
                list.push((y * P, x * P, y * P, D::Bicycle));
                continue;
            };
            if self.wants_word(i) {
                list.push((y * P + 1, x * P, y * P, D::Mark(false)));
            }
            let f = &bicycle::FOLK[i];
            list.push((
                y * P,
                x * P,
                y * P,
                D::Person(
                    f.look,
                    if facing && self.dlg.is_some() {
                        self.dir ^ 1
                    } else {
                        self.heed(x, y).unwrap_or(f.dir)
                    },
                    0,
                    false,
                ),
            ));
        }
        list.extend(self.puzzle.standing(k).into_iter().map(|(depth, x, y, a)| (depth, x, y, D::Puzzle(a))));
        let stride = if self.prog > 0 && self.prog < 34 { 1 + self.step % 2 } else { 0 };
        if let Some(l) = self.party.first() {
            if ((self.tail.0, self.tail.1) != (self.x, self.y) || self.prog > 0)
                && !self.afloat()
                && !self.cycling()
                && self.tile(self.map, self.tail.0, self.tail.1) != '~'
            {
                let (fx, fy) = lerp(self.tail_from, (self.tail.0, self.tail.1), k);
                if (fx, fy) != (px, py) {
                    list.push((
                        fy - 1,
                        fx,
                        fy,
                        D::Kin(l.sp, self.tail.2, if self.prog > 0 { self.prog / 12 % 2 } else { t / 24 % 2 }, l.gild),
                    ));
                }
            }
        }
        list.push((
            py,
            px,
            py,
            if self.riding() {
                D::Afloat
            } else if self.cycling() {
                D::Rider
            } else {
                D::Person(look::HERO, self.dir, stride, true)
            },
        ));
        list.sort_by_key(|e| e.0);
        let lit = self.flags[m.lit_by];
        for (depth, x, y, d) in list {
            // Everything below is laid out relative to the tile's corner.
            self.cv.org = (x - cx, y - cy);
            let wave = x / RES;
            let (x, y) = (0, 0);
            match d {
                D::Tree(v) => {
                    self.cv.ellipse(x + 8, y + 14, 11, 4, INK, 0.25);
                    if depth > py {
                        self.cv.blit_thin(&self.props.tree[v], x - 12, y - 30, (px - cx + 16, py - cy + 6))
                    } else {
                        self.cv.blit(&self.props.tree[v], x - 12, y - 30, false)
                    }
                }
                D::Lamp => {
                    let on = lit || self.map == WICK;
                    self.cv.blit(&self.props.lamp[on as usize], x - 6, y - 13, false);
                    if on {
                        self.cv.ellipse(x + 8, y - 5, 11, 11, 0xffe08a, 0.22);
                    }
                }
                D::Crystal => self.cv.blit(&self.props.crystal, x - 3, y - 6, false),
                D::Sign => self.cv.blit(&self.props.sign, x - 2, y - 5, false),
                D::Item => {
                    self.cv.ellipse(x + 8, y + 13, 6, 2, INK, 0.25);
                    self.cv.blit(&self.props.item, x, y - ((t / 20) % 2), false);
                }
                D::Beacon(on) => {
                    let s = if on { 1 + (t / 10 % 2) as usize } else { 0 };
                    self.cv.blit(&self.props.beacon[s], x - 12, y - 25, false);
                    if on {
                        self.cv.ellipse(x + 8, y - 10, 30, 28, 0xffc860, 0.18);
                    }
                }
                D::Person(l, d, st, hero) => {
                    let i = self.person(l);
                    self.cv.ellipse(x + 8, y + 13, 6, 2, INK, 0.28);
                    let row = [0, 1, 2, 2][d as usize];
                    self.cv.blit(&self.people[i].1[row][st as usize], x - 4, y - 9, d == LEFT);
                    if hero {
                        let (lx, ly) = [(14, 6), (-1, 6), (0, 7), (12, 7)][d as usize];
                        self.cv.ellipse(x + lx + 1, y + ly + 2, 6, 6, 0xffe08a, 0.25);
                        let (gx, gy) = ((x + lx) * RES - 1, (y + ly) * RES);
                        self.cv.rounded(gx - 1, gy - 1, 10, 12, 3, INK);
                        self.cv.fine(gx + 1, gy - 4, 6, 3, INK);
                        self.cv.fine(gx + 1, gy + 1, 6, 8, 0xffc14d);
                        self.cv.fine(gx + 2, gy + 2, 4, 6, 0xfff6c0);
                        let under = self.tile(self.map, self.x, self.y);
                        if wild_tile(under) && self.prog == 0 {
                            let s = if under == 'n' { &self.props.reeds } else { &self.props.grass };
                            if under != 'u' {
                                let low = Sprite { w: P, h: 12, px: s.px[(P * 20) as usize..].to_vec() };
                                self.cv.blit(&low, x, y + 10, false);
                            }
                        }
                    }
                }
                D::Stall(i, l) => {
                    let p = self.person(l);
                    village::stall(&mut self.cv, &self.people[p].1[1][0], i, t);
                }
                D::Bunting(n) => village::bunting(&mut self.cv, n, t),
                D::Lesson(i) => lessons::draw_scroll(&mut self.cv, i, t),
                D::Puzzle(a) => self.puzzle.draw(&mut self.cv, a, k, t),
                D::Thing(a, at) => self.lend(|g, c| (a.draw)(g, c, at, t)),
                D::Nook(a, n) => crate::features::skills::art::snag(&mut self.cv, a, m.biome, t + n),
                D::Afloat => self.draw_afloat(t),
                D::Relit => rekindle::draw_mark(&mut self.cv, t),
                D::Rider => self.draw_rider(t),
                D::Bicycle => crate::features::bicycle::art::parked(&mut self.cv),
                D::Great(sp) => {
                    let bob = (t / 28) % 2;
                    self.cv.ellipse(x + 8, y + 13, 26, 9, 0xffe9a0, 0.16 + 0.05 * (t as f32 * 0.06).sin());
                    self.cv.ellipse(x + 8, y + 13, 16, 4, INK, 0.35);
                    self.cv.blit(&kin::art::sprite(sp as usize, 46), x - 15, y - 31 - bob, false);
                }
                D::Mark(ready) => {
                    let y = y - 25 - (t / 16) % 2;
                    let (gx, gy, c) = ((x + 2) * RES, y * RES, if ready { 0xffd86a } else { CREAM });
                    self.cv.rounded(gx - 2, gy - 2, 28, 28, 9, INK);
                    for i in 0..6 {
                        self.cv.fine(gx + 6 + i, gy + 25 + i, 12 - i * 2, 2, INK);
                    }
                    self.cv.rounded(gx, gy, 24, 24, 8, c);
                    for i in 0..4 {
                        self.cv.fine(gx + 8 + i, gy + 23 + i, 8 - i * 2, 2, c);
                    }
                    self.cv.text_flat(x + 8, y + 2, if ready { "?" } else { "!" }, 0x7a2f3a);
                }
                D::Kin(sp, d, bob, gild) => {
                    self.cv.ellipse(x + 8, y + 13, 7, 2, INK, 0.28);
                    self.cv.blit(&kin::art::finish(sp as usize, 24, gild), x - 4, y - 8 - bob, d == LEFT);
                }
                D::Fog => {
                    for i in 0..5 {
                        let a = t as f32 * 0.03 + i as f32 * 1.7 + wave as f32 * 0.1;
                        let (ox, oy) = ((a.cos() * 5.0) as i32, (a.sin() * 4.0) as i32 - i * 5);
                        self.cv.ellipse(
                            x + 8 + ox,
                            y + 10 + oy,
                            12,
                            8,
                            [0x8f97ba, 0xb4bad4, 0xd4d8ea, 0xa2a9c8, 0xc4c9de][i as usize],
                            0.8,
                        );
                    }
                }
                D::Boss => {
                    let bob = (t / 30) % 2;
                    self.cv.ellipse(x + 16, y + 47, 30, 6, INK, 0.5);
                    self.cv.blit(&kin::art::sprite(24, 60), x - 14, y - 10 + bob, false);
                }
            }
        }
        self.cv.org = (-cx, -cy);
        self.lend(|g, c| story::paint(g, c, t));
        self.cv.org = (0, 0);
        // Unlit regions stay cold and muted; a freshly lit beacon washes them with colour.
        let wash = match self.ev.front() {
            Some(Ev::Light(_, tt)) => Some(*tt),
            _ => None,
        };
        if !lit {
            self.cv.fade(0x5a6490, if m.biome == Biome::Marsh || m.biome == Biome::Tower { 0.42 } else { 0.30 });
        }
        self.puzzle.draw_light(&mut self.cv, (cx, cy), t);
        if m.dark {
            self.lamplight(
                px - cx + 16,
                py - cy + 12,
                if self.flags[F_END] && m.biome == Biome::Tower {
                    400.0
                } else {
                    self.lamp() + self.headlamp()
                },
            );
        }
        let sky = if m.biome == Biome::Marsh && lit {
            Weather::Clear
        } else {
            story::sky(self.map)
        };
        weather(&mut self.cv, sky, m.biome == Biome::Snow, t, PH);
        if let Some(tt) = wash {
            let k = 1.0 - ((tt - 60).abs() as f32 / 60.0).min(1.0);
            self.cv.fade(0xfff0c0, k);
        }
        if let Some(Ev::Emote(x, y, _)) = self.ev.front() {
            let (x, y) = ((x * P - cx) / RES, (y * P - cy) / RES - 24);
            self.cv.panel(x + 1, y, 14, 15);
            self.cv.text(x + 7, y + 3, "!", AMBER);
        }
        if let Some(Ev::Evolve(i, tt, to, stone)) = self.ev.front() {
            let (i, tt, to, stone) = (*i, *tt, *to, *stone);
            self.draw_evolve(i, tt, to, stone);
        }
        self.draw_skill(cx, cy);
        if self.banner > 0 && self.dlg.is_none() && self.menu.is_empty() {
            let y = -26 + (self.banner.min(130 - self.banner) * 3).min(32);
            let w = text_w(m.name) + 28;
            self.cv.panel(6, y, w, 22);
            self.cv.text(20, y + 6, m.name, CREAM);
        }
        if self.dlg.is_none() && self.menu.is_empty() {
            self.host.draw_failing(&mut self.cv);
            self.draw_wheels();
        }
        if self.toast.0 > 0 {
            let w = text_w(&self.toast.1) + 24;
            self.cv.panel(W - w - 6, 6, w, 22);
            let s = self.toast.1.clone();
            self.cv.text(W - w + 6, 12, &s, CREAM);
        }
    }

    fn lamplight(&mut self, lx: i32, ly: i32, r: f32) {
        const B: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
        let fl = (self.ticks as f32 * 0.09).sin() * 2.0;
        // Squared distances at which each dither cell steps down a shade, so the inner loop
        // needs only integer compares. This covers the whole screen every frame on handhelds.
        let r = r * RES as f32;
        let edge: [[i32; 4]; 16] = std::array::from_fn(|b| {
            std::array::from_fn(|q| {
                let d = ((q as f32 + 1.0 - B[b] / 16.0) / 5.5 + 0.5) * r - fl;
                (d * d) as i32
            })
        });
        let far = edge.iter().map(|e| e[3]).max().unwrap_or(0);
        for y in 0..PH {
            let dy2 = (y - ly) * (y - ly);
            let row = &mut self.cv.px[(y * PW) as usize..((y + 1) * PW) as usize];
            let cells = &edge[((y & 3) * 4) as usize..((y & 3) * 4 + 4) as usize];
            for (x, p) in row.iter_mut().enumerate() {
                let d2 = (x as i32 - lx) * (x as i32 - lx) + dy2;
                let (c, k) = if d2 >= far {
                    (0x140f2c, 220)
                } else {
                    let e = &cells[x & 3];
                    let q =
                        (d2 >= e[0]) as usize + (d2 >= e[1]) as usize + (d2 >= e[2]) as usize + (d2 >= e[3]) as usize;
                    [(0xffd070, 18), (0x140f2c, 60), (0x140f2c, 118), (0x140f2c, 172), (0x140f2c, 220)][q]
                };
                *p = 0xff000000 | lerp(*p & 0xffffff, c, k);
            }
        }
    }

    fn draw_evolve(&mut self, i: usize, t: i32, to: u16, stone: bool) {
        let Some(k) = self.party.get(i) else { return };
        let (sp, name, gild) = (k.sp, k.name(), k.gild);
        self.cv.clear(0x1f1a3a);
        let pulse = (t as f32 * 0.12).sin();
        for r in (0..5).rev() {
            self.cv.ellipse(
                160,
                104,
                30 + r * 22 + (pulse * 6.0) as i32,
                30 + r * 18 + (pulse * 6.0) as i32,
                0xffc14d,
                0.10,
            );
        }
        let show = if t < 150 && t > 60 && (t / (14 - t / 14).max(2)) % 2 == 0 { to } else { sp };
        let white = if t < 150 {
            (t as f32 / 60.0).min(1.0)
        } else {
            1.0 - ((t - 150) as f32 / 30.0).min(1.0)
        };
        self.cv.blit_fx(&kin::art::finish(show as usize, 112, gild), 104, 48, false, 0xfff6d8, white, 112);
        self.cv.panel(0, 186, W, 54);
        let s = if t < 150 { format!("{name} is blazing up!") } else { self.toast.1.clone() };
        self.cv.text_center(160, 200, &s, CREAM);
        if t < 150 && !stone {
            self.cv.text_center(160, 218, "B: not yet", DIM);
        }
    }

    fn draw_dialog(&mut self) {
        let Some(d) = &self.dlg else { return };
        self.cv.panel(2, 180, W - 4, 58);
        let mut left = d.typed;
        for (i, l) in d.pages[d.page].iter().enumerate() {
            let n = l.len().min(left);
            left -= n;
            self.cv.text(13, 188 + i as i32 * 15, &l[..n], CREAM);
        }
        let total: usize = d.pages[d.page].iter().map(|l| l.len()).sum();
        if d.typed >= total {
            if d.page + 1 == d.pages.len() && d.yes.is_some() {
                self.cv.panel(252, 138, 62, 42);
                for (i, s) in ["Yes", "Not yet"].iter().enumerate() {
                    if i == d.cur {
                        self.cv.select(256, 143 + i as i32 * 16, 54, 15);
                    }
                    self.cv.text(261, 146 + i as i32 * 16, s, if i == d.cur { AMBER } else { DIM });
                }
            } else if self.ticks / 16 % 2 == 0 {
                self.cv.text(302, 226, "_", AMBER);
            }
        }
    }

    fn draw_menus(&mut self) {
        let t = self.ticks;
        for i in 0..self.menu.len() {
            // Full-screen pages hide whatever is below them.
            let (stock, goals): (Vec<usize>, Vec<_>) =
                (self.stock(), (0..N_QUESTS).map(|q| (self.progress(q), self.goal_line(q))).collect());
            let (waiting, pages) = (self.leaves_waiting(), self.pages());
            let view = matches!(self.menu[i], Menu::Map).then(|| self.chart_view());
            let next = if matches!(self.menu[i], Menu::Main(_)) {
                crate::menus::guide::next_step(self)
            } else {
                String::new()
            };
            let (rows, more) = (self.kinds(), !self.open_pages().is_empty());
            let c = &mut self.cv;
            let page = |c: &mut Canvas, title: &str| {
                c.clear(0x352c63);
                for i in 0..15 {
                    c.rect(0, i * 16, W, 8, 0x3a3069);
                }
                c.text(12, 8, title, AMBER);
            };
            match &self.menu[i] {
                // Pages opened from here replace it rather than piling on top.
                Menu::Main(_) if i + 1 < self.menu.len() => {}
                Menu::Main(cur) => {
                    c.panel(222, 6, 92, 163);
                    for (i, s) in MAIN.iter().enumerate() {
                        let y = 12 + i as i32 * 15;
                        if i == *cur {
                            c.select(226, y - 2, 84, 15);
                        }
                        c.text(236, y + 1, s, if i == *cur { AMBER } else { CREAM });
                        if *s == "Journal" && waiting > 0 {
                            c.pip(300, y + 6, if t / 16 % 2 == 0 { 0xffe9a0 } else { AMBER });
                        }
                    }
                    c.panel(6, 184, 210, 48);
                    c.text(16, 190, "What next?", AMBER);
                    for (j, l) in wrap(&next, crate::menus::guide::WIDTH).iter().take(2).enumerate() {
                        c.text(16, 204 + j as i32 * 13, l, CREAM);
                    }
                    c.panel(222, 171, 92, 40);
                    c.text(232, 178, &format!("$ {}", self.coins), AMBER);
                    c.text(
                        232,
                        193,
                        &format!("Beacons {}/3", (0..3).filter(|i| self.flags[F_BEACON + i]).count()),
                        CREAM,
                    );
                }
                Menu::Party(cur, it) => {
                    draw_party(
                        c,
                        &self.party,
                        *cur,
                        &it.map_or("Your kin".to_string(), |i| format!("Use {} on whom?", ITEMS[i].name)),
                        t,
                    );
                    if let Some(h) = it.filter(|i| *i >= FERNHEART) {
                        for (j, k) in self.party.iter().enumerate() {
                            let y = 42 + j as i32 * 35;
                            let on = k.can_use(h);
                            if k.alive() {
                                c.text(
                                    136,
                                    y,
                                    if on { "It stirs!" } else { "No change" },
                                    if on { AMBER } else { DIM },
                                );
                            }
                        }
                    }
                }
                Menu::PartyAct(_, cur) => {
                    let acts = acts(self.leaf[leaf::N - 1]);
                    c.panel(214, 78, 98, 9 + acts.len() as i32 * 17);
                    for (i, s) in acts.iter().enumerate() {
                        let y = 85 + i as i32 * 17;
                        if i == *cur {
                            c.select(218, y - 2, 90, 16);
                        }
                        c.text(226, y + 1, s, if i == *cur { AMBER } else { CREAM });
                    }
                }
                Menu::Info(i, cur) => {
                    let k = &self.party[*i];
                    page(c, "");
                    if *cur == k.moves.len() + 4 {
                        c.select(8, 5, text_w(k.name()) + 8, 15);
                    }
                    c.text(12, 8, k.name(), AMBER);
                    draw_types(c, 308 - types_w(k.species()), 8, k.species());
                    c.text_right(300 - types_w(k.species()), 8, &format!("Lv{}", k.lvl), CREAM);
                    if k.gild {
                        c.text(text_w(k.name()) + 20, 8, "Gilded", 0xffe9a0);
                    }
                    c.panel(8, 24, 112, 104);
                    c.blit(
                        &kin::art::finish(k.sp as usize, 92, k.gild),
                        18,
                        if k.nick.is_some() { 26 } else { 30 },
                        false,
                    );
                    if k.nick.is_some() {
                        c.text_center(64, 115, k.species().name, CREAM);
                    }
                    c.panel(124, 24, 188, 104);
                    for (j, (n, v)) in [
                        ("HP", format!("{}/{}", k.hp, k.max_hp())),
                        ("Attack", k.stat(0).to_string()),
                        ("Guard", k.stat(1).to_string()),
                        ("Speed", k.stat(2).to_string()),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let (x, y) = (134 + j as i32 % 2 * 88, 30 + j as i32 / 2 * 12);
                        c.text(x, y, n, DIM);
                        if k.read {
                            flame::small(c, x + text_w(n) + 3, y + 10, k.gift[j], t as i32 + j as i32 * 17);
                        }
                        c.text_right(x + 80, y, v, CREAM);
                    }
                    let n = k.moves.len();
                    let blaze = match k.species().evo {
                        Some((l, _)) if k.lvl < l => format!("Level {l}"),
                        Some(_) => "Next level".into(),
                        None if !k.species().alt.is_empty() => "Heartstone".into(),
                        None => "Fully grown".into(),
                    };
                    let blaze = if k.species().evo.is_some() && !k.species().alt.is_empty() {
                        format!("{blaze} or heart")
                    } else {
                        blaze
                    };
                    if *cur == n + 3 {
                        c.select(128, 103, 180, 15);
                    }
                    for (j, (l, v)) in [
                        ("Trait", k.talent().info().0.to_string()),
                        ("Charm", CHARMS[k.charm as usize].name.into()),
                        ("Temper", TEMPERS[k.temper as usize].0.into()),
                        ("Blazes up", blaze),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let y = 57 + j as i32 * 12;
                        if *cur == n + j && j < 3 {
                            c.select(128, y - 2, 180, 15);
                        }
                        c.text(134, y, l, DIM);
                        c.text_right(302, y, v, if j == 1 && k.charm == 0 { DIM } else { CREAM });
                    }
                    crate::features::skills::art::row(c, 105, k.sp as usize, &self.flags);
                    c.bar(134, 119, 168, k.xp as f32 / k.xp_need() as f32, 0x7fc8f0);
                    c.panel(8, 132, 304, 104);
                    for (j, &m) in k.moves.iter().enumerate() {
                        let (m, y) = (&MOVES[m as usize], 139 + j as i32 * 16);
                        if j == *cur {
                            c.select(12, y - 2, 296, 16);
                        }
                        c.chip(18, y + 1, m.ty.color());
                        c.text(30, y + 1, m.name, CREAM);
                        c.text(150, y + 1, m.ty.name(), m.ty.color());
                        c.text(206, y + 1, &if m.pow > 0 { format!("Pow {}", m.pow) } else { "-".into() }, DIM);
                        c.text_right(300, y + 1, &format!("Focus {}", m.cost), AMBER);
                    }
                    let temper = flame::temper(k);
                    let (d, hint) = if *cur < n {
                        (MOVES[k.moves[*cur] as usize].desc, "A: swap move   Left/Right: next kin")
                    } else if *cur == n {
                        (k.talent().info().1, "Every kin is born with one trait")
                    } else if *cur == n + 4 {
                        (
                            if k.nick.is_some() {
                                "The name painted on its lantern."
                            } else {
                                "Its lantern has no name on it yet."
                            },
                            "A: paint a name",
                        )
                    } else if *cur == n + 2 {
                        (
                            temper.as_str(),
                            if k.read {
                                "A: look into its flame again"
                            } else if self.flags[flame::F_ABLE] {
                                "A: read its flame"
                            } else {
                                "Someone at Baker's Cottage in Wickhollow can read flames"
                            },
                        )
                    } else if *cur == n + 3 {
                        crate::features::skills::art::about(k.sp as usize, &self.flags)
                    } else {
                        (CHARMS[k.charm as usize].desc, "A: change charm")
                    };
                    c.text(18, 205, d, CREAM);
                    c.text(18, 220, hint, DIM);
                }
                Menu::Teach(i, _, cur) => {
                    let known = self.party[*i].known();
                    c.panel(150, 20, 164, 200);
                    c.text(160, 27, "Known moves", AMBER);
                    let top = cur.saturating_sub(9);
                    for (j, &m) in known.iter().enumerate().skip(top).take(10) {
                        let y = 43 + (j - top) as i32 * 15;
                        if j == *cur {
                            c.select(154, y - 2, 156, 15);
                        }
                        c.chip(160, y, MOVES[m as usize].ty.color());
                        c.text(172, y, MOVES[m as usize].name, CREAM);
                        c.text_right(304, y, &MOVES[m as usize].cost.to_string(), AMBER);
                    }
                    if let Some(&m) = known.get(*cur) {
                        for (j, l) in wrap(MOVES[m as usize].desc, 144).iter().take(2).enumerate() {
                            c.text(160, 190 + j as i32 * 13, l, DIM);
                        }
                    }
                }
                Menu::Train(i, cur) => {
                    let k = &self.party[*i];
                    page(c, &format!("Training {}", k.name()));
                    c.text_right(308, 8, &format!("Points left: {}", k.points_left()), CREAM);
                    c.panel(8, 24, 304, 136);
                    let t = TEMPERS[k.temper as usize];
                    for (j, n) in ["HP", "Attack", "Guard", "Speed"].iter().enumerate() {
                        let y = 36 + j as i32 * 30;
                        if j == *cur {
                            c.select(12, y - 5, 296, 26);
                        }
                        c.text(22, y + 1, n, CREAM);
                        let v = if j == 0 { k.max_hp() } else { k.stat(j - 1) };
                        c.text_right(
                            108,
                            y + 1,
                            &v.to_string(),
                            if t.1 + 1 == j {
                                AMBER
                            } else if t.2 + 1 == j {
                                0x8fb8ff
                            } else {
                                CREAM
                            },
                        );
                        for q in 0..20 {
                            c.rect(120 + q * 8, y + 1, 6, 10, if q < k.train[j] as i32 { AMBER } else { 0x4a3f70 });
                        }
                        c.text_right(302, y + 1, &k.train[j].to_string(), DIM);
                    }
                    c.panel(8, 164, 304, 50);
                    c.text(18, 174, "Each level earns a point. Each point adds 1%.", CREAM);
                    c.text(
                        18,
                        190,
                        &match (t.1, t.2) {
                            (9, _) => "Even temper: no stat stands out.".into(),
                            (u, d) => format!("{} temper: quick to {}, slow to {}.", t.0, STAT[u], STAT[d]),
                        },
                        DIM,
                    );
                    c.text(12, 222, "Left/Right: move points   B: done", DIM);
                }
                Menu::Charm(i, cur) => {
                    let k = &self.party[*i];
                    page(c, &format!("A charm for {}", k.name()));
                    let own: Vec<usize> = (0..N_CHARMS).filter(|&j| j == 0 || self.charms[j] > 0).collect();
                    c.panel(8, 24, 304, 152);
                    let top = window(*cur, own.len(), 9);
                    for (r, &j) in own.iter().enumerate().skip(top).take(9) {
                        let y = 32 + (r - top) as i32 * 16;
                        if r == *cur {
                            c.select(12, y - 3, 296, 16);
                        }
                        c.text(22, y, CHARMS[j].name, CREAM);
                        if j > 0 {
                            c.text_right(298, y, &format!("x{}", self.charms[j]), DIM);
                        }
                    }
                    c.panel(8, 180, 304, 36);
                    c.text(18, 192, CHARMS[own[(*cur).min(own.len() - 1)]].desc, CREAM);
                    c.text(12, 222, &format!("Holding now: {}", CHARMS[k.charm as usize].name), DIM);
                }
                Menu::Craft(cur) => {
                    page(c, "Crafting");
                    c.panel(8, 24, 304, 26);
                    for (m, n) in MATS.iter().enumerate() {
                        c.text(18 + m as i32 * 74, 32, &format!("{n} {}", self.mats[m]), CREAM);
                    }
                    c.panel(8, 54, 304, 120);
                    let len = RECIPES.len() + N_CHARMS - 1;
                    let top = window(*cur, len, 7);
                    for r in top..(top + 7).min(len) {
                        let (n, made, need) = recipe(r);
                        let y = 61 + (r - top) as i32 * 16;
                        if r == *cur {
                            c.select(12, y - 3, 296, 16);
                        }
                        let ok = (0..4).all(|m| self.mats[m] >= need[m]);
                        c.text(
                            22,
                            y,
                            &if made > 1 { format!("{n} x{made}") } else { n.to_string() },
                            if ok { CREAM } else { 0x7a6f98 },
                        );
                        let have = if r < RECIPES.len() {
                            self.bag[RECIPES[r].0]
                        } else {
                            self.charms[r - RECIPES.len() + 1]
                        };
                        c.text_right(298, y, &format!("have {have}"), DIM);
                    }
                    let (_, _, need) = recipe(*cur);
                    c.panel(8, 178, 304, 40);
                    let mut x = 18;
                    for m in 0..4 {
                        if need[m] > 0 {
                            let s = format!("{} {}/{}", MATS[m], self.mats[m].min(need[m]), need[m]);
                            c.text(x, 184, &s, if self.mats[m] >= need[m] { AMBER } else { RED });
                            x += text_w(&s) + 14;
                        }
                    }
                    let d = if *cur < RECIPES.len() {
                        ITEMS[RECIPES[*cur].0].desc
                    } else {
                        CHARMS[*cur - RECIPES.len() + 1].desc
                    };
                    c.text(18, 200, &wrap(d, 286)[0], DIM);
                    c.text(12, 224, "A: make   B: back   Bested kin leave materials", DIM);
                }
                Menu::Quests(cur) => {
                    page(c, "Favours");
                    let mine: Vec<usize> = (0..N_QUESTS).filter(|&q| self.quests[q].0 > 0).collect();
                    c.text_right(
                        308,
                        8,
                        &format!("Done {}/{}", self.quests.iter().filter(|q| q.0 == 2).count(), N_QUESTS),
                        CREAM,
                    );
                    c.panel(8, 24, 304, 120);
                    c.panel(8, 148, 304, 86);
                    if mine.is_empty() {
                        c.text(22, 40, "Nobody has asked for help yet.", CREAM);
                        c.text(18, 160, "Look for people with an ! above their heads.", DIM);
                    } else {
                        let top = window(*cur, mine.len(), 7);
                        for (r, &q) in mine.iter().enumerate().skip(top).take(7) {
                            let y = 31 + (r - top) as i32 * 16;
                            if r == *cur {
                                c.select(12, y - 3, 296, 16);
                            }
                            let (a, b) = goals[q].0;
                            c.text(22, y, QUESTS[q].name, CREAM);
                            let (s, col) = if self.quests[q].0 == 2 {
                                ("Done", DIM)
                            } else if a >= b {
                                ("Ready!", AMBER)
                            } else {
                                ("", CREAM)
                            };
                            c.text_right(298, y, s, col);
                        }
                        let q = mine[(*cur).min(mine.len() - 1)];
                        c.text(18, 156, QUESTS[q].place, AMBER);
                        for (j, l) in wrap(QUESTS[q].ask, 286).iter().take(3).enumerate() {
                            c.text(18, 171 + j as i32 * 14, l, CREAM);
                        }
                        c.text(
                            18,
                            217,
                            &if self.quests[q].0 == 2 { "All done.".to_string() } else { goals[q].1.clone() },
                            DIM,
                        );
                    }
                }
                Menu::Bag(cur) | Menu::Shop(cur) => {
                    let shop = matches!(self.menu[i], Menu::Shop(_));
                    page(c, if shop { "Hearth shop" } else { "Bag" });
                    c.text_right(308, 8, &format!("$ {}", self.coins), AMBER);
                    c.panel(8, 24, 304, 136);
                    let rows: Vec<usize> = if shop { stock.clone() } else { (0..N_ITEMS).collect() };
                    let top = window(*cur, rows.len(), 8);
                    if top > 0 {
                        c.text(306, 27, "^", DIM);
                    }
                    let goods = |j: usize| {
                        if j < N_ITEMS {
                            (ITEMS[j].name.to_string(), self.bag[j], ITEMS[j].price)
                        } else {
                            (lessons::name(j - N_ITEMS), 0, lessons::price(j - N_ITEMS))
                        }
                    };
                    for (r, &j) in rows.iter().enumerate().skip(top).take(8) {
                        let ((name, have, price), y) = (goods(j), 31 + (r - top) as i32 * 16);
                        if r == *cur {
                            c.select(12, y - 3, 296, 16);
                        }
                        c.text(22, y, &name, if shop || have > 0 { CREAM } else { 0x7a6f98 });
                        if j < N_ITEMS {
                            c.text_right(if shop { 210 } else { 298 }, y, &format!("x{have}"), DIM);
                        }
                        if shop {
                            c.text_right(298, y, &format!("$ {price}"), if self.coins >= price { AMBER } else { RED });
                        }
                    }
                    c.panel(8, 164, 304, 50);
                    let about = if rows[*cur] < N_ITEMS {
                        ITEMS[rows[*cur]].desc.to_string()
                    } else {
                        lessons::about(rows[*cur] - N_ITEMS, &self.party)
                    };
                    for (j, l) in wrap(&about, 280).iter().enumerate() {
                        c.text(18, 174 + j as i32 * 15, l, CREAM);
                    }
                    c.text(12, 222, if shop { "A: buy one   B: done" } else { "A: use   B: back" }, DIM);
                }
                Menu::Market(stall, cur) => {
                    village::draw_market(c, &self.village.goods(*stall, Village::tier(&self.flags)), *cur, self.coins)
                }
                Menu::Lesson(pg) => lessons::draw(
                    c,
                    pg,
                    &lessons::View { party: &self.party, have: &self.lessons, coins: self.coins, mats: &self.mats },
                ),
                Menu::Journal(cur) => {
                    page(c, "Kin journal");
                    c.text(
                        96,
                        8,
                        if waiting > 0 { "A: gold leaf, a prize!" } else { "A: gold leaf" },
                        if waiting > 0 && t / 16 % 2 == 0 { 0xffe9a0 } else { DIM },
                    );
                    c.text_right(
                        308,
                        8,
                        &format!("Friends {}/{}", self.friend.iter().filter(|b| **b).count(), rows.len()),
                        CREAM,
                    );
                    c.panel(8, 24, 122, 210);
                    let top = cur.saturating_sub(6).min(rows.len() - 13);
                    for (r, &j) in rows.iter().enumerate().skip(top).take(13) {
                        let sp = &SPECIES[j];
                        let y = 30 + (r - top) as i32 * 15;
                        if r == *cur {
                            c.select(12, y - 2, 114, 15);
                        }
                        c.text(16, y, &format!("{:03}", j + 1), DIM);
                        c.text(
                            42,
                            y,
                            if self.seen[j] { sp.name } else { "- - -" },
                            if self.friend[j] {
                                AMBER
                            } else if self.seen[j] {
                                CREAM
                            } else {
                                0x7a6f98
                            },
                        );
                    }
                    c.panel(134, 24, 178, 210);
                    let at = rows[(*cur).min(rows.len() - 1)];
                    let sp = &SPECIES[at];
                    if self.seen[at] {
                        c.blit(&kin::art::sprite(at, 96), 175, 30, false);
                        c.text(144, 130, sp.name, AMBER);
                        draw_types(c, 144, 144, sp);
                        let s = if self.friend[at] {
                            sp.note
                        } else {
                            "You've only met in passing. Befriend one to learn more."
                        };
                        for (j, l) in wrap(s, 162).iter().take(4).enumerate() {
                            c.text(144, 158 + j as i32 * 13, l, CREAM);
                        }
                        for (j, l) in wrap(&habitat(at), 162).iter().take(2).enumerate() {
                            c.text(144, 210 + j as i32 * 12, l, DIM);
                        }
                    } else {
                        c.text_big(223, 88, "?", 4, DIM);
                    }
                }
                Menu::Page(n) => {
                    let p = story::pages()[*n];
                    page(c, p.title);
                    c.text_right(308, 8, "< >", AMBER);
                    self.lend(|g, c| (p.draw)(g, c, t as i32));
                }
                Menu::Map => {
                    if let Some(v) = view {
                        self.chart.draw(c, &v, t as i32);
                        if let Some(s) = self.fly_hint(worldmap::PLACES[self.chart.cur].map) {
                            crate::features::skills::art::hint(&mut self.cv, s);
                        }
                    }
                }
                Menu::Name(n) => {
                    if let Some(k) = if n.who.0 { self.lodge.get(n.who.1) } else { self.party.get(n.who.1) } {
                        n.draw(c, k, t)
                    }
                }
                Menu::Flame(r) => match r.who {
                    Some(w) => {
                        if let Some(k) = if w.0 { self.lodge.get(w.1) } else { self.party.get(w.1) } {
                            r.draw(c, k, t as i32)
                        }
                    }
                    None => draw_party(c, &self.party, r.cur, "Whose flame shall I read?", t),
                },
                Menu::Leaf(cur) => {
                    leaf::draw(c, &leaf::View { pages, taken: self.leaf, bag: self.bag }, *cur, t as i32);
                    if more {
                        c.text_right(308, 224, "< > turn", DIM);
                    }
                }
                Menu::Controls => self.host.draw_controls(c),
                Menu::Options(cur) => {
                    let v = |f: f32| format!("< {} >", (f * 10.0).round() as i32);
                    let mut rows = vec![
                        ("Music", v(self.synth.music_vol)),
                        ("Sounds", v(self.synth.sfx_vol)),
                        ("Text speed", if self.fast_text { "< Fast >".into() } else { "< Normal >".into() }),
                        ("Challenge", format!("< {} >", ["Gentle", "Standard", "Fierce"][self.level as usize])),
                        ("Always run", if self.wheels.always { "< Yes >".into() } else { "< No >".into() }),
                        ("Return to title", String::new()),
                    ];
                    if !self.host.controls.is_empty() {
                        rows.insert(5, ("Controls", String::new()));
                    }
                    c.panel(60, 50, 200, 16 + rows.len() as i32 * 18);
                    for (j, (n, s)) in rows.iter().enumerate() {
                        let y = 60 + j as i32 * 18;
                        if j == *cur {
                            c.select(64, y - 3, 192, 17);
                        }
                        c.text(74, y, n, CREAM);
                        c.text_right(246, y, s, AMBER);
                    }
                }
                Menu::Lodge(col, cur) => {
                    page(c, "Kin lodge");
                    for (k, list) in [&self.party, &self.lodge].iter().enumerate() {
                        let x = 8 + k as i32 * 154;
                        c.panel(x, 24, 150, 192);
                        c.text(x + 10, 30, if k == 0 { "Travelling" } else { "Resting" }, AMBER);
                        let top = if k == *col { cur.saturating_sub(5) } else { 0 };
                        for (j, kn) in list.iter().enumerate().skip(top).take(6) {
                            let y = 44 + (j - top) as i32 * 28;
                            if k == *col && j == *cur {
                                c.select(x + 4, y, 142, 28);
                            }
                            c.blit(&icon(kn), x + 8, y, false);
                            c.text(x + 38, y + 4, kn.name(), CREAM);
                            c.text(
                                x + 38,
                                y + 16,
                                &if kn.nick.is_some() {
                                    format!("Lv{} {}", kn.lvl, kn.species().name)
                                } else {
                                    format!("Lv{}", kn.lvl)
                                },
                                DIM,
                            );
                        }
                    }
                    c.text(12, 222, "A: move   Left/Right: switch side   B: done", DIM);
                }
            }
        }
    }

    fn draw_title(&mut self, cur: usize) {
        let t = self.ticks as f32;
        let c = &mut self.cv;
        if self.host.open {
            return self.host.draw_controls(c);
        }
        for y in 0..PH {
            c.fine(0, y, PW, 1, mix(0x1a1440, 0xe07a5a, ((y / 8 * 8) as f32 / 400.0).powf(1.6).min(1.0)));
        }
        for i in 0..70i32 {
            let (x, y) = ((i * 147 + 23) % PW, (i * 83 + 11) % 230);
            if (self.ticks as i32 / 20 + i) % 9 == 0 {
                continue;
            }
            c.dot(x, y, 0xfff2d0);
            if i % 5 == 0 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.dot(x + dx, y + dy, 0xc9b0c8);
                }
            }
        }
        let hill = |x: i32, k: i32| {
            let f = x as f32 / RES as f32;
            RES as f32
                * if k == 0 {
                    168.0 + (f * 0.02).sin() * 12.0 + (f * 0.05).sin() * 5.0
                } else {
                    194.0 + (f * 0.016 + 2.0).sin() * 9.0
                }
        };
        for x in 0..PW {
            let h = hill(x, 0) as i32;
            c.fine(x, h, 1, PH, 0x4a3468);
            c.fine(x, h, 1, 3, 0x6a4a80);
        }
        // The beam: a soft wedge swinging around the lamp.
        let (lx, ly) = (524.0, 236.0);
        let lean = (t * 0.012).sin() * 0.24;
        for y in 40..PH {
            for x in 0..505 {
                let (dx, dy) = (lx - x as f32, y as f32 - ly);
                let off = (dy / dx - lean).abs();
                if off < 0.13 {
                    let k = (1.0 - off / 0.13).min(0.55) * (1.0 - dx / 560.0);
                    if k > 0.0 {
                        c.blend_dot(x, y, 0xffe9a0, (k * 250.0) as u32);
                    }
                }
            }
        }
        for x in 0..PW {
            let h = hill(x, 1) as i32;
            c.fine(x, h, 1, PH, 0x2a2048);
            c.fine(x, h, 1, 3, 0x43336a);
        }
        for y in 248..376 {
            let w = 14 + (y - 248) / 9;
            let red = ((y - 248) / 26) % 2 == 1;
            let (a, b, d) = if red {
                (0xb85a5a, 0x7f3f55, 0xd8807a)
            } else {
                (0xe8dcd0, 0xb0a0b0, 0xfff8ec)
            };
            c.fine(524 - w - 2, y, w * 2 + 4, 1, INK);
            c.fine(524 - w, y, w * 2, 1, a);
            c.fine(524 - w, y, w / 3, 1, d);
            c.fine(524 + w / 3, y, w * 2 / 3, 1, b);
        }
        c.rounded(515, 340, 18, 36, 8, INK);
        c.rounded(518, 344, 12, 32, 6, 0x5a3a48);
        c.fine(500, 246, 48, 6, INK);
        c.fine(502, 246, 44, 3, 0xd8807a);
        c.fine(506, 220, 36, 26, INK);
        c.fine(509, 223, 30, 22, 0xffe27a);
        c.fine(514, 226, 20, 16, 0xfffbe0);
        for x in [514, 524, 533] {
            c.fine(x, 221, 1, 25, 0x7a5a40);
        }
        for y in 0..14 {
            let w = 4 + y * 3 / 2;
            c.fine(524 - w - 1, 207 + y, w * 2 + 2, 1, INK);
            if y > 1 {
                c.fine(524 - w + 1, 207 + y, w * 2 - 2, 1, if y < 5 { 0xd8807a } else { 0xb85a5a });
            }
        }
        for r in [28, 19, 11] {
            c.ellipse(262, 117, r, r, 0xffe9a0, 0.15);
        }
        for (i, sp) in [0usize, 2, 4].iter().enumerate() {
            let hop = ((t * 0.05 + i as f32 * 2.1).sin().max(0.0) * 5.0) as i32;
            c.ellipse(46 + i as i32 * 32, 195 + (i as i32 % 2) * 4, 9, 2, INK, 0.35);
            c.blit(&kin::art::sprite(*sp, 24), 34 + i as i32 * 32, 172 + (i as i32 % 2) * 4 - hop, false);
        }
        c.text_big(160, 34, "Lanternkin", 4, AMBER);
        c.text_center(160, 82, "A small light goes a long way", CREAM);
        self.host.draw_notice(c);
        let opts: &[&str] = if self.saved.is_some() { &["Continue", "New game"] } else { &["Begin"] };
        for (i, s) in opts.iter().enumerate() {
            let y = 206 + i as i32 * 15;
            c.text_center(
                160,
                y,
                &if i == cur { format!("> {s} <") } else { s.to_string() },
                if i == cur { AMBER } else { DIM },
            );
        }
    }

    fn draw_ending(&mut self, t: i32) {
        let c = &mut self.cv;
        let d = (t as f32 / 560.0).min(1.0);
        for y in 0..PH {
            let k = (y / 8 * 8) as f32 / 340.0;
            c.fine(0, y, PW, 1, mix(mix(0x1a1440, 0x7fc4ea, d), mix(0x5a3a78, 0xffe0a0, d), k.min(1.0)));
        }
        let sy = 190 - (d * 80.0) as i32;
        for r in [60, 44, 30] {
            c.ellipse(160, sy, r, r, 0xfff0b0, 0.25);
        }
        c.ellipse(160, sy, 22, 22, 0xfff8d8, 1.0);
        for y in 340..PH {
            let depth = (y - 340) as f32 / 140.0;
            c.fine(0, y, PW, 1, mix(mix(0x3a6aa5, 0x7ac0e4, d), mix(0x244578, 0x4a98cc, d), depth));
            if (y - 340) % 9 == 3 {
                for i in 0..12 {
                    let w = 8 + (depth * 22.0) as i32;
                    c.fine((i * 71 + y * 13 + t / 3) % (PW + 40) - 40, y, w, 2, mix(0xfff0c0, 0x7ac0e4, 0.35));
                }
            }
        }
        c.ellipse(150, 246, 192, 36, 0x35704e, 1.0);
        c.ellipse(150, 247, 190, 34, 0x4f9460, 1.0);
        c.ellipse(216, 216, 9, 2, INK, 0.3);
        c.blit(&kin::art::sprite(25, 24), 204, 194, true);
        let i = self.person(look::HERO);
        let h = self.people[i].1[0][0].clone();
        self.cv.ellipse(157, 216, 6, 2, INK, 0.3);
        self.cv.blit(&h, 145, 193, false);
        if let Some(l) = self.party.first() {
            self.cv.ellipse(132, 217, 8, 2, INK, 0.3);
            self.cv.blit(&kin::art::sprite(l.sp as usize, 24), 120, 196, false);
        }
        let lines = [
            "The Hush lifted from Tarnholm.",
            "",
            "Lamps were lit in every window,",
            "and nobody asked who would tend",
            "the Tallow Light.",
            "",
            "There was already someone up there.",
            "",
            "",
            "LANTERNKIN",
            "",
            "Thank you for playing.",
            "",
            "The island is yours to wander.",
            "There are still kin to befriend.",
        ];
        for (i, l) in lines.iter().enumerate() {
            let y = 250 - t / 5 + i as i32 * 17;
            if (-10..158).contains(&y) {
                self.cv.text_flat(160, y, l, 0x3a2450);
            }
        }
    }
}
