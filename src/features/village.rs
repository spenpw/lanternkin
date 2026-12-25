//! Village life: the pastimes, the travelling market and the decorations that follow a lit beacon.
//! Three pastimes: fishing (Wickhollow, Saltspire, Low Harbour), the Lily Dash (Mossmere) and
//! glassblowing (Kilnrow). `Play` runs one of them and hands its prizes back to the game as `Gain`s.
use crate::battle::{Kin, Rng};
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::game::{draw_types, types_w, Pad};
use crate::kin;
use crate::world::maps::{F_ALWAYS, F_BEACON, F_END, KILN, LOW, MOSS, SALT, WICK};

pub const FISH: usize = 0;
pub const RACE: usize = 1;
pub const GLASS: usize = 2;
/// Not a pastime of its own: keeps the book of everyone's records.
pub const RECORDS: usize = 3;
/// Story flags: each pastime and the market explained (170 to 173), keepsakes handed over (174 to 176).
pub const F_TOLD: usize = 170;
pub const F_KEEPSAKE: usize = 174;
pub const MARKET: usize = 3;

/// Said once, before the first go.
pub const TEACH: [&str; 4] = [
    "Up and Down move the hook. When a fish bites, press A, then hold A to reel. Ease off when the line turns red.",
    "Up and Down change lane: look for ground that suits your kin. Hold A to sprint while it has breath.",
    "Hold Left to heat the glass. Then hold A to blow it out to the dotted line, one part at a time.",
    "My cart is never the same twice. New goods come in as you go about your travels.",
];
pub const ASK: [&str; 3] = ["Fancy casting a line?", "Will you run the Lily Dash?", "Shall we light the furnace?"];

/// Steps walked in one market day. A battle counts as thirty.
pub const DAY: i32 = 600;
/// Rounds that pay out in one market day. After that it is all for the record.
pub const PAID: [i32; 3] = [8, 4, 3];
pub const N_GOODS: usize = 5;
pub const STALLS: usize = 4;

/// Everything about village life that is saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Village {
    seed: i32,
    steps: i32,
    /// Longest of each fish in millimetres, five to a place. 0 is not caught yet.
    pub fish: [i32; 15],
    /// Best time in frames and number of wins for each cup.
    pub laps: [i32; 3],
    pub wins: [i32; 3],
    /// Best batch of three, out of 300.
    pub glass: i32,
    /// A day, and the rounds paid for on it.
    paid: [i32; 4],
    /// For each stall, which stock this is about and how many of each good were bought from it.
    sold: [[i32; N_GOODS + 1]; STALLS],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Good {
    Item(usize),
    Mat(usize, i32),
    Charm(u8),
}
impl Good {
    pub fn name(self) -> String {
        match self {
            Good::Item(i) => ITEMS[i].name.into(),
            Good::Mat(m, n) => format!("{n} {}s", MATS[m]),
            Good::Charm(c) => CHARMS[c as usize].name.into(),
        }
    }
    pub fn desc(self) -> String {
        match self {
            Good::Item(i) => ITEMS[i].desc.into(),
            Good::Mat(..) => "Materials for crafting, tied up with string.".into(),
            Good::Charm(c) => format!("A charm for a kin to hold. {}", CHARMS[c as usize].desc),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lot {
    pub good: Good,
    pub price: i32,
    pub left: i32,
}

impl Village {
    pub fn new(seed: u64) -> Self {
        Village {
            seed: (seed ^ seed >> 32) as i32 & 0xffffff,
            steps: 0,
            fish: [0; 15],
            laps: [0; 3],
            wins: [0; 3],
            glass: 0,
            paid: [0; 4],
            sold: [[0; N_GOODS + 1]; STALLS],
        }
    }
    pub fn to_save(&self) -> String {
        let j = |v: &[i32]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
        format!(
            "village {} {}\nvfish {}\nvrace {} {}\nvglass {}\nvpaid {}\nvsold {}\n",
            self.seed,
            self.steps,
            j(&self.fish),
            j(&self.laps),
            j(&self.wins),
            self.glass,
            j(&self.paid),
            j(&self.sold.concat())
        )
    }
    /// Takes one line of a save, if it is about village life.
    pub fn load(&mut self, key: &str, n: &[i32]) {
        let fill = |out: &mut [i32], top: i32| {
            for (o, v) in out.iter_mut().zip(n) {
                *o = (*v).clamp(0, top)
            }
        };
        match key {
            "village" if n.len() == 2 => (self.seed, self.steps) = (n[0] & 0xffffff, n[1].clamp(0, 99_999_999)),
            "vfish" => fill(&mut self.fish, 9999),
            "vrace" if n.len() == 6 => {
                for i in 0..3 {
                    self.laps[i] = n[i].clamp(0, 36000);
                    self.wins[i] = n[i + 3].clamp(0, 9999);
                }
            }
            "vglass" if n.len() == 1 => self.glass = n[0].clamp(0, 300),
            "vpaid" => fill(&mut self.paid, 999_999),
            "vsold" => {
                for (row, v) in self.sold.iter_mut().zip(n.chunks_exact(N_GOODS + 1)) {
                    for (o, v) in row.iter_mut().zip(v) {
                        *o = (*v).clamp(0, 9_999_999);
                    }
                }
            }
            _ => {}
        }
    }
    /// Time passes by doing things, never by standing still.
    pub fn pass(&mut self, steps: i32) {
        self.steps = (self.steps + steps).min(99_999_999);
    }
    pub fn seed(&self) -> i32 {
        self.seed
    }
    pub fn day(&self) -> i32 {
        self.steps / DAY
    }
    /// How many rounds of a pastime have been paid for today.
    pub fn paid(&self, n: usize) -> i32 {
        if self.paid[0] == self.day() {
            self.paid[n + 1]
        } else {
            0
        }
    }
    /// Claims a paid round, if there is one left today.
    fn claim(&mut self, n: usize) -> bool {
        if self.paid[0] != self.day() {
            self.paid = [self.day(), 0, 0, 0];
        }
        let ok = self.paid[n + 1] < PAID[n];
        if ok {
            self.paid[n + 1] += 1;
        }
        ok
    }
    /// Beacons lit, plus one once the story is over.
    pub fn tier(flags: &[bool]) -> i32 {
        (0..3).filter(|i| flags[F_BEACON + i]).count() as i32 + flags[F_END] as i32
    }
    fn stock_key(&self, tier: i32) -> i32 {
        self.day() * 8 + tier + 1
    }
    /// What a stall sells today. It follows from the save alone, so loading again changes nothing.
    pub fn goods(&self, stall: usize, tier: i32) -> Vec<Lot> {
        let key = self.stock_key(tier);
        let mut r = Rng((self.seed as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (key as u64) << 8
            ^ (stall as u64 + 1) << 40
            | 1);
        for _ in 0..4 {
            r.next();
        }
        let mut v: Vec<Lot> = vec![];
        while v.len() < N_GOODS {
            let off = 72 + r.below(5) as i32 * 4; // per cent of the shop price
            let cut = |p: i32| (p * off / 100 + 4) / 5 * 5;
            let (good, price, left) = match v.len() {
                0 | 1 => {
                    let i = r.below(if tier < 2 { BRIGHT } else { N_BATTLE } as u32) as usize;
                    (Good::Item(i), cut(ITEMS[i].price), 2 + r.below(3) as i32)
                }
                3 if tier == 4 => {
                    (Good::Charm(1 + r.below(CHARMS.len() as u32 - 1) as u8), 700 + r.below(5) as i32 * 50, 1)
                }
                2 | 3 => (Good::Mat(r.below(4) as usize, 3), 135 + r.below(6) as i32 * 5, 2),
                _ if tier < 2 => (Good::Item(BRIGHT), cut(ITEMS[BRIGHT].price), 3),
                _ if tier == 4 || tier == 3 && r.pct(50) => {
                    let i = FERNHEART + r.below(8) as usize;
                    (Good::Item(i), 1500 + r.below(5) as i32 * 50, 1)
                }
                _ => (Good::Charm(1 + r.below(CHARMS.len() as u32 - 1) as u8), 700 + r.below(5) as i32 * 50, 1),
            };
            if !v.iter().any(|l| l.good == good) {
                v.push(Lot { good, price, left });
            }
        }
        if self.sold[stall][0] == key {
            for (l, s) in v.iter_mut().zip(&self.sold[stall][1..]) {
                l.left = (l.left - s).max(0);
            }
        }
        v
    }
    pub fn bought(&mut self, stall: usize, tier: i32, i: usize) {
        let key = self.stock_key(tier);
        if self.sold[stall][0] != key {
            self.sold[stall] = [0; N_GOODS + 1];
            self.sold[stall][0] = key;
        }
        self.sold[stall][i + 1] += 1;
    }
    fn kinds(&self) -> usize {
        self.fish.iter().filter(|f| **f > 0).count()
    }
    /// The record keeper's reading of the book.
    pub fn brag(&self) -> String {
        let cups = self.wins.iter().filter(|w| **w > 0).count();
        format!(
            "Let's see, your page...\n\
            Fish measured: {} of 15. Lily Dash cups won: {cups} of 3. Best batch of glass: {} of 300.",
            self.kinds(),
            self.glass
        )
    }
    /// Pastimes mastered, and the charm the record keeper gives for each.
    pub fn mastered(&self) -> [(bool, u8, &'static str); 3] {
        [
            (
                self.kinds() == 15,
                LOCKET,
                "Every fish there is! I never thought I'd fill that page. This is for you.",
            ),
            (
                self.wins.iter().all(|w| *w > 0),
                CLOVER,
                "All three cups! I've underlined your name twice. Wear this for luck.",
            ),
            (
                self.glass >= 270,
                PRISM,
                "The glazier brought me your lanterns and cried a bit. You've earned this.",
            ),
        ]
    }
}

// ---------------------------------------------------------------------------- shared by all pastimes
#[derive(Debug, PartialEq)]
pub enum Gain {
    Coins(i32),
    Mat(usize),
    Item(usize),
    Save,
    Wild(Kin),
    Leave,
}

enum Kind {
    Fish(Fishing),
    Race(Race),
    Glass(Glass),
}
/// A pastime under way.
pub struct Play {
    kind: Kind,
    pause: Option<usize>,
    hush: i32,
}

pub const PLACES: [usize; 3] = [WICK, SALT, LOW];

impl Play {
    /// `gentle` is the easier challenge setting: longer bites, a stronger line, calmer rivals.
    pub fn new(n: usize, map: usize, party: &[Kin], gentle: bool) -> Play {
        let kin: Vec<Kin> = party.iter().filter(|k| k.alive()).cloned().collect();
        let kind = match n {
            RACE if !kin.is_empty() => Kind::Race(Race::new(kin, gentle)),
            GLASS => Kind::Glass(Glass::new()),
            _ => Kind::Fish(Fishing::new(PLACES.iter().position(|m| *m == map).unwrap_or(0), !kin.is_empty(), gentle)),
        };
        Play { kind, pause: None, hush: 12 }
    }
    pub fn tune(&self) -> Tune {
        match self.kind {
            Kind::Fish(_) => Tune::Shore,
            Kind::Race(_) => Tune::Road,
            Kind::Glass(_) => Tune::Town,
        }
    }
    /// In the middle of a round, where leaving asks first.
    pub fn busy(&self) -> bool {
        match &self.kind {
            Kind::Fish(f) => !matches!(f.st, Cast::Book | Cast::Card(..) | Cast::Meet(_)),
            Kind::Race(r) => matches!(r.st, Heat::Count(_) | Heat::Run),
            Kind::Glass(g) => matches!(g.st, Blow::Work | Blow::Show(_)),
        }
    }
    pub fn paused(&self) -> bool {
        self.pause.is_some()
    }
    /// Which screen is up, for tests and screenshots.
    pub fn debug(&self) -> &'static str {
        match &self.kind {
            Kind::Fish(f) => match f.st {
                Cast::Book => "book",
                Cast::Lure => "lure",
                Cast::Nibble(..) => "nibble",
                Cast::Bite(..) => "bite",
                Cast::Reel { .. } => "reel",
                Cast::Card(..) => "card",
                Cast::Slip(_) => "slip",
                Cast::Meet(_) => "meet",
            },
            Kind::Race(r) => match r.st {
                Heat::Pick => "pick",
                Heat::Count(_) => "count",
                Heat::Run => "run",
                Heat::Done(..) => "done",
            },
            Kind::Glass(g) => match g.st {
                Blow::Bench => "bench",
                Blow::Work => "work",
                Blow::Show(_) => "show",
                Blow::Card(..) => "card",
            },
        }
    }

    pub fn tick(&mut self, p: &Pad, v: &mut Village, r: &mut Rng, s: &mut Synth) -> Vec<Gain> {
        // A moment's grace, so the press that ended one screen can't also answer the next.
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
            } else if p.hit(Pad::A) {
                let go = *c == 1;
                self.pause = None;
                s.sfx(Sfx::Ok);
                if go {
                    return vec![Gain::Leave];
                }
            }
            return vec![];
        }
        let busy = self.busy();
        if p.hit(Pad::B | Pad::START | Pad::SELECT) {
            if let Kind::Fish(Fishing { st: st @ Cast::Meet(_), .. }) = &mut self.kind {
                *st = Cast::Book;
                s.sfx(Sfx::Splash);
                self.hush = 12;
                return vec![];
            }
            if busy {
                self.pause = Some(0);
                s.sfx(Sfx::Ok);
                return vec![];
            }
            s.sfx(Sfx::Back);
            return vec![Gain::Leave];
        }
        let out = match &mut self.kind {
            Kind::Fish(f) => f.tick(p, v, r, s),
            Kind::Race(g) => g.tick(p, v, r, s),
            Kind::Glass(g) => g.tick(p, v, r, s),
        };
        if busy != self.busy() {
            self.hush = 12;
        }
        out
    }
    pub fn draw(&self, c: &mut Canvas, v: &Village, hero: &Sprite, t: u64) {
        let t = t as i32;
        match &self.kind {
            Kind::Fish(f) => f.draw(c, v, hero, t),
            Kind::Race(r) => r.draw(c, v, t),
            Kind::Glass(g) => g.draw(c, v, t),
        }
        if let Some(cur) = self.pause {
            c.fade(INK, 0.35);
            c.panel(100, 88, 120, 60);
            for (i, s) in ["Keep going", "Pack up"].iter().enumerate() {
                let y = 100 + i as i32 * 20;
                if i == cur {
                    c.select(106, y - 4, 108, 18);
                }
                c.text_center(160, y, s, if i == cur { AMBER } else { CREAM });
            }
        }
    }
    /// What a sensible player would press now. The tests play through this, late or on time.
    pub fn coach(&self) -> u16 {
        match &self.kind {
            Kind::Fish(f) => f.coach(),
            Kind::Race(r) => r.coach(),
            Kind::Glass(g) => g.coach(),
        }
    }
}

/// Coins for a round, or a word about why there are none.
fn purse(paid: bool, coins: i32, more: Option<&str>) -> String {
    if !paid {
        return "The purse is empty for today. Still fun!".into();
    }
    match more {
        Some(m) => format!("{coins} coins and {m}"),
        None => format!("{coins} coins"),
    }
}
fn page(c: &mut Canvas, title: &str) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 8, title, AMBER);
}
fn secs(f: i32) -> String {
    format!("{}.{:02}", f / 60, f % 60 * 100 / 60)
}

