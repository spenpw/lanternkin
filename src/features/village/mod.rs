//! Village life: the pastimes, the travelling market and the decorations that follow a lit beacon.
//! Three pastimes: fishing (Wickhollow, Saltspire, Low Harbour), the Lily Dash (Mossmere) and
//! glassblowing (Kilnrow). `Play` runs one of them and hands its prizes back to the game as `Gain`s.
mod decorations;
mod fishing;
mod glass;
mod meet;
mod pole;
mod race;
mod shadows;
mod wishes;
use crate::battle::{Kin, Rng};
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::features::Feature;
pub use crate::flags::village::*;
use crate::game::Figure;
use crate::game::Pad;
use crate::kin;
use crate::menus::{draw_types, types_w};
use crate::world::maps::{F_ALWAYS, F_BEACON, F_END, KILN, LOW, MOSS, SALT, WICK};
pub use pole::POLES;
pub use {decorations::*, fishing::*, glass::*, race::*, shadows::*, wishes::*};

pub static FEATURE: Feature = Feature {
    save: |g| {
        g.village.to_save() + &pole::to_save(&g.village) + &g.village.wishes_to_save() + &g.village.shows_to_save()
    },
    load: |g, key, n| g.village.load(key, n),
    // What a save from before village life gets.
    forget: |g| g.village = Village::new(0),
    patches: pole::PATCHES,
    mend: pole::mend,
    beckons: pole::waiting,
    over: pole::show,
    time: |g, steps| g.village.pass(steps),
    stand: |g, figures| {
        for &(map, x, y, n, flag) in BUNTING {
            if map == g.map && g.flags[flag] {
                figures.push(Figure::own(x, y, move |g, t| bunting(&mut g.canvas, n, t)));
            }
        }
    },
    ..Feature::PLAIN
};

pub const FISH: usize = 0;
pub const RACE: usize = 1;
pub const GLASS: usize = 2;