// ---------------------------------------------------------------------------- fishing
pub struct Catch {
    pub name: &'static str,
    mm: (i32, i32),
    coins: i32,
    weight: u32,
    depth: f32,
    vigour: f32,
    col: [u32; 2],
    shape: u8,
}
const fn f(
    name: &'static str,
    mm: (i32, i32),
    coins: i32,
    weight: u32,
    depth: f32,
    vigour: f32,
    col: [u32; 2],
    shape: u8,
) -> Catch {
    Catch { name, mm, coins, weight, depth, vigour, col, shape }
}
/// Five to a place, commonest first. Shapes: 0 slim, 1 round, 2 long, 3 flat.
#[rustfmt::skip]
pub const CATCHES: [Catch; 15] = [
    f("Wick Minnow", (40, 90), 4, 34, 0.15, 0.3, [0xf0c060, 0xfff0b0], 0),
    f("Button Carp", (120, 260), 5, 28, 0.4, 0.5, [0xd08a50, 0xf4c890], 1),
    f("Mudwhisker", (200, 420), 7, 20, 0.85, 0.7, [0x7a6a58, 0xb8a080], 2),
    f("Willow Tench", (180, 380), 7, 14, 0.6, 0.7, [0x5f9a68, 0xb0d890], 1),
    f("The Mayor", (520, 780), 16, 5, 0.9, 1.3, [0x4a5a88, 0xf0d070], 1),
    f("Tin Herring", (150, 290), 9, 34, 0.2, 0.5, [0x98b4c8, 0xe8f4fc], 0),
    f("Bellfish", (180, 340), 10, 26, 0.45, 0.6, [0xe0a848, 0xfff0a0], 1),
    f("Rope Eel", (500, 980), 13, 20, 0.8, 0.9, [0x8a6a50, 0xd8b088], 2),
    f("Moonplaice", (240, 460), 14, 14, 0.95, 0.8, [0xb0a8d8, 0xf4f0ff], 3),
    f("Lantern Cod", (600, 1150), 28, 5, 0.75, 1.4, [0x3f7a80, 0xffe08a], 1),
    f("Sailback", (260, 480), 15, 34, 0.15, 0.7, [0x4a88c8, 0xb8e0f8], 0),
    f("Quilt Ray", (400, 820), 17, 24, 0.9, 0.9, [0xb06a88, 0xf0c0c8], 3),
    f("Kettle Puffer", (180, 360), 17, 22, 0.5, 0.8, [0xd87848, 0xffe0b0], 1),
    f("Glass Pike", (560, 1080), 22, 14, 0.65, 1.2, [0x78c8b8, 0xe0fff4], 2),
    f("Old Fathom", (1400, 2300), 45, 5, 0.95, 1.6, [0x3a3f78, 0xa0d8ff], 1),
];
struct Water {
    name: &'static str,
    kin: &'static [u16],
    lvls: (u8, u8),
    sea: [u32; 3],
}
const WATERS: [Water; 3] = [
    Water {
        name: "Wickhollow pond",
        kin: &[10, 59, 110],
        lvls: (3, 5),
        sea: [0x5aa8c8, 0x2f6f90, 0x8a7a50],
    },
    Water {
        name: "Saltspire pier",
        kin: &[20, 149, 144, 153],
        lvls: (13, 16),
        sea: [0x4a90c8, 0x20508a, 0xd8b880],
    },
    Water {
        name: "Low Harbour jetty",
        kin: &[152, 151, 81],
        lvls: (24, 27),
        sea: [0x3f78b0, 0x1a3568, 0x9a88a0],
    },
];
/// Marks a swimmer that is a wild kin rather than a fish.
const KIN: usize = 5;
const HOOK_X: f32 = 166.0;
const TOP: f32 = 96.0;
const DEEP: f32 = 182.0;

struct Swim {
    kind: usize,
    mm: i32,
    x: f32,
    y: f32,
    v: f32,
    heed: i32,
    shy: i32,
}
enum Cast {
    Book,
    Lure,
    /// The swimmer at the hook, and how long until it bites or loses interest.
    Nibble(usize, i32),
    Bite(usize, i32),
    Reel {
        kind: usize,
        mm: i32,
        far: f32,
        tense: f32,
        hot: i32,
        beat: i32,
    },
    /// Landed: fish, size, whether it is a record, and what it earned.
    Card(usize, i32, bool, String),
    Slip(i32),
    Meet(Kin),
}
struct Fishing {
    place: usize,
    wild: bool,
    gentle: bool,
    hook: f32,
    shoal: Vec<Swim>,
    st: Cast,
    t: i32,
}

/// Beats of a pull: calm, then a warning, then the tug itself.
const WARN: i32 = 50;
fn tug(kind: usize, beat: i32, vigour: f32) -> (bool, bool) {
    let (calm, pull) = (150 - (vigour * 30.0) as i32 + kind as i32 * 3, 40 + (vigour * 30.0) as i32);
    let b = beat % (calm + WARN + pull);
    ((calm..calm + WARN).contains(&b), b >= calm + WARN)
}

impl Fishing {
    fn new(place: usize, wild: bool, gentle: bool) -> Self {
        Fishing { place, wild, gentle, hook: TOP + 20.0, shoal: vec![], st: Cast::Book, t: 0 }
    }
    fn fish(&self, kind: usize) -> &'static Catch {
        &CATCHES[self.place * 5 + kind.min(4)]
    }
    fn vigour(&self, kind: usize) -> f32 {
        if kind == KIN {
            1.0
        } else {
            self.fish(kind).vigour
        }
    }
    fn spawn(&self, r: &mut Rng, anywhere: bool) -> Swim {
        let kin = self.wild && !self.shoal.iter().any(|s| s.kind == KIN) && r.pct(5);
        let mut n = r.below(CATCHES[self.place * 5..self.place * 5 + 5].iter().map(|c| c.weight).sum());
        let kind = if kin {
            KIN
        } else {
            (0..5)
                .find(|&k| {
                    let w = self.fish(k).weight;
                    if n < w {
                        true
                    } else {
                        n -= w;
                        false
                    }
                })
                .unwrap_or(0)
        };
        let mm = {
            let (a, b) = self.fish(kind).mm;
            a + (r.below((b - a) as u32 + 1) + r.below((b - a) as u32 + 1)) as i32 / 2
        };
        let depth = if kin {
            0.2 + r.below(70) as f32 / 100.0
        } else {
            (self.fish(kind).depth + (r.below(30) as f32 - 15.0) / 100.0).clamp(0.05, 1.0)
        };
        let v = (0.35 + r.below(40) as f32 / 100.0) * if r.pct(50) { 1.0 } else { -1.0 };
        let x = if anywhere {
            r.below(320) as f32
        } else if v > 0.0 {
            -24.0
        } else {
            344.0
        };
        Swim {
            kind,
            mm,
            x,
            y: TOP + depth * (DEEP - TOP),
            v,
            heed: 0,
            shy: if anywhere { 60 } else { 0 },
        }
    }
    fn tick(&mut self, p: &Pad, v: &mut Village, r: &mut Rng, s: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        if self.shoal.is_empty() {
            for _ in 0..6 {
                let f = self.spawn(r, true);
                self.shoal.push(f);
            }
        }
        let held = match self.st {
            Cast::Nibble(i, _) | Cast::Bite(i, _) => i,
            _ => 99,
        };
        for i in 0..self.shoal.len() {
            let f = &mut self.shoal[i];
            f.shy = (f.shy - 1).max(0);
            if i == held {
                let to = HOOK_X - f.v.signum() * 13.0;
                f.x += (to - f.x) * 0.06;
                f.y += (self.hook - f.y) * 0.08;
                continue;
            }
            f.x += f.v * if f.shy > 0 { 1.6 } else { 1.0 };
            if !(-30.0..350.0).contains(&f.x) {
                self.shoal[i] = self.spawn(r, false);
            }
        }
        match &mut self.st {
            Cast::Book => {
                if p.hit(Pad::A) {
                    self.st = Cast::Lure;
                    s.sfx(Sfx::Splash);
                }
            }
            Cast::Lure => {
                if p.held(Pad::UP) {
                    self.hook = (self.hook - 1.0).max(TOP);
                }
                if p.held(Pad::DOWN) {
                    self.hook = (self.hook + 1.0).min(DEEP);
                }
                for i in 0..self.shoal.len() {
                    let f = &mut self.shoal[i];
                    if f.shy > 0 || (f.x - HOOK_X).abs() > 32.0 || (f.y - self.hook).abs() > 13.0 {
                        f.heed = 0;
                        continue;
                    }
                    f.heed += 1;
                    if f.heed > 24 {
                        s.sfx(Sfx::Blip);
                        self.st = Cast::Nibble(i, 60 + r.below(70) as i32);
                        break;
                    }
                }
            }
            Cast::Nibble(i, left) => {
                let i = *i;
                *left -= 1;
                if p.hit(Pad::A) {
                    self.spook(i);
                    s.sfx(Sfx::Splash);
                } else if *left <= 0 {
                    s.sfx(Sfx::Alert);
                    self.st = Cast::Bite(i, if self.gentle { 260 } else { 170 });
                }
            }
            Cast::Bite(i, left) => {
                let i = *i;
                *left -= 1;
                if p.hit(Pad::A) {
                    s.sfx(Sfx::Splash);
                    let f = &self.shoal[i];
                    self.st = Cast::Reel { kind: f.kind, mm: f.mm, far: 100.0, tense: 20.0, hot: 0, beat: 0 };
                } else if *left <= 0 {
                    self.spook(i);
                    s.sfx(Sfx::Splash);
                }
            }
            Cast::Reel { kind, mm, far, tense, hot, beat } => {
                let vig = if *kind == KIN { 1.0 } else { CATCHES[self.place * 5 + *kind].vigour };
                let (warn, pull) = tug(*kind, *beat, vig);
                *beat += 1;
                if warn && !tug(*kind, *beat - 2, vig).0 {
                    s.sfx(Sfx::Flicker);
                }
                let soft = if self.gentle { 0.65 } else { 1.0 };
                if p.held(Pad::A) {
                    *far -= if pull { 0.12 } else { 0.42 };
                    *tense += soft * if pull { 1.3 + vig * 0.4 } else { 0.45 };
                    if *beat % 12 == 0 {
                        s.sfx(Sfx::Reel);
                    }
                } else {
                    *tense -= 1.1;
                    if pull {
                        *far = (*far + 0.06 * vig).min(100.0);
                    }
                }
                *tense = tense.clamp(0.0, 100.0);
                *hot = if *tense >= 100.0 { *hot + 1 } else { 0 };
                let (kind, mm) = (*kind, *mm);
                if *hot > 50 {
                    s.sfx(Sfx::Splash);
                    self.shoal.retain(|f| f.kind != kind || f.mm != mm);
                    let f = self.spawn(r, false);
                    self.shoal.push(f);
                    self.st = Cast::Slip(110);
                } else if *far <= 0.0 {
                    self.shoal.clear();
                    if kind == KIN {
                        let w = &WATERS[self.place];
                        s.sfx(Sfx::Catch);
                        self.st = Cast::Meet(Kin::wild(
                            w.kin[r.below(w.kin.len() as u32) as usize],
                            w.lvls.0 + r.below((w.lvls.1 - w.lvls.0 + 1) as u32) as u8,
                            r,
                        ));
                        return vec![];
                    }
                    let best = &mut v.fish[self.place * 5 + kind];
                    let new = mm > *best;
                    *best = mm.max(*best);
                    s.sfx(if new { Sfx::Catch } else { Sfx::Level });
                    let (paid, mut out) = (v.claim(FISH), vec![]);
                    let mat = [0, 2, 2][self.place];
                    let extra = paid && r.pct(35);
                    let coins = self.fish(kind).coins;
                    if paid {
                        out.push(Gain::Coins(coins));
                    }
                    if extra {
                        out.push(Gain::Mat(mat));
                    }
                    out.push(Gain::Save);
                    self.st = Cast::Card(kind, mm, new, purse(paid, coins, extra.then(|| a(MATS[mat])).as_deref()));
                    return out;
                }
            }
            Cast::Slip(t) => {
                *t -= 1;
                if *t <= 0 {
                    self.st = Cast::Lure;
                }
            }
            Cast::Card(..) => {
                if p.hit(Pad::A) {
                    self.hook = TOP + 20.0;
                    self.st = Cast::Lure;
                    s.sfx(Sfx::Splash);
                }
            }
            Cast::Meet(k) => {
                if p.hit(Pad::A) {
                    return vec![Gain::Wild(k.clone())];
                }
            }
        }
        vec![]
    }
    fn spook(&mut self, i: usize) {
        let f = &mut self.shoal[i];
        f.shy = 200;
        f.heed = 0;
        self.st = Cast::Lure;
    }
    fn coach(&self) -> u16 {
        match &self.st {
            Cast::Lure => {
                // Go to the depth of whichever fish is due at the hook soonest.
                let due = |f: &Swim| {
                    let d = (HOOK_X - f.x) * f.v.signum();
                    if d < -20.0 || f.shy > 0 {
                        9999.0
                    } else {
                        d / f.v.abs()
                    }
                };
                let Some(f) = self.shoal.iter().min_by(|a, b| due(a).total_cmp(&due(b))) else {
                    return 0;
                };
                if f.y < self.hook - 5.0 {
                    Pad::UP
                } else if f.y > self.hook + 5.0 {
                    Pad::DOWN
                } else {
                    0
                }
            }
            Cast::Reel { kind, tense, beat, .. } => {
                let (w, p) = tug(*kind, *beat, self.vigour(*kind));
                if !w && !p && *tense < 62.0 {
                    Pad::A
                } else {
                    0
                }
            }
            Cast::Nibble(..) | Cast::Slip(_) => 0,
            Cast::Meet(_) => {
                if self.t % 8 < 4 {
                    Pad::B
                } else {
                    0
                }
            }
            _ => {
                if self.t % 8 < 4 {
                    Pad::A
                } else {
                    0
                }
            }
        }
    }

    fn draw(&self, c: &mut Canvas, v: &Village, hero: &Sprite, t: i32) {
        let w = &WATERS[self.place];
        if let Cast::Book = self.st {
            page(c, w.name);
            c.text_right(308, 8, &format!("Paid today {}/{}", v.paid(FISH), PAID[FISH]), CREAM);
            c.panel(8, 24, 304, 176);
            for k in 0..5 {
                let (fish, y, mm) = (self.fish(k), 34 + k as i32 * 32, v.fish[self.place * 5 + k]);
                c.rounded(20 * RES, y * RES, 52 * RES, 26 * RES, 8, mix(w.sea[0], w.sea[1], 0.6));
                draw_fish(
                    c,
                    46,
                    y + 13,
                    34,
                    fish,
                    false,
                    t / 16 + k as i32,
                    if mm > 0 { None } else { Some(0x1c2850) },
                );
                c.text(
                    84,
                    y + 4,
                    if mm > 0 { fish.name } else { "Not measured yet" },
                    if mm > 0 { CREAM } else { DIM },
                );
                c.text(84, y + 16, ["Often about", "Often about", "Now and then", "Now and then", "Very rare"][k], DIM);
                if mm > 0 {
                    c.text_right(298, y + 9, &size(mm), AMBER);
                }
            }
            c.text(12, 210, "They go back in the water once they're measured.", CREAM);
            c.text(12, 224, "A: cast   B: home", DIM);
            return;
        }
        // Sky, far shore, water in bands, and the bed.
        for i in 0..11 {
            c.rect(0, i * 7, W, 7, mix(0x8fd0ec, 0xfbe8c8, i as f32 / 11.0));
        }
        if self.place == 0 {
            for i in 0..12 {
                c.ellipse(i * 30 + 8, 78, 20, 14 + i * 7 % 9, if i % 2 == 0 { 0x4f9a68 } else { 0x5faa70 }, 1.0);
            }
        } else {
            c.ellipse(250, 80, 60, 16, 0x7a9ab0, 1.0);
            c.ellipse(196, 81, 34, 9, 0x8aa8bc, 1.0);
        }
        c.ellipse(276, 22, 10, 10, 0xfff6d0, 1.0);
        c.ellipse(276, 22, 15, 15, 0xfff6d0, 0.25);
        for i in 0..16 {
            c.rect(0, 78 + i * 8, W, 8, mix(w.sea[0], w.sea[1], i as f32 / 15.0));
        }
        for x in 0..PW / 4 {
            let a = (x as f32 * 0.09 + t as f32 * 0.05).sin() * 2.0;
            c.fine(x * 4, 78 * RES - 1 + a as i32, 4, 4, 0xd8f4f8);
        }
        for i in 0..6 {
            let x = (i * 67 + t / 9) % 360 - 40;
            for k in 0..5 {
                c.fine(
                    (x - k * 4) * RES,
                    (86 + k * 9) * RES,
                    20,
                    18,
                    mix(mix(w.sea[0], w.sea[1], (8 + k * 9) as f32 / 126.0), 0xffffff, 0.07),
                );
            }
        }
        c.ellipse(80, 202, 130, 12, w.sea[2], 1.0);
        c.ellipse(260, 204, 110, 13, mix(w.sea[2], INK, 0.15), 1.0);
        for i in 0..9 {
            let (x, sway) = (i * 41 + 12, ((t + i * 40) as f32 * 0.03).sin());
            for k in 0..14 {
                c.fine(
                    x * RES + (sway * k as f32 * 0.5) as i32,
                    (198 - k * 2) * RES,
                    5 - k / 4,
                    4,
                    if i % 3 == 0 { 0xa85a78 } else { 0x3f8a68 },
                );
            }
        }
        for i in 0..5 {
            let y = 190 - (t / 2 + i * 37) % 105;
            c.ellipse(60 + i * 52 + (t / 14 + i) % 3, y, 1, 1, 0xd8f4f8, 0.7);
        }
        // Pier, angler, rod and line.
        for x in [18, 64, 100] {
            c.rect(x, 74, 6, 60, 0x5f4030);
            c.rect(x + 1, 74, 2, 60, 0x8a6048);
        }
        c.rect(0, 66, 112, 9, 0x5f4030);
        c.rect(0, 66, 112, 7, 0xb0825a);
        c.rect(0, 66, 112, 1, 0xd8ae80);
        for x in 0..9 {
            c.rect(x * 13 + 4, 67, 1, 6, 0x7a5540);
        }
        c.ellipse(91, 66, 8, 2, INK, 0.3);
        c.blit(hero, 79, 43, false);
        let (bend, reeling) = if let Cast::Reel { tense, .. } = self.st {
            (tense as i32 / 8, true)
        } else {
            (0, false)
        };
        let tip = (HOOK_X as i32 - 4 - bend / 2, 30 + bend);
        for i in 0..=60 {
            let k = i as f32 / 60.0;
            let (x, y) = (98.0 + (tip.0 - 98) as f32 * k, 58.0 + (tip.1 - 58) as f32 * k.powf(0.8));
            c.fine(
                (x * 2.0) as i32,
                (y * 2.0) as i32,
                4 - i / 25,
                4 - i / 25,
                if i < 14 { 0x6d4a35 } else { 0xc89058 },
            );
        }
        let hot = matches!(self.st, Cast::Reel { tense, .. } if tense > 72.0);
        let (hx, hy) = match &self.st {
            Cast::Reel { far, beat, kind, .. } => {
                let (_, pull) = tug(*kind, *beat, self.vigour(*kind));
                let shake = if pull {
                    ((t as f32) * 0.8).sin() * 4.0
                } else {
                    ((t as f32) * 0.1).sin() * 2.0
                };
                ((HOOK_X + shake + far * 0.35) as i32, (84.0 + (self.hook - 84.0) * far / 100.0) as i32)
            }
            Cast::Card(..) | Cast::Meet(_) | Cast::Slip(_) => (HOOK_X as i32, 72),
            _ => (HOOK_X as i32, self.hook as i32),
        };
        for i in 0..=80 {
            let k = i as f32 / 80.0;
            c.fine(
                ((tip.0 as f32 + (hx - tip.0) as f32 * k) * 2.0) as i32,
                ((tip.1 as f32 + (hy - tip.1) as f32 * k) * 2.0) as i32,
                2,
                3,
                if hot && t / 6 % 2 == 0 { RED } else { 0xf4f0f8 },
            );
        }
        if !reeling {
            let dip = if matches!(self.st, Cast::Bite(..)) { 5 + (t / 5) % 3 } else { (t / 24) % 2 };
            c.ellipse(HOOK_X as i32, 76 + dip, 3, 3, INK, 1.0);
            c.ellipse(HOOK_X as i32, 75 + dip, 2, 2, RED, 1.0);
            c.ellipse(HOOK_X as i32, 77 + dip, 2, 1, CREAM, 1.0);
            c.ellipse(hx, hy + 2, 9, 8, 0xffe08a, 0.22);
            c.ellipse(hx, hy + 2, 3, 3, INK, 1.0);
            c.ellipse(hx, hy + 2, 2, 2, 0xffd86a, 1.0);
        }
        for f in &self.shoal {
            if let Cast::Reel { kind, mm, .. } = self.st {
                if f.kind == kind && f.mm == mm {
                    continue;
                }
            }
            let deep = mix(w.sea[1], INK, 0.35);
            if f.kind == KIN {
                c.ellipse(f.x as i32, f.y as i32, 15, 10, 0xffe9a0, 0.22 + 0.08 * (t as f32 * 0.08).sin());
            }
            draw_fish(c, f.x as i32, f.y as i32, length(f), self.fish(f.kind), f.v < 0.0, t / 8, Some(deep));
        }
        if let Cast::Reel { kind, mm, .. } = self.st {
            if kind == KIN {
                c.ellipse(hx, hy + 4, 16, 12, 0xffe9a0, 0.4);
            }
            let l = length(&Swim { kind, mm, x: 0.0, y: 0.0, v: 0.0, heed: 0, shy: 0 });
            draw_fish(c, hx, hy + 4, l, self.fish(kind), true, t / 4, Some(mix(w.sea[1], INK, 0.45)));
        }
        if let Cast::Nibble(..) | Cast::Bite(..) = self.st {
            let bite = matches!(self.st, Cast::Bite(..));
            c.panel(HOOK_X as i32 + 12, 78 - if bite { (t / 5) % 3 } else { 0 }, 22, 20);
            c.text_center(
                HOOK_X as i32 + 23,
                84 - if bite { (t / 5) % 3 } else { 0 },
                if bite { "!" } else { ".." },
                if bite { AMBER } else { CREAM },
            );
        }
        c.panel(2, 200, W - 4, 38);
        match &self.st {
            Cast::Reel { far, tense, kind, beat, .. } => {
                let (warn, pull) = tug(*kind, *beat, self.vigour(*kind));
                c.text(12, 208, "Line", CREAM);
                c.bar(
                    52,
                    210,
                    96,
                    tense / 100.0,
                    if *tense > 72.0 {
                        RED
                    } else if *tense > 45.0 {
                        0xf2b63c
                    } else {
                        0x6fcf6a
                    },
                );
                c.text(162, 208, "Reeled in", CREAM);
                c.bar(222, 210, 82, 1.0 - far / 100.0, 0x7fc8f0);
                let (s, col) = if pull {
                    ("It's pulling! Let it run.", RED)
                } else if warn {
                    ("Easy... it's about to pull.", AMBER)
                } else if *tense > 72.0 {
                    ("Let go of A and rest the line.", AMBER)
                } else {
                    ("Hold A to reel.", CREAM)
                };
                c.text(12, 222, s, col);
            }
            st => {
                let (a, b) = match st {
                    Cast::Nibble(..) => ("Something is having a look.", "Wait for the tug..."),
                    Cast::Bite(..) => ("A bite!", "Press A!"),
                    Cast::Slip(_) => ("It slipped off, quite unharmed.", "Rest the line when it turns red."),
                    _ => ("Up and Down: move the hook near a fish.", "B: pack up"),
                };
                c.text(12, 207, a, if matches!(st, Cast::Bite(..)) { AMBER } else { CREAM });
                c.text(12, 222, b, if matches!(st, Cast::Bite(..)) { AMBER } else { DIM });
            }
        }
        match &self.st {
            Cast::Card(k, mm, new, s) => {
                let fish = self.fish(*k);
                c.panel(50, 70, 220, 122);
                c.rounded(110 * RES, 80 * RES, 100 * RES, 40 * RES, 10, mix(w.sea[0], w.sea[1], 0.5));
                draw_fish(c, 160, 100, 72, fish, false, t / 12, None);
                c.text_center(160, 126, fish.name, AMBER);
                c.text_center(160, 141, &format!("{}{}", size(*mm), if *new { "   New best!" } else { "" }), CREAM);
                c.text_center(160, 156, s, CREAM);
                c.text_center(160, 173, "A: cast again   B: home", DIM);
            }
            Cast::Meet(k) => {
                c.panel(50, 66, 220, 126);
                c.blit(&kin::art::finish(k.sp as usize, 60, k.gild), 130, 72 + (t / 20) % 2, false);
                c.text_center(160, 140, &format!("It's {}, a wild kin! Lv{}", k.name(), k.lvl), AMBER);
                c.text_center(160, 155, "It looks at your lantern.", CREAM);
                c.text_center(160, 172, "A: meet it   B: wave goodbye", DIM);
            }
            _ => {}
        }
    }
}
fn size(mm: i32) -> String {
    format!("{}.{} cm", mm / 10, mm % 10)
}
fn length(f: &Swim) -> i32 {
    if f.kind == KIN {
        26
    } else {
        (14.0 + (f.mm as f32).sqrt() * 0.75) as i32
    }
}
/// A fish `len` units long, centred. `flat` draws it as a plain shadow.
#[allow(clippy::too_many_arguments)]
fn draw_fish(c: &mut Canvas, x: i32, y: i32, len: i32, f: &Catch, left: bool, wag: i32, flat: Option<u32>) {
    let l = len * RES;
    let thick = [0.17, 0.30, 0.10, 0.20][f.shape as usize] * l as f32;
    let (cx, cy) = (x * RES, y * RES);
    let sw = [0, 1, 0, -1][wag.rem_euclid(4) as usize] as f32 * 0.06 * l as f32;
    for pass in 0..2 {
        if pass == 0 && flat.is_some() {
            continue;
        }
        let o = if pass == 0 { 2 } else { 0 };
        for i in -o..l + o {
            let u = i as f32 / l as f32; // 0 at the nose, 1 at the tail
            let (half, off) = if u < 0.76 {
                let k = (u / 0.76).clamp(0.0, 1.0);
                (
                    (thick * (k.powf(0.55) * (1.0 - k).powf(0.7) * 1.75)).max(if u > 0.1 {
                        l as f32 * 0.025
                    } else {
                        0.5
                    }),
                    if f.shape == 2 { (u * 9.0 + wag as f32).sin() * thick * 0.35 } else { 0.0 },
                )
            } else {
                ((u - 0.74).min(0.24) * l as f32 * if f.shape == 2 { 0.4 } else { 0.85 }, sw * (u - 0.76) * 4.0)
            };
            // A back fin for all but the flat ones.
            let fin = if f.shape != 3 && (0.28..0.55).contains(&u) {
                (u - 0.28) * l as f32 * 0.3
            } else {
                0.0
            };
            let (h, up) = (half as i32 + o, (half + fin) as i32 + o);
            let px = if left { cx - l / 2 + i } else { cx + l / 2 - i };
            let top = cy + off as i32 - up;
            if pass == 0 {
                c.fine(px, top, 1, h + up + 1, INK);
                continue;
            }
            if let Some(col) = flat {
                c.fine(px, top, 1, h + up + 1, col);
                continue;
            }
            let base = if u > 0.76 || fin > 0.0 && f.shape == 1 && (i / 3) % 4 == 0 {
                ramp(f.col[0], 1)
            } else {
                f.col[0]
            };
            c.fine(px, top, 1, h + up + 1, base);
            if u < 0.76 {
                c.fine(px, cy + off as i32 + h / 4, 1, h - h / 4 + 1, f.col[1]);
                c.fine(px, cy + off as i32 - half as i32, 1, (half * 0.35) as i32, ramp(f.col[0], 3));
                if (i / (l / 9).max(1)) % 2 == 0 && u > 0.26 {
                    c.fine(px, cy + off as i32 - h / 2, 1, (h / 2).max(1), mix(f.col[0], INK, 0.18));
                }
            }
        }
    }
    let ex = if left { cx - l / 2 + l / 7 } else { cx + l / 2 - l / 7 };
    if flat.is_none() {
        c.rounded(ex - 3, cy - 5, 7, 7, 3, 0xffffff);
        c.fine(ex - 1, cy - 3, 3, 4, INK);
    }
}