/// Not a pastime of its own: keeps the book of everyone's records.
pub const RECORDS: usize = 3;
pub const MARKET: usize = 3;
/// Only at festivals, where the host explains it: see features/festival.rs.
pub const WISHES: usize = 4;
/// Only in the evening, where the stage is up: see features/stage.rs.
pub const SHADOWS: usize = 5;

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
    pub wishes: Record,
    pub shows: Shows,
    /// Which fishing pole they have, once they have any: a row of `POLES`.
    pub pole: u8,
    /// The new fishing pole is on the screen. Not saved.
    pub(crate) showing_pole: bool,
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
            wishes: Record::default(),
            shows: Shows::default(),
            pole: 0,
            showing_pole: false,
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
            "vpole" if n.len() == 1 => self.pole = n[0].clamp(0, POLES.len() as i32 - 1) as u8,
            "vwishes" => self.wishes_load(n),
            "vshadows" => self.shows_load(n),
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

    pub fn steps(&self) -> i32 {
        self.steps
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

    /// How many kinds of fish have been caught.
    pub fn caught(&self) -> usize {
        self.fish.iter().filter(|f| **f > 0).count()
    }

    /// The record keeper's reading of the book.
    pub fn brag(&self) -> String {
        let cups = self.wins.iter().filter(|w| **w > 0).count();
        format!(
            "Let's see, your page...\n\
            Fish measured: {} of 15. Lily Dash cups won: {cups} of 3. Best batch of glass: {} of 300.",
            self.caught(),
            self.glass
        )
    }

    /// Pastimes mastered, and the charm the record keeper gives for each.
    pub fn mastered(&self) -> [(bool, u8, &'static str); 3] {
        [
            (
                self.caught() == 15,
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
    /// A fish was landed, and there may be something else on the hook.
    Luck,
    Save,
    Wild(Kin),
    Leave,
}

enum Kind {
    Fish(Fishing),
    Race(Race),
    Glass(Glass),
    Wishes(Wishes),
    Shadows(Shadows),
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
            SHADOWS if !kin.is_empty() => Kind::Shadows(Shadows::new(kin, gentle)),
            WISHES => Kind::Wishes(Wishes::new(gentle)),
            _ => Kind::Fish(Fishing::new(PLACES.iter().position(|m| *m == map).unwrap_or(0), !kin.is_empty(), gentle)),
        };
        Play { kind, pause: None, hush: 12 }
    }

    pub fn tune(&self) -> Tune {
        match self.kind {
            Kind::Fish(_) => Tune::Shore,
            Kind::Race(_) => Tune::Road,
            Kind::Glass(_) | Kind::Wishes(_) | Kind::Shadows(_) => Tune::Town,
        }
    }

    /// In the middle of a round, where leaving asks first.
    pub fn busy(&self) -> bool {
        match &self.kind {
            Kind::Fish(f) => !matches!(f.state, Cast::Book | Cast::Card(..) | Cast::Meet(_)),
            Kind::Race(r) => matches!(r.state, Heat::Count(_) | Heat::Run),
            Kind::Glass(g) => matches!(g.state, Blow::Work | Blow::Show(_)),
            Kind::Wishes(w) => matches!(w.state, Evening::Catch),
            Kind::Shadows(s) => matches!(s.stage, Stage::Line(..) | Stage::Drum(..)),
        }
    }

    pub fn paused(&self) -> bool {
        self.pause.is_some()
    }

    /// Which screen is up, for tests and screenshots.
    pub fn debug(&self) -> &'static str {
        match &self.kind {
            Kind::Fish(f) => match f.state {
                Cast::Book => "book",
                Cast::Lure => "lure",
                Cast::Nibble(..) => "nibble",
                Cast::Bite(..) => "bite",
                Cast::Reel { .. } => "reel",
                Cast::Card(..) => "card",
                Cast::Slip(_) => "slip",
                Cast::Meet(_) => "meet",
            },
            Kind::Race(r) => match r.state {
                Heat::Pick => "pick",
                Heat::Count(_) => "count",
                Heat::Run => "run",
                Heat::Done(..) => "done",
            },
            Kind::Glass(g) => match g.state {
                Blow::Bench => "bench",
                Blow::Work => "work",
                Blow::Show(_) => "show",
                Blow::Card(..) => "card",
            },
            Kind::Wishes(w) => match w.state {
                Evening::Start => "start",
                Evening::Catch => "catch",
                Evening::Card(..) => "card",
            },
            Kind::Shadows(s) => match s.stage {
                Stage::Pick => "pick",
                Stage::Line(..) => "line",
                Stage::Drum(..) => "drum",
                Stage::Card(..) => "card",
            },
        }
    }

    pub fn tick(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        // A moment's grace, so the press that ended one screen can't also answer the next.
        if self.hush > 0 {
            self.hush -= 1;
            return vec![];
        }
        if let Some(c) = &mut self.pause {
            if pad.hit(Pad::UP | Pad::DOWN) {
                *c = 1 - *c;
                synth.sfx(Sfx::Blip);
            }
            if pad.hit(Pad::B | Pad::START | Pad::SELECT) {
                self.pause = None;
                synth.sfx(Sfx::Back);
            } else if pad.hit(Pad::A) {
                let go = *c == 1;
                self.pause = None;
                synth.sfx(Sfx::Ok);
                if go {
                    return vec![Gain::Leave];
                }
            }
            return vec![];
        }
        let busy = self.busy();
        if pad.hit(Pad::B | Pad::START | Pad::SELECT) {
            if let Kind::Fish(Fishing { state: st @ Cast::Meet(_), .. }) = &mut self.kind {
                *st = Cast::Book;
                synth.sfx(Sfx::Splash);
                self.hush = 12;
                return vec![];
            }
            if busy {
                self.pause = Some(0);
                synth.sfx(Sfx::Ok);
                return vec![];
            }
            synth.sfx(Sfx::Back);
            return vec![Gain::Leave];
        }
        let out = match &mut self.kind {
            Kind::Fish(f) => f.tick(pad, village, rng, synth),
            Kind::Race(g) => g.tick(pad, village, rng, synth),
            Kind::Glass(g) => g.tick(pad, village, rng, synth),
            Kind::Wishes(w) => w.tick(pad, village, rng, synth),
            Kind::Shadows(s) => s.tick(pad, village, rng, synth),
        };
        if busy != self.busy() {
            self.hush = 12;
        }
        out
    }

    pub fn draw(&self, c: &mut Canvas, village: &Village, hero: &Sprite, t: u64) {
        let t = t as i32;
        match &self.kind {
            Kind::Fish(f) => f.draw(c, village, hero, t),
            Kind::Race(r) => r.draw(c, village, t),
            Kind::Glass(g) => g.draw(c, village, t),
            Kind::Wishes(w) => w.draw(c, village, hero, t),
            Kind::Shadows(s) => s.draw(c, village, t),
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
            Kind::Wishes(w) => w.coach(),
            Kind::Shadows(s) => s.coach(),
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