// ---------------------------------------------------------------------------- the Lily Dash
/// Ground: grass, water, reeds, stones, breeze, lamplight, shade.
#[rustfmt::skip]
pub const COURSES: [(&str, [&str; 3], i32); 3] = [
    ("Reed Cup", ["ggwwgrrglggssgbbgg", "ggglllggbbgddddggg", "ggssggbbggwwgrrllg"], 20),
    ("Lily Cup", ["ggwwgssddgbbgrrlgg", "gglgrrgbbwwgddgsgg", "ggbbdgllgssrrgwwgg"], 28),
    ("Moon Cup", ["gwwddbbgssllrrwwgg", "gssrrwwlgbbddssllg", "gbbllssrrwwgbbddrg"], 36),
];
const SEG: f32 = 116.0;
const GROUND: [(char, &str, u32); 7] = [
    ('g', "Grass", 0x7cba5c),
    ('w', "Water", 0x4a90c8),
    ('r', "Reeds", 0x3f8a56),
    ('s', "Stones", 0x9a8f98),
    ('b', "Breeze", 0xa8dcd8),
    ('l', "Lamplight", 0xf0c060),
    ('d', "Shade", 0x5a5088),
];
/// How quickly a kin crosses a kind of ground.
pub fn footing(ty: [Ty; 2], g: char) -> f32 {
    let own = |t: Ty| match t {
        Ty::Tide => 'w',
        Ty::Moss => 'r',
        Ty::Stone => 's',
        Ty::Gale => 'b',
        Ty::Ember | Ty::Spark | Ty::Glow => 'l',
        Ty::Gloom => 'd',
        Ty::Plain => 'g',
    };
    if own(ty[0]) == g || own(ty[1]) == g {
        if g == 'g' {
            1.15
        } else {
            1.24
        }
    } else if g == 'g' {
        1.0
    } else {
        0.74
    }
}
struct Runner {
    sp: usize,
    gild: bool,
    ty: [Ty; 2],
    pace: f32,
    push: f32,
    wind: f32,
    tank: f32,
    x: f32,
    lane: i32,
    y: f32,
    puff: i32,
    sprint: bool,
    seg: i32,
    wit: u32,
    done: i32,
}
/// Speed, sprint and breath from a kin's own stats, weighed against each other so any level can race.
pub fn gait(k: &Kin) -> (f32, f32, f32) {
    let v = [k.stat(0) as f32, k.stat(1) as f32, k.stat(2) as f32, k.max_hp() as f32 * 0.6];
    let mean = v.iter().sum::<f32>() / 4.0;
    let q = |x: f32| (x / mean).clamp(0.6, 1.5) - 1.0;
    (1.16 * (1.0 + q(v[2]) * 0.12), 1.34 + q(v[0]) * 0.22, 72.0 * (1.0 + (q(v[1]) + q(v[3])) * 0.45))
}
impl Runner {
    fn new(k: &Kin, lane: i32, wit: u32, scale: f32) -> Self {
        let (pace, push, wind) = gait(k);
        Runner {
            sp: k.sp as usize,
            gild: k.gild,
            ty: k.species().types(),
            pace: pace * scale,
            push,
            wind,
            tank: wind,
            x: 0.0,
            lane,
            y: lane as f32,
            puff: 0,
            sprint: false,
            seg: -1,
            wit,
            done: 0,
        }
    }
    fn on(&self, cup: usize) -> char {
        ground(cup, self.lane, self.x)
    }
    fn run(&mut self, cup: usize, t: i32) {
        self.y += (self.lane as f32 - self.y).clamp(-0.08, 0.08);
        if self.done > 0 {
            self.x += self.pace;
            return;
        }
        let foot = footing(self.ty, self.on(cup));
        self.puff = (self.puff - 1).max(0);
        let go = self.sprint && self.puff == 0 && self.tank > 0.0;
        if go {
            self.tank -= if foot > 1.05 {
                0.34
            } else if foot < 0.9 {
                0.85
            } else {
                0.5
            };
            if self.tank <= 0.0 {
                self.puff = 70;
            }
        } else {
            self.tank = (self.tank + 0.13).min(self.wind);
        }
        self.x += self.pace
            * foot
            * if go {
                self.push
            } else if self.puff > 0 {
                0.8
            } else {
                1.0
            };
        if self.x >= finish() {
            self.done = t;
        }
    }
}
fn ground(cup: usize, lane: i32, x: f32) -> char {
    let row = COURSES[cup].1[lane.clamp(0, 2) as usize].as_bytes();
    row[((x / SEG).max(0.0) as usize).min(row.len() - 1)] as char
}
fn finish() -> f32 {
    (COURSES[0].1[0].len() - 1) as f32 * SEG
}
/// Glow motes sit in the same places every time, so a course can be learned.
fn motes(cup: usize) -> impl Iterator<Item = (i32, f32)> {
    (1..8).map(move |i| ((i * (cup as i32 + 2) + cup as i32) % 3, (i as f32 * 2.0 + 0.55) * SEG))
}

enum Heat {
    Pick,
    Count(i32),
    Run,
    Done(i32, bool, String),
}
struct Race {
    kin: Vec<Kin>,
    gentle: bool,
    cur: usize,
    cup: usize,
    st: Heat,
    run: Vec<Runner>,
    eaten: u32,
    t: i32,
}

impl Race {
    fn new(kin: Vec<Kin>, gentle: bool) -> Self {
        Race { kin, gentle, cur: 0, cup: 0, st: Heat::Pick, run: vec![], eaten: 0, t: 0 }
    }
    fn start(&mut self, r: &mut Rng) {
        let me = &self.kin[self.cur];
        self.run = vec![Runner::new(me, 1, 0, 1.0)];
        let field: [&[u16]; 3] = [&[6, 10, 40, 59, 26], &[110, 22, 41, 60, 20, 68], &[149, 146, 60, 18, 31, 41]];
        let mut pool = field[self.cup].to_vec();
        for i in 0..3 {
            let sp = pool.remove(r.below(pool.len() as u32) as usize);
            let scale = [0.94, 0.965, 0.935][self.cup]
                * if self.gentle { 0.95 } else { 1.0 }
                * (0.985 + r.below(31) as f32 / 1000.0);
            self.run.push(Runner::new(&Kin::new(sp, me.lvl), i, [40, 55, 60][self.cup], scale));
        }
        (self.st, self.eaten, self.t) = (Heat::Count(150), 0, 0);
    }
    fn place(&self) -> usize {
        1 + self.run[1..]
            .iter()
            .filter(|o| {
                if self.run[0].done > 0 {
                    o.done > 0 && o.done < self.run[0].done
                } else {
                    o.x > self.run[0].x
                }
            })
            .count()
    }
    fn tick(&mut self, p: &Pad, v: &mut Village, r: &mut Rng, s: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        match &mut self.st {
            Heat::Pick => {
                let n = self.kin.len();
                let old = (self.cur, self.cup);
                if p.hit(Pad::DOWN) {
                    self.cur = (self.cur + 1) % n;
                }
                if p.hit(Pad::UP) {
                    self.cur = (self.cur + n - 1) % n;
                }
                let open = (0..3).take_while(|c| *c == 0 || v.wins[c - 1] > 0).count();
                if p.hit(Pad::RIGHT) {
                    if self.cup + 1 < open {
                        self.cup += 1;
                    } else {
                        s.sfx(Sfx::Bump);
                    }
                }
                if p.hit(Pad::LEFT) && self.cup > 0 {
                    self.cup -= 1;
                }
                if old != (self.cur, self.cup) {
                    s.sfx(Sfx::Blip);
                }
                if p.hit(Pad::A) {
                    s.sfx(Sfx::Ok);
                    self.start(r);
                }
            }
            Heat::Count(n) => {
                *n -= 1;
                if *n % 45 == 15 {
                    s.sfx(if *n < 20 { Sfx::Alert } else { Sfx::Blip });
                }
                if p.hit(Pad::UP) {
                    self.run[0].lane = (self.run[0].lane - 1).max(0);
                }
                if p.hit(Pad::DOWN) {
                    self.run[0].lane = (self.run[0].lane + 1).min(2);
                }
                for k in &mut self.run {
                    k.y += (k.lane as f32 - k.y).clamp(-0.08, 0.08);
                }
                if *n <= 0 {
                    self.t = 0;
                    self.st = Heat::Run;
                }
            }
            Heat::Run => {
                let t = self.t;
                let me = &mut self.run[0];
                let was = (me.lane, me.puff);
                if p.hit(Pad::UP) {
                    me.lane = (me.lane - 1).max(0);
                }
                if p.hit(Pad::DOWN) {
                    me.lane = (me.lane + 1).min(2);
                }
                if me.lane != was.0 {
                    s.sfx(Sfx::Blip);
                }
                me.sprint = p.held(Pad::A);
                for (i, (lane, x)) in motes(self.cup).enumerate() {
                    if self.eaten >> i & 1 == 0 && lane == me.lane && (x - me.x).abs() < 10.0 {
                        self.eaten |= 1 << i;
                        me.tank = (me.tank + 26.0).min(me.wind);
                        s.sfx(Sfx::Coin);
                    }
                }
                for k in &mut self.run[1..] {
                    // Rivals look one stretch ahead, and don't always choose well.
                    let seg = ((k.x + 34.0) / SEG) as i32;
                    if seg != k.seg {
                        k.seg = seg;
                        let at = seg as f32 * SEG + 1.0;
                        if r.pct(k.wit) {
                            let ty = k.ty;
                            k.lane = (0..3)
                                .max_by(|a, b| {
                                    let f = |l: i32| {
                                        footing(ty, ground(self.cup, l, at)) - (l - k.lane).abs() as f32 * 0.01
                                    };
                                    f(*a).total_cmp(&f(*b))
                                })
                                .unwrap_or(1);
                        }
                    }
                    let good = footing(k.ty, k.on(self.cup)) >= 1.0;
                    k.sprint = good && if k.sprint { k.tank > 6.0 } else { k.tank > k.wind * 0.55 };
                }
                for k in &mut self.run {
                    k.run(self.cup, t);
                }
                if self.run[0].puff > was.1 {
                    s.sfx(Sfx::Puff);
                }
                if self.run[0].done > 0 {
                    let (place, cup) = (self.place(), self.cup);
                    let new = v.laps[cup] == 0 || t < v.laps[cup];
                    if new {
                        v.laps[cup] = t;
                    }
                    if place == 1 {
                        v.wins[cup] = (v.wins[cup] + 1).min(9999);
                    }
                    s.sfx(if place == 1 { Sfx::Catch } else { Sfx::Level });
                    let paid = v.claim(RACE);
                    let coins = COURSES[cup].2 * [100, 60, 30, 15][place - 1] / 100;
                    let mat = [2, 0, 3][cup];
                    let mut out = vec![];
                    if paid {
                        out.push(Gain::Coins(coins));
                        if place == 1 {
                            out.push(Gain::Mat(mat));
                        }
                    }
                    out.push(Gain::Save);
                    self.st = Heat::Done(
                        place as i32,
                        new,
                        purse(paid, coins, (place == 1).then(|| a(MATS[mat])).as_deref()),
                    );
                    return out;
                }
            }
            Heat::Done(..) => {
                let t = self.t;
                for k in &mut self.run {
                    k.run(self.cup, t);
                }
                if p.hit(Pad::A) {
                    s.sfx(Sfx::Ok);
                    self.st = Heat::Pick;
                }
            }
        }
        vec![]
    }
    fn coach(&self) -> u16 {
        match self.st {
            Heat::Pick => {
                if self.t % 8 < 4 {
                    Pad::A
                } else {
                    0
                }
            }
            Heat::Done(..) => 0,
            _ => {
                let me = &self.run[0];
                let seg = ((me.x + 60.0) / SEG).floor() * SEG + 1.0;
                let score = |l: i32| {
                    footing(me.ty, ground(self.cup, l, seg)) + footing(me.ty, ground(self.cup, l, seg + SEG)) * 0.4
                        - (l - me.lane).abs() as f32 * 0.05
                };
                let to = (0..3).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(1);
                let steer = if self.t % 16 < 6 {
                    if to < me.lane {
                        Pad::UP
                    } else if to > me.lane {
                        Pad::DOWN
                    } else {
                        0
                    }
                } else {
                    0
                };
                let good = footing(me.ty, me.on(self.cup)) >= 1.0;
                steer
                    | if good && if me.sprint { me.tank > 16.0 } else { me.tank > me.wind * 0.5 } {
                        Pad::A
                    } else {
                        0
                    }
            }
        }
    }

    fn draw(&self, c: &mut Canvas, v: &Village, t: i32) {
        if let Heat::Pick = self.st {
            return self.draw_pick(c, v, t);
        }
        let me = &self.run[0];
        let cam = me.x - 84.0;
        // Lake and lanterns behind the course.
        for i in 0..8 {
            c.rect(0, i * 6, W, 6, mix(0x6a78b8, 0xf8c898, i as f32 / 8.0));
        }
        for i in 0..9 {
            let x = (i * 53 - (cam * 0.15) as i32).rem_euclid(420) - 50;
            c.ellipse(x, 50, 34, 11 + i * 5 % 8, if i % 2 == 0 { 0x3f7a68 } else { 0x4a8a70 }, 1.0);
        }
        c.rect(0, 46, W, 20, 0x4a8ab8);
        for i in 0..12 {
            let x = (i * 37 - (cam * 0.35) as i32).rem_euclid(380) - 30;
            c.fine(x * RES, (50 + i * 5 % 13) * RES, 26, 2, 0x9ad6ec);
        }
        c.rect(0, 64, W, 4, 0x5a9a58);
        for lane in 0..3 {
            for seg in (cam / SEG).floor() as i32..=((cam + 320.0) / SEG) as i32 {
                let (x, y) = ((seg as f32 * SEG - cam) as i32, 68 + lane * 43);
                stretch(c, x, y, SEG as i32 + 1, 43, ground(self.cup, lane, seg as f32 * SEG + 1.0), seg * 7 + lane, t);
            }
        }
        for l in 1..3 {
            for i in 0..12 {
                let x = (i * 32 - (cam as i32).rem_euclid(32)) * RES;
                c.fine(x, (67 + l * 43) * RES, 34, 4, 0xf4ecd0);
            }
        }
        // Finish arch.
        let fx = (finish() - cam) as i32;
        if (-20..340).contains(&fx) {
            for i in 0..22 {
                for k in 0..2 {
                    c.rect(fx + k * 6, 68 + i * 6, 6, 6, if (i + k) % 2 == 0 { 0xfdf3d8 } else { 0x3a2450 });
                }
            }
        }
        for (i, (lane, x)) in motes(self.cup).enumerate() {
            if self.eaten >> i & 1 == 1 {
                continue;
            }
            let (x, y) = ((x - cam) as i32, 68 + lane * 43 + 18 - (t / 12 + i as i32) % 3);
            if !(-10..330).contains(&x) {
                continue;
            }
            c.ellipse(x, y, 9, 9, 0xfff0a0, 0.35);
            c.ellipse(x, y, 4, 4, INK, 1.0);
            c.ellipse(x, y, 3, 3, 0xffe27a, 1.0);
            c.ellipse(x - 1, y - 1, 1, 1, 0xffffff, 1.0);
        }
        let mut order: Vec<usize> = (0..self.run.len()).collect();
        order.sort_by(|a, b| {
            (self.run[*a].y + (*a == 0) as i32 as f32 * 0.05)
                .total_cmp(&(self.run[*b].y + (*b == 0) as i32 as f32 * 0.05))
        });
        for i in order {
            let k = &self.run[i];
            let x = (k.x - cam) as i32;
            if !(-30..340).contains(&x) {
                continue;
            }
            let y = 68 + (k.y * 43.0) as i32 + [22, 12, 18, 25][i];
            let hop = if matches!(self.st, Heat::Count(_)) {
                0
            } else {
                (((t + i as i32 * 7) as f32 * if k.sprint { 0.5 } else { 0.32 }).sin().abs() * 5.0) as i32
            };
            c.ellipse(x, y + 9, 10, 3, INK, 0.3);
            if i == 0 {
                c.ellipse(x, y + 9, 14, 5, 0xfff0a0, 0.35);
            }
            if k.sprint && k.puff == 0 && k.tank > 0.0 && k.done == 0 {
                for q in 0..3 {
                    c.fine((x - 20 - q * 7 - t % 5) * RES, (y - 6 + q * 6) * RES, 16, 2, 0xffffff);
                }
            }
            c.blit(&kin::art::finish(k.sp, 30, k.gild), x - 15, y - 20 - hop, false);
            if k.puff > 0 {
                c.text(x + 8, y - 28, "..", CREAM);
            }
            if i == 0 {
                for d in 0..4 {
                    c.fine(x * RES - 6 + d * 2, (y - 32) * RES + d * 2 + (t / 16 % 2) * 2, 12 - d * 4, 2, AMBER);
                }
            }
        }
        // Where everyone is, along the top.
        c.panel(2, 2, W - 4, 22);
        c.text(12, 8, COURSES[self.cup].0, AMBER);
        c.rounded(76 * RES, 11 * RES, 172 * RES, 8, 4, 0x4a3f70);
        for (i, k) in self.run.iter().enumerate().rev() {
            let x = 78 + ((k.x / finish()).min(1.0) * 164.0) as i32;
            c.ellipse(x, 13, 4, 4, INK, 1.0);
            c.ellipse(x, 13, 3, 3, if i == 0 { AMBER } else { [0x8fb8ff, 0xf08fb0, 0x8fd488][i - 1] }, 1.0);
        }
        c.text_right(
            308,
            8,
            &secs(if me.done > 0 {
                me.done
            } else if matches!(self.st, Heat::Run) {
                self.t
            } else {
                0
            }),
            CREAM,
        );
        c.panel(2, 199, W - 4, 39);
        c.text(12, 206, "Breath", CREAM);
        c.bar(56, 208, 110, me.tank / me.wind, if me.puff > 0 { RED } else { 0x7fc8f0 });
        let g = me.on(self.cup);
        let foot = footing(me.ty, g);
        let name = GROUND.iter().find(|q| q.0 == g).map_or("", |q| q.1);
        c.text(
            180,
            206,
            &format!(
                "{name}: {}",
                if foot > 1.05 {
                    "at home"
                } else if foot < 0.9 {
                    "slow going"
                } else {
                    "fair going"
                }
            ),
            if foot > 1.05 {
                0x8fe08a
            } else if foot < 0.9 {
                0xf09a7a
            } else {
                CREAM
            },
        );
        c.text(
            12,
            221,
            if me.puff > 0 {
                "Out of breath!"
            } else {
                "Up, Down: change lane   Hold A: sprint"
            },
            DIM,
        );
        if let Heat::Count(n) = self.st {
            c.text_big(160, 92, ["Go!", "1", "2", "3"][((n + 30) / 45).clamp(0, 3) as usize], 4, AMBER);
        }
        if let Heat::Done(place, new, s) = &self.st {
            c.panel(60, 74, 200, 108);
            c.text_big(
                160,
                84,
                ["1st!", "2nd", "3rd", "4th"][(*place - 1).clamp(0, 3) as usize],
                3,
                if *place == 1 { AMBER } else { CREAM },
            );
            c.text_center(
                160,
                124,
                &format!("{} seconds{}", secs(me.done), if *new { "   New best!" } else { "" }),
                CREAM,
            );
            c.text_center(160, 140, s, CREAM);
            c.text_center(160, 161, "A: race again   B: home", DIM);
        }
    }
    fn draw_pick(&self, c: &mut Canvas, v: &Village, t: i32) {
        page(c, "The Lily Dash");
        c.text_right(308, 8, &format!("Paid today {}/{}", v.paid(RACE), PAID[RACE]), CREAM);
        c.panel(8, 24, 140, 172);
        c.text(18, 31, "Who will run?", AMBER);
        for (i, k) in self.kin.iter().enumerate() {
            let y = 44 + i as i32 * 25;
            if i == self.cur {
                c.select(12, y, 132, 24);
            }
            c.blit(
                &kin::art::finish(k.sp as usize, 22, k.gild),
                16,
                y + 1 - if i == self.cur { t / 12 % 2 } else { 0 },
                false,
            );
            c.text(42, y + 7, k.name(), CREAM);
        }
        c.panel(152, 24, 160, 92);
        let k = &self.kin[self.cur];
        let (pace, push, wind) = gait(k);
        c.text(162, 31, "Runs on", DIM);
        draw_types(c, 304 - types_w(k.species()), 31, k.species());
        for (i, (n, f)) in [
            ("Pace", (pace / 1.16 - 0.94) / 0.12),
            ("Sprint", (push - 1.2) / 0.28),
            ("Breath", (wind - 30.0) / 84.0),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 46 + i as i32 * 14;
            c.text(162, y, n, CREAM);
            c.bar(208, y + 3, 92, f.clamp(0.06, 1.0), AMBER);
        }
        let at: Vec<&str> = GROUND.iter().filter(|g| footing(k.species().types(), g.0) > 1.05).map(|g| g.1).collect();
        c.text(162, 94, &format!("At home on: {}", at.join(", ").to_lowercase()), 0x8fe08a);
        c.panel(152, 120, 160, 76);
        let open = self.cup == 2 || v.wins[self.cup] > 0;
        c.text(162, 127, COURSES[self.cup].0, AMBER);
        c.text_right(
            302,
            127,
            &if v.laps[self.cup] > 0 {
                format!("Best {}", secs(v.laps[self.cup]))
            } else {
                "No time yet".into()
            },
            CREAM,
        );
        for (l, row) in COURSES[self.cup].1.iter().enumerate() {
            for (i, g) in row.chars().enumerate() {
                let (x, y) = (164 + i as i32 * 8, 143 + l as i32 * 11);
                c.rect(x, y, 8, 10, GROUND.iter().find(|q| q.0 == g).map_or(0, |q| q.2));
                if footing(k.species().types(), g) > 1.05 && g != 'g' {
                    c.fine(x * RES + 4, y * RES + 6, 8, 8, 0xffffff);
                }
            }
        }
        c.text(
            162,
            181,
            if self.cup == 2 && v.wins[2] > 0 {
                "All cups open"
            } else if open {
                "Left, Right: change cup"
            } else {
                "Win to open the next"
            },
            DIM,
        );
        c.text(12, 206, "White dots mark ground that suits your kin.", CREAM);
        c.text(12, 222, "Up, Down: choose   A: race   B: home", DIM);
    }
}
/// One stretch of ground in one lane.
#[allow(clippy::too_many_arguments)]
fn stretch(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, g: char, seed: i32, t: i32) {
    let col = GROUND.iter().find(|q| q.0 == g).map_or(0, |q| q.2);
    c.rect(x, y, w, h, col);
    c.rect(x, y, w, 2, mix(col, 0xffffff, 0.18));
    c.rect(x, y + h - 3, w, 3, mix(col, INK, 0.18));
    for i in 0..9 {
        let n = crate::world::tiles::hash(seed, i);
        let (px, py) = (x + 4 + (n % (w as u32 - 16)) as i32, y + 6 + (n >> 9) as i32 % (h - 14));
        match g {
            'w' => {
                let s = (t / 10 + i * 3) % 14;
                c.fine((px + s / 2) * RES, py * RES, 24, 2, 0xb0e0f4);
                if i % 4 == 0 {
                    c.ellipse(px, py + 2, 7, 3, 0x3f8a5a, 1.0);
                    c.ellipse(px - 1, py + 1, 5, 2, 0x5fb06a, 1.0);
                    if i == 4 {
                        c.ellipse(px, py - 1, 3, 2, 0xf6a5c0, 1.0);
                    }
                }
            }
            'r' => {
                for k in 0..3 {
                    let lean = ((t + i * 20) as f32 * 0.04).sin() * 2.0;
                    for q in 0..14 {
                        c.fine(
                            (px + k * 4) * RES + (lean * q as f32 / 10.0) as i32,
                            (py + 4) * RES - q * 2,
                            3,
                            2,
                            if q > 10 {
                                0x9a6440
                            } else if k == 1 {
                                0x7fc46a
                            } else {
                                0x2f6f48
                            },
                        );
                    }
                }
            }
            's' => {
                c.ellipse(px, py + 2, 7, 4, 0x5f5668, 1.0);
                c.ellipse(px, py, 6, 4, 0xb4aab4, 1.0);
                c.ellipse(px - 2, py - 1, 3, 1, 0xd8d0d8, 1.0);
            }
            'b' => {
                let s = (t * 3 + i * 40) % w;
                let bx = x + s;
                for q in 0..3 {
                    c.fine((bx + q * 5) * RES, (py + [0, -1, 0][q as usize]) * RES, 12, 2, 0xffffff);
                }
            }
            'l' => {
                if i < 4 {
                    c.ellipse(px, py + 2, 10, 6, 0xfff0a8, 0.4);
                    c.rect(px - 1, py - 4, 3, 8, 0x4a3f66);
                    c.ellipse(px, py - 6, 3, 4, 0xfffbe0, 1.0);
                }
            }
            'd' => {
                c.ellipse(px, py, 11, 5, 0x3a3468, 0.5);
                if i % 3 == 0 {
                    c.fine(px * RES, py * RES, 3, 3, 0xd8d0ff);
                }
            }
            _ => {
                for q in 0..3 {
                    c.fine((px + q * 2) * RES, py * RES - [4, 7, 4][q as usize], 2, [6, 9, 6][q as usize], 0x5a9a4c);
                }
                if i == 3 {
                    c.fine(px * RES, (py - 3) * RES, 5, 5, 0xfff2a0);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------- glassblowing
/// Lanterns to order: how wide the shoulder, middle and foot should be.
pub const SHAPES: [(&str, [f32; 3]); 9] = [
    ("Pear", [16., 26., 38.]),
    ("Acorn", [36., 30., 16.]),
    ("Bell", [20., 26., 40.]),
    ("Moon", [27., 40., 27.]),
    ("Hourglass", [34., 16., 34.]),
    ("Barrel", [31., 36., 31.]),
    ("Tulip", [38., 24., 22.]),
    ("Beehive", [22., 34., 38.]),
    ("Gourd", [22., 15., 40.]),
];
const TINTS: [(&str, u32); 5] =
    [("sea", 0x6fc4d8), ("rose", 0xe88aa8), ("leaf", 0x8fd078), ("plum", 0xa888d8), ("honey", 0xf0c050)];
const START: f32 = 9.0;
enum Blow {
    Bench,
    Work,
    Show(i32),
    Card(bool, String),
}
struct Glass {
    st: Blow,
    jobs: Vec<(usize, usize)>,
    marks: Vec<i32>,
    part: usize,
    r: [f32; 3],
    v: [f32; 3],
    heat: f32,
    fire: bool,
    puff: bool,
    t: i32,
}
/// A single lantern's marks out of 100. Within a hair of the line counts as on it.
pub fn marks(r: &[f32; 3], want: &[f32; 3]) -> i32 {
    (100.0 - r.iter().zip(want).map(|(a, b)| ((a - b).abs() - 0.8).max(0.0) * 3.2).sum::<f32>()).clamp(0.0, 100.0)
        as i32
}

impl Glass {
    fn new() -> Self {
        Glass {
            st: Blow::Bench,
            jobs: vec![],
            marks: vec![],
            part: 0,
            r: [START; 3],
            v: [0.0; 3],
            heat: 60.0,
            fire: false,
            puff: false,
            t: 0,
        }
    }
    fn tick(&mut self, p: &Pad, v: &mut Village, r: &mut Rng, s: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        match &mut self.st {
            Blow::Bench | Blow::Card(..) => {
                if p.hit(Pad::A) {
                    let mut pool: Vec<usize> = (0..SHAPES.len()).collect();
                    self.jobs = (0..3)
                        .map(|_| {
                            (pool.remove(r.below(pool.len() as u32) as usize), r.below(TINTS.len() as u32) as usize)
                        })
                        .collect();
                    self.marks.clear();
                    self.fresh();
                    s.sfx(Sfx::Ok);
                }
            }
            Blow::Work => {
                if p.hit(Pad::DOWN) {
                    self.part = (self.part + 1) % 4;
                    s.sfx(Sfx::Blip);
                }
                if p.hit(Pad::UP) {
                    self.part = (self.part + 3) % 4;
                    s.sfx(Sfx::Blip);
                }
                self.fire = p.held(Pad::LEFT);
                self.heat = (self.heat + if self.fire { 0.8 } else { -0.07 }).clamp(0.0, 100.0);
                if self.fire && self.t % 20 == 0 {
                    s.sfx(Sfx::Flicker);
                }
                self.puff = p.held(Pad::A) && !self.fire && self.part < 3 && self.heat > 15.0;
                if self.puff {
                    self.v[self.part] += 0.0145 * self.heat / 100.0;
                    if self.t % 14 == 0 {
                        s.sfx(Sfx::Puff);
                    }
                }
                // Soft glass goes on swelling a little after you stop.
                for i in 0..3 {
                    self.v[i] *= 0.95;
                    if self.heat <= 15.0 {
                        self.v[i] = 0.0;
                    }
                    self.r[i] = (self.r[i] + self.v[i]).min(46.0);
                }
                if self.part == 3 && p.hit(Pad::A) {
                    let m = marks(&self.r, &SHAPES[self.jobs[self.marks.len()].0].1);
                    self.marks.push(m);
                    s.sfx(if m >= 90 { Sfx::Catch } else { Sfx::Level });
                    self.st = Blow::Show(120);
                }
            }
            Blow::Show(n) => {
                *n -= 1;
                if *n > 0 && !(p.hit(Pad::A) && *n < 90) {
                    return vec![];
                }
                if self.marks.len() < 3 {
                    self.fresh();
                    return vec![];
                }
                let total: i32 = self.marks.iter().sum();
                let new = total > v.glass;
                v.glass = v.glass.max(total);
                let first = v.paid(GLASS) == 0;
                let paid = v.claim(GLASS);
                let coins = total / 12;
                let extra = if first && total >= 270 {
                    Some(BRIGHT)
                } else if first && total >= 180 {
                    Some(LANTERN)
                } else {
                    None
                };
                let mut out = vec![];
                if paid {
                    out.push(Gain::Coins(coins));
                }
                if let Some(i) = extra {
                    out.push(Gain::Item(i));
                }
                out.push(Gain::Save);
                s.sfx(if new { Sfx::Catch } else { Sfx::Coin });
                self.st = Blow::Card(new, purse(paid, coins, extra.map(|i| a(ITEMS[i].name)).as_deref()));
                return out;
            }
        }
        vec![]
    }
    fn fresh(&mut self) {
        (self.st, self.part, self.r, self.v, self.heat, self.fire, self.puff) =
            (Blow::Work, 0, [START; 3], [0.0; 3], 60.0, false, false);
    }
    fn coach(&self) -> u16 {
        let tap = |b: u16| if self.t % 60 < 4 { b } else { 0 };
        match self.st {
            Blow::Work => {
                let want = SHAPES[self.jobs[self.marks.len()].0].1;
                if self.part == 3 {
                    return tap(Pad::A);
                }
                if self.heat < 34.0 || self.fire && self.heat < 60.0 {
                    return Pad::LEFT;
                }
                let gap = want[self.part] - self.r[self.part] - self.v[self.part] * 19.0;
                // Long breaths for the bulk of it, then short ones.
                if gap < 0.7 {
                    tap(Pad::DOWN)
                } else if gap > 8.0 || self.t % 60 < 8 {
                    Pad::A
                } else {
                    0
                }
            }
            Blow::Card(..) => 0,
            _ => tap(Pad::A),
        }
    }
    fn draw(&self, c: &mut Canvas, v: &Village, t: i32) {
        // Workshop wall, shelf, kiln and bench.
        c.clear(0x4a3444);
        for r in 0..10 {
            for i in 0..9 {
                let x = i * 40 - (r % 2) * 20;
                c.rect(x + 1, r * 16 + 1, 38, 14, if (i * 3 + r * 5) % 4 == 0 { 0x6a4a50 } else { 0x5f424a });
            }
        }
        c.rect(0, 160, W, 80, 0x3a2a38);
        c.rect(196, 40, 116, 5, 0x9a6a48);
        c.rect(196, 40, 116, 1, 0xc89468);
        for (i, m) in self.marks.iter().enumerate() {
            let (shape, tint) = self.jobs[i];
            vessel(
                c,
                216 + i as i32 * 36,
                9,
                30,
                0.36,
                &SHAPES[shape].1.map(|r| r * if *m > 80 { 1.0 } else { 0.9 }),
                TINTS[tint].1,
                0.0,
                true,
            );
        }
        let glow = ((t as f32 * 0.11).sin() * 4.0) as i32;
        c.ellipse(52, 116, 62 + glow / 2, 62 + glow / 2, 0xff9a40, 0.12);
        c.ellipse(50, 112, 48, 54, INK, 1.0);
        c.ellipse(50, 112, 46, 52, 0x8f6058, 1.0);
        c.rect(2, 112, 96, 52, INK);
        c.rect(4, 112, 92, 52, 0x8f6058);
        for r in 0..6 {
            for i in 0..5 {
                c.rect(6 + i * 19 - (r % 2) * 4, 114 + r * 8, 16, 1, 0x6a4448);
            }
        }
        c.ellipse(50, 122, 32, 32, INK, 1.0);
        c.ellipse(50, 122, 29, 29, 0x7a2a20, 1.0);
        c.rect(21, 122, 58, 28, 0x7a2a20);
        for i in 0..19 {
            let h = 14 + (crate::world::tiles::hash(i, t / 6) % 22) as i32 + if self.fire { 8 } else { 0 };
            c.rect(22 + i * 3, 150 - h, 3, h, 0xf0703a);
            c.rect(22 + i * 3, 150 - h * 2 / 3, 3, h * 2 / 3, 0xffb040);
            c.rect(22 + i * 3, 150 - h / 3, 3, h / 3, 0xfff0a0);
        }
        c.rect(110, 150, 206, 12, 0x5f4030);
        c.rect(110, 150, 206, 10, 0xb0825a);
        c.rect(110, 150, 206, 2, 0xd8ae80);
        c.panel(2, 164, W - 4, 74);
        if let Blow::Bench | Blow::Card(..) = self.st {
            c.text(
                14,
                172,
                if let Blow::Card(..) = self.st {
                    "The lanterns cool on the shelf."
                } else {
                    "Three lanterns to order. No hurry at all."
                },
                CREAM,
            );
            c.text(14, 188, "Hot glass swells fast, cooler glass slowly.", CREAM);
            c.text(
                14,
                204,
                &format!("Best batch {}/300   Paid today {}/{}", v.glass, v.paid(GLASS), PAID[GLASS]),
                AMBER,
            );
            c.text(14, 220, "A: light the furnace   B: home", DIM);
            if let Blow::Card(new, s) = &self.st {
                c.panel(56, 60, 208, 84);
                c.text_center(160, 70, &format!("{} out of 300", self.marks.iter().sum::<i32>()), AMBER);
                c.text_center(
                    160,
                    88,
                    &format!(
                        "{}, {} and {}{}",
                        self.marks[0],
                        self.marks[1],
                        self.marks[2],
                        if *new { "   New best!" } else { "" }
                    ),
                    CREAM,
                );
                c.text_center(160, 104, s, CREAM);
                c.text_center(160, 124, "A: another batch   B: home", DIM);
            }
            return;
        }
        let show = matches!(self.st, Blow::Show(_));
        let job = self.jobs[if show { self.marks.len() - 1 } else { self.marks.len() }];
        let (shape, tint) = (&SHAPES[job.0], TINTS[job.1]);
        let (gx, gy) = if self.fire { (62, 62) } else { (186, 50) };
        if show {
            for r in [60, 44] {
                c.ellipse(gx, gy + 48, r, r, mix(tint.1, 0xfff0a0, 0.5), 0.2);
            }
        }
        if !self.fire {
            c.rect(gx - 2, 22, 4, 30, INK);
            c.rect(gx - 1, 20, 2, 32, 0xb8b0c0);
        }
        vessel(c, gx, gy, 96, 1.0, &self.r, tint.1, if show { 0.0 } else { self.heat / 100.0 }, show);
        if !show && !self.fire {
            // The order, as a dotted line.
            for y in (0..192).step_by(6) {
                let r = (profile(&shape.1, y as f32 / 192.0) * 2.0) as i32;
                for x in [gx * RES - r - 1, gx * RES + r - 1] {
                    c.fine(x - 1, gy * RES + y - 1, 5, 5, INK);
                    c.fine(x, gy * RES + y, 3, 3, 0xffffff);
                }
            }
            for i in 0..3 {
                let y = gy + 18 + i as i32 * 28;
                if i == self.part {
                    c.select(244, y - 3, 68, 16);
                    for d in 0..5 {
                        c.fine(238 * RES - d * 2, (y + 4) * RES - 4 + d, 2, 9 - d * 2, AMBER);
                    }
                }
                c.text(250, y, ["Shoulder", "Middle", "Foot"][i], if i == self.part { AMBER } else { DIM });
            }
            if self.part == 3 {
                c.select(244, 136, 68, 16);
            }
            c.text(250, 139, "Finish", if self.part == 3 { AMBER } else { DIM });
        }
        if show {
            let m = self.marks[self.marks.len() - 1];
            c.text_center(
                275,
                72,
                if m >= 95 {
                    "Perfect!"
                } else if m >= 85 {
                    "Lovely!"
                } else if m >= 65 {
                    "Handsome."
                } else {
                    "A bit wonky."
                },
                AMBER,
            );
            c.text_big(275, 90, &m.to_string(), 3, CREAM);
        }
        c.text(
            14,
            172,
            &format!(
                "Lantern {} of 3: {} in {} glass",
                if show { self.marks.len() } else { self.marks.len() + 1 },
                shape.0,
                tint.0
            ),
            AMBER,
        );
        c.text(14, 189, "Heat", CREAM);
        c.bar(50, 191, 120, self.heat / 100.0, mix(0xc04a50, 0xffd860, self.heat / 100.0));
        c.text(
            184,
            189,
            if self.heat <= 15.0 {
                "Too cool to blow"
            } else if self.heat > 70.0 {
                "Very soft"
            } else if self.heat > 35.0 {
                "Soft"
            } else {
                "Stiff"
            },
            if self.heat <= 15.0 { 0x8fb8ff } else { CREAM },
        );
        c.text(
            14,
            205,
            if show {
                "Lit and ready."
            } else if self.part == 3 {
                "A: finish this lantern"
            } else {
                "Hold A: blow   Hold Left: into the fire"
            },
            CREAM,
        );
        c.text(14, 220, if show { "" } else { "Up, Down: choose a part   B: pack up" }, DIM);
    }
}
/// Radius of a vessel at height `u` (0 neck, 1 base), smooth through its three parts.
fn profile(r: &[f32; 3], u: f32) -> f32 {
    let k = [(0.0, 7.0), (0.22, r[0]), (0.52, r[1]), (0.82, r[2]), (1.0, r[2] * 0.55 + 2.0)];
    let i = (0..3).find(|&i| u < k[i + 1].0).unwrap_or(3);
    let f = ((u - k[i].0) / (k[i + 1].0 - k[i].0)).clamp(0.0, 1.0);
    k[i].1 + (k[i + 1].1 - k[i].1) * f * f * (3.0 - 2.0 * f)
}
#[allow(clippy::too_many_arguments)]
fn vessel(c: &mut Canvas, x: i32, y: i32, h: i32, scale: f32, r: &[f32; 3], tint: u32, heat: f32, lit: bool) {
    let hot = mix(0xe8583a, 0xffd070, (heat * 1.3 - 0.3).clamp(0.0, 1.0));
    let col = mix(tint, hot, (heat * 1.8).min(0.92));
    let ph = h * RES;
    for i in 0..ph {
        let u = i as f32 / ph as f32;
        let w = (profile(r, u) * 2.0 * scale) as i32;
        let (px, py) = (x * RES, y * RES + i);
        c.fine(px - w - 2, py, w * 2 + 4, 1, INK);
        if i == 0 || i >= ph - 2 {
            continue;
        }
        c.fine(px - w, py, w * 2, 1, ramp(col, 1));
        c.fine(px - w + w / 8, py, w * 3 / 2, 1, col);
        c.fine(px - w * 3 / 4, py, w / 3, 1, ramp(col, 3));
        if (0.12..0.5).contains(&u) {
            c.fine(px - w * 3 / 4, py, (w / 9).max(1), 1, 0xffffff);
        }
        if lit {
            let f = ((u - 0.62) * 3.2).abs();
            if f < 1.0 {
                let q = (w as f32 * 0.42 * (1.0 - f)) as i32;
                c.fine(px - q, py, q * 2, 1, 0xffe890);
                c.fine(px - q / 2, py, q, 1, 0xfffbe8);
            }
        }
    }
    c.fine(x * RES - (18.0 * scale) as i32, y * RES - 3, (36.0 * scale) as i32, 6, INK);
    c.fine(
        x * RES - (16.0 * scale) as i32,
        y * RES - 2,
        (32.0 * scale) as i32,
        3,
        if lit { 0xc89c5a } else { ramp(col, 3) },
    );
}

// ---------------------------------------------------------------------------- what beacons bring to a village
/// Strings of flags and lamps: map, left post, row, tiles across, and the flag that puts them up.
pub const BUNTING: &[(usize, i32, i32, i32, usize)] = &[
    (WICK, 9, 9, 3, F_BEACON),
    (WICK, 9, 12, 3, F_BEACON + 2),
    (MOSS, 11, 7, 3, F_BEACON),
    (MOSS, 11, 12, 3, F_BEACON),
    (KILN, 10, 11, 3, F_BEACON + 1),
    (KILN, 10, 15, 3, F_BEACON + 1),
    (SALT, 10, 4, 3, F_BEACON + 2),
    (SALT, 10, 7, 3, F_BEACON + 2),
    (LOW, 11, 5, 3, F_ALWAYS),
    (LOW, 11, 13, 3, F_END),
];
/// Hung between two posts, `n` tiles apart. Drawn with the origin at the left post's tile.
pub fn bunting(c: &mut Canvas, n: i32, t: i32) {
    let w = n * 32;
    for x in [14, w + 14] {
        c.fine(x - 1, -46, 6, 74, INK);
        c.fine(x, -46, 4, 73, 0x9a6a48);
        c.fine(x, -46, 1, 73, 0xc89468);
        c.fine(x - 2, -50, 8, 6, 0xffc14d);
    }
    for i in 0..=w {
        let k = i as f32 / w as f32;
        c.fine(16 + i, -42 + (k * (1.0 - k) * 56.0) as i32, 1, 2, INK);
    }
    for i in 0..n * 2 {
        let k = (i as f32 + 0.5) / (n * 2) as f32;
        let (x, y) = (16 + (k * w as f32) as i32, -40 + (k * (1.0 - k) * 56.0) as i32);
        let sway = ((t + i * 23) as f32 * 0.05).sin() * 1.6;
        if i % 3 == 1 {
            c.ellipse(x / 2, y / 2 + 5, 8, 8, 0xffe08a, 0.25);
            c.rounded(x - 5, y, 10, 13, 4, INK);
            c.rounded(x - 3, y + 2, 6, 9, 3, 0xffe890);
            continue;
        }
        let col = [0xe8584f, 0x6fc4d8, 0xffc14d, 0x8fd078][i as usize % 4];
        for q in 0..13 {
            let h = 7 - q * 7 / 13;
            let sx = (sway * q as f32 / 6.0) as i32;
            c.fine(x - h - 1 + sx, y + q, h * 2 + 2, 1, INK);
            if q < 12 && h > 0 {
                c.fine(x - h + sx, y + q, h * 2, 1, if q < 3 { ramp(col, 3) } else { col });
            }
        }
    }
}
/// A market cart three tiles wide with someone behind it. Origin at the left tile.
pub fn stall(c: &mut Canvas, who: &Sprite, i: usize, t: i32) {
    let col = [0x4f9a68, 0xd98a3f, 0x4a7fc0, 0x9a70c0][i % 4];
    c.ellipse(24, 14, 25, 4, INK, 0.28);
    for x in [2, 88] {
        c.fine(x, -44, 6, 72, INK);
        c.fine(x + 1, -44, 4, 71, 0x8a5a40);
    }
    c.fine(6, -30, 84, 30, mix(0x5a3a48, INK, 0.3));
    c.blit(who, 12, -13, false);
    c.fine(0, 4, 96, 25, INK);
    c.fine(2, 6, 92, 21, 0xa0683f);
    for x in 0..8 {
        c.fine(2 + x * 12, 6, 1, 21, 0x7a4e36);
    }
    c.fine(-2, 0, 100, 7, INK);
    c.fine(0, 1, 96, 5, 0xd8a870);
    c.fine(0, 1, 96, 1, 0xf4d0a0);
    // Wares along the counter.
    for (k, (x, col)) in [(8, 0xe8584f), (17, 0x8fd078), (26, 0xffc14d), (66, 0x6fc4d8), (76, 0xf08fb0), (85, 0xc9b8ff)]
        .into_iter()
        .enumerate()
    {
        let h = 7 + k as i32 % 2 * 3;
        c.rounded(x - 5, 2 - h, 10, h + 1, 4, INK);
        c.rounded(x - 4, 3 - h, 8, h - 1, 3, col);
        c.fine(x - 2, 4 - h, 2, 2, 0xffffff);
    }
    for x in [20, 78] {
        c.rounded(x - 14, 12, 26, 18, 3, INK);
        c.rounded(x - 12, 14, 22, 14, 2, 0xc89c5a);
        c.fine(x - 12, 20, 22, 1, 0x8a5a40);
    }
    for y in 0..18 {
        for s in 0..8 {
            let (x, hem) = (-6 + s * 13 + (18 - y) / 6, 14 + if (y + s) % 2 == 0 { 0 } else { 2 });
            if y <= hem + 2 {
                c.fine(
                    x,
                    -58 + y,
                    14,
                    1,
                    if y == 0 || y == 17 {
                        INK
                    } else if s % 2 == 0 {
                        if y < 4 {
                            ramp(col, 3)
                        } else {
                            col
                        }
                    } else if y < 4 {
                        0xffffff
                    } else {
                        0xf0e4d0
                    },
                );
            }
        }
    }
    let g = 0.24 + 0.05 * (t as f32 * 0.07).sin();
    c.ellipse(24, -17, 9, 8, 0xffe08a, g);
    c.rounded(43, -40, 11, 13, 4, INK);
    c.rounded(45, -38, 7, 9, 3, 0xfff0b0);
}

/// The market page.
pub fn draw_market(c: &mut Canvas, goods: &[Lot], cur: usize, coins: i32) {
    page(c, "Market cart");
    c.text_right(308, 8, &format!("$ {coins}"), AMBER);
    c.panel(8, 24, 304, 118);
    for (i, l) in goods.iter().enumerate() {
        let y = 34 + i as i32 * 21;
        if i == cur {
            c.select(12, y - 5, 296, 20);
        }
        c.text(22, y, &l.good.name(), if l.left > 0 { CREAM } else { 0x7a6f98 });
        c.text_right(214, y, &if l.left > 0 { format!("{} left", l.left) } else { "Sold out".into() }, DIM);
        c.text_right(
            298,
            y,
            &format!("$ {}", l.price),
            if l.left == 0 {
                0x7a6f98
            } else if coins >= l.price {
                AMBER
            } else {
                RED
            },
        );
    }
    c.panel(8, 146, 304, 68);
    for (j, s) in wrap(&goods[cur].good.desc(), 280).iter().take(3).enumerate() {
        c.text(18, 156 + j as i32 * 15, s, CREAM);
    }
    c.text(12, 222, "A: buy one   B: done   New goods as you travel", DIM);
}

/// Kin on the line are ones that live nearby, at much the same level as in the grass there.
#[cfg(test)]
#[test]
fn hooked_kin_belong_there() {
    for w in WATERS {
        for k in w.kin {
            assert!(
                crate::world::maps::MAPS
                    .iter()
                    .any(|m| m.wild.iter().any(|q| q.0 == *k) && m.lvls.0 <= w.lvls.1 && m.lvls.1 + 2 >= w.lvls.0),
                "{} in {}",
                SPECIES[*k as usize].name,
                w.name
            );
            assert!(SPECIES[*k as usize].types().contains(&Ty::Tide));
        }
    }
}
