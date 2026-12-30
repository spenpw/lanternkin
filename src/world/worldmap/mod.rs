//! The map screen: a painted chart of Tarnholm, the outer isles, and Solmark across the sea.
//!
//! To add a map to it, add one line to `PLACES`. Land, scenery, roads and the text all follow from the map itself.
//! Rooms (`Biome::Indoor`) need nothing: they belong to whatever their door opens onto.
mod paint;
use crate::engine::gfx::*;
use crate::features::solmark::raft::Mooring;
use crate::features::wardrobe::Outfit;
use crate::flags::quay;
use crate::game::Pad;
use crate::game::WAYS;
use crate::world::houses::region;
use crate::world::maps::*;
use crate::world::tiles::{self, blob, cloud, hash, put};
use paint::*;
use std::collections::VecDeque;
use std::sync::OnceLock;

/// Somewhere the cursor can stand. `x`, `y` and `r` are in logical pixels; `r` is how much land lies around it.
pub struct Place {
    pub map: usize,
    pub page: usize,
    pub x: i32,
    pub y: i32,
    pub r: i32,
}

/// The page with the second land on it. It has its own sea, its own weather, and no Hush.
const SOLMARK: usize = 2;

const fn at(page: usize, map: usize, x: i32, y: i32, r: i32) -> Place {
    Place { map, page, x, y, r }
}

/// Keep x within 24..296 and y within 34..142, at least 30 from the next place, and put places where their exits
/// point: up and down a road is one press of that direction.
pub const PLACES: &[Place] = &[
    at(0, WICK, 92, 138, 23),
    at(0, DOWNS, 42, 134, 22),
    at(0, FERN, 96, 100, 24),
    at(0, WHISPER, 44, 88, 24),
    at(0, MOSS, 88, 58, 26),
    at(0, CANDLEWOOD, 36, 50, 18),
    at(0, CAVE, 134, 62, 24),
    at(0, GROTTO, 138, 99, 20),
    at(0, KILN, 178, 58, 25),
    at(0, FELL, 224, 46, 24),
    at(0, SHORE, 178, 108, 22),
    at(0, VAULT, 210, 84, 19),
    at(0, SALT, 238, 122, 22),
    at(0, MARSH, 264, 86, 15),
    at(0, TALLOW, 284, 48, 14),
    at(0, SOUND, 292, 112, 10),
    at(0, QUAY, 280, 141, 15),
    at(1, LOW, 150, 138, 18),
    at(1, RIME, 72, 126, 25),
    at(1, ASH, 58, 72, 24),
    at(1, CIDER, 134, 100, 17),
    at(1, NIGHT, 170, 66, 18),
    at(1, STAR, 138, 36, 15),
    at(1, FLATS, 226, 124, 26),
    at(1, FOUNDRY, 278, 92, 21),
    at(SOLMARK, DIMHAVEN, 104, 138, 20),
    at(SOLMARK, SHIVER, 160, 126, 25),
    at(SOLMARK, LOCKMOUTH, 168, 88, 20),
    at(SOLMARK, SEDGEWAYS, 150, 58, 26),
    at(SOLMARK, RAFTERING, 184, 60, 13),
    at(SOLMARK, WATERSTAIR, 206, 38, 20),
    at(SOLMARK, TANGLE, 240, 44, 22),
    at(SOLMARK, OVERLEAF, 262, 70, 16),
    at(SOLMARK, BLOOMS, 236, 98, 24),
    at(SOLMARK, SANDS, 270, 108, 22),
    at(SOLMARK, NOONING, 250, 138, 18),
    at(SOLMARK, RIVERBED, 286, 140, 20),
    at(SOLMARK, REDSTAIRS, 214, 132, 22),
];

/// Maps that are not rooms but still share the spot of the place around them, as (map, place's map): a cellar, a
/// hideout.
const INSIDE: &[(usize, usize)] = &[
    (GARDEN, MOSS),
    (LAMPROAD, SOUND),
    (SUNKEN, SOUND),
    (QUAYLIGHT, QUAY),
    (SHUTTERS, KILN),
    (TUMBLE, CAVE),
    (GALLERY, GROTTO),
    (HALL, VAULT),
    (FROGWALK, MOSS),
    (KILNWAY, KILN),
    (ROPELOFT, SALT),
    (QUIET, RIME),
    (RODYARD, FLATS),
    (STAIR, ASH),
    (COOPERAGE, KILN),
    (CELLAR, SHORE),
    (FARWICK, STAR),
    (GRANARY, STAR),
    (FROSTLIGHT, FELL),
    (LAMPBELOW, VAULT),
    (WINTER, RIME),
    (WALKWOOD, CIDER),
    (BREATHROCK, FLATS),
    (TEMPER, ASH),
    (ELEVEN, FOUNDRY),
    (FIRSTSTAR, STAR),
    (LONGWATCH, TALLOW),
    (LAMPROOM, TALLOW),
    (CANDLE, QUAY),
    (CUPBOARD, DIMHAVEN),
    (LARDER, SHIVER),
    (LAMPWALK, DIMHAVEN),
    (MILL, SEDGEWAYS),
    (SLUICES, WATERSTAIR),
    (SWALLOWED, TANGLE),
    (ROPEWALK, BLOOMS),
    (EVERNOON, RIVERBED),
    (WELLHOUSE, NOONING),
    (HALFWAY, REDSTAIRS),
];

/// Hills and headlands with nothing to visit on them: (page, x, y, r).
const LAND: &[(usize, i32, i32, i32)] = &[
    (0, 62, 66, 16),
    (0, 112, 78, 22),
    (0, 68, 112, 18),
    (0, 156, 80, 26),
    (0, 196, 66, 18),
    (0, 200, 104, 20),
    (0, 70, 86, 21),
    (0, 186, 86, 13),
    (0, 66, 140, 16),
    (1, 90, 118, 12),
    (1, 246, 116, 14),
    (SOLMARK, 132, 116, 24),
    (SOLMARK, 78, 112, 22),
    (SOLMARK, 206, 116, 26),
    (SOLMARK, 246, 98, 28),
    (SOLMARK, 124, 80, 32),
    (SOLMARK, 78, 72, 26),
    (SOLMARK, 212, 66, 34),
    (SOLMARK, 256, 56, 24),
    (SOLMARK, 164, 46, 32),
    (SOLMARK, 112, 42, 24),
];

/// Height of the chart in logical pixels; the text panel covers the rest.
const DEEP: i32 = 178;
const TURN: i32 = 22;

/// What the chart needs to know about the game.
pub struct View {
    /// What the hero has on, for the pin.
    pub outfit: Outfit,
    pub flags: Vec<bool>,
    pub been: Vec<bool>,
    pub map: usize,
    /// What the player's own map is called.
    pub inside: &'static str,
    pub favours: Vec<Favour>,
    /// Keepers who want a rematch: the place, and who.
    pub relit: Vec<(usize, &'static str)>,
    /// Where kin are gathering, and which.
    pub gathered: Option<(usize, usize)>,
}

/// `state` is 0 unasked, 1 under way, 2 done.
pub struct Favour {
    pub quest: usize,
    pub state: u8,
    pub ready: bool,
    pub line: String,
}

fn doors(m: usize) -> impl Iterator<Item = usize> {
    MAPS[m].all().filter_map(|e| if let Entity::Warp(to, ..) = e { Some(*to) } else { None })
}

/// The first map, nearest first through the doors, for which `f` finds something.
fn nearest<T>(from: usize, f: impl Fn(usize) -> Option<T>) -> Option<T> {
    let (mut seen, mut q) = (vec![from], VecDeque::from([from]));
    while let Some(m) = q.pop_front() {
        if let Some(t) = f(m) {
            return Some(t);
        }
        for n in doors(m) {
            if !seen.contains(&n) {
                seen.push(n);
                q.push_back(n);
            }
        }
    }
    None
}

fn listed(m: usize) -> Option<usize> {
    let m = INSIDE.iter().find(|i| i.0 == m).map_or(m, |i| i.1);
    PLACES.iter().position(|p| p.map == m)
}

/// The place on the chart that a map belongs to.
pub fn place_of(m: usize) -> usize {
    static P: OnceLock<Vec<usize>> = OnceLock::new();
    P.get_or_init(|| (0..MAPS.len()).map(|m| nearest(m, listed).unwrap_or(0)).collect())[m]
}

/// Every way from one place to another, taken from the doors and paths of the maps themselves.
pub fn roads() -> &'static [(usize, usize)] {
    static R: OnceLock<Vec<(usize, usize)>> = OnceLock::new();
    R.get_or_init(|| {
        let mut v: Vec<_> = (0..MAPS.len())
            .flat_map(|m| doors(m).map(move |to| (place_of(m), place_of(to))))
            .filter(|r| r.0 != r.1)
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        v.sort();
        v.dedup();
        v
    })
}

fn next_to(p: usize) -> impl Iterator<Item = usize> {
    roads().iter().filter_map(move |&(a, b)| {
        if a == p {
            Some(b)
        } else if b == p {
            Some(a)
        } else {
            None
        }
    })
}

/// The flag that lifts the Hush here. Caves follow the country above them.
fn light(p: usize) -> usize {
    let m = PLACES[p].map;
    if MAPS[m].biome != Biome::Cave {
        return MAPS[m].lit_by;
    }
    nearest(m, |n| (MAPS[n].biome != Biome::Cave).then_some(MAPS[n].lit_by)).unwrap_or(F_ALWAYS)
}

fn beacon(p: usize) -> Option<usize> {
    MAPS[PLACES[p].map].all().find_map(|e| if let Entity::Beacon(n) = e { Some(*n) } else { None })
}

/// Which maps an adventure has surely passed through, for saves from before the game kept count.
pub fn retrace(flags: &[bool], quests: &[(u8, i32)], at: &[usize]) -> Vec<bool> {
    let mut been = vec![false; MAPS.len()];
    let (mut from, mut q) = (vec![None; MAPS.len()], VecDeque::from([WICK]));
    while let Some(m) = q.pop_front() {
        for n in doors(m) {
            if n != WICK && from[n].is_none() {
                from[n] = Some(m);
                q.push_back(n);
            }
        }
    }
    let left_mark = |m: usize| {
        m == WICK
            || at.contains(&m)
            || (flags[F_START] && m == LODGE)
            || MAPS[m].all().any(|e| match *e {
                Entity::Item(i, ..) => flags[item_flag(i)],
                Entity::Keeper(k, _) => flags[k],
                Entity::Guardian(_, _, f) => flags[f],
                Entity::Beacon(n) => flags[F_BEACON + n],
                Entity::Asker(q, ..) => quests[q].0 > 0,
                Entity::Boss => flags[F_END],
                _ => false,
            })
    };
    for m in (0..MAPS.len()).filter(|&m| left_mark(m)) {
        let mut n = Some(m);
        while let Some(m) = n {
            been[m] = true;
            n = from[m];
        }
    }
    been
}

impl View {
    /// Been there, or into any part of it.
    fn known(&self, p: usize) -> bool {
        place_of(self.map) == p || (0..MAPS.len()).any(|m| self.been[m] && place_of(m) == p)
    }

    /// On the chart at all: known, or at the end of a road from somewhere known.
    pub fn visible(&self, p: usize) -> bool {
        self.known(p) || next_to(p).any(|n| self.known(n) && self.within_reach(n, p))
    }

    /// Nobody thinks of drawing a whole new land before there's a ship that goes there.
    fn within_reach(&self, from: usize, to: usize) -> bool {
        let crossing = (PLACES[from].page == SOLMARK) != (PLACES[to].page == SOLMARK);
        !crossing || self.flags[F_END] && self.flags[quay::QUAY_LIT]
    }

    fn lit(&self, p: usize) -> bool {
        self.flags[light(p)]
    }

    fn favours(&self, p: usize) -> impl Iterator<Item = &Favour> {
        self.favours.iter().filter(move |f| {
            f.state < 2
                && self.known(p)
                && (0..MAPS.len()).any(|m| {
                    place_of(m) == p && MAPS[m].all().any(|e| matches!(e, Entity::Asker(q, ..) if *q == f.quest))
                })
        })
    }

    /// Where the cursor goes from `p`. Roads win over open country, and a road to the other page lies downwards.
    pub fn step(&self, p: usize, dir: u8) -> Option<usize> {
        let (dx, dy) = delta(dir);
        let here = &PLACES[p];
        let best = |road: bool| {
            (0..PLACES.len())
                .filter(|&n| {
                    n != p && PLACES[n].page == here.page && self.visible(n) && (!road || next_to(p).any(|m| m == n))
                })
                .filter_map(|n| {
                    let (x, y) = (PLACES[n].x - here.x, PLACES[n].y - here.y);
                    let (along, off) = (x * dx + y * dy, (x * dy + y * dx).abs());
                    (along > 0 && off <= along).then_some((along + off * 2, n))
                })
                .min()
        };
        let away =
            || next_to(p).find(|&n| dir == DOWN && PLACES[n].page != here.page && self.visible(n)).map(|n| (0, n));
        best(true).or_else(away).or_else(|| best(false)).map(|b| b.1)
    }

    /// The panel's four rows: left text and colour, right text.
    pub fn about(&self, p: usize) -> [(String, Rgb, String); 4] {
        let m = PLACES[p].map;
        let row = |s: String, c: Rgb| (s, c, String::new());
        if !self.known(p) {
            return self.about_unknown(p);
        }
        let lvls = MAPS[m].lvls;
        let right = if place_of(self.map) != p {
            if MAPS[m].wild.is_empty() {
                String::new()
            } else {
                format!("Wild kin Lv {}-{}", lvls.0, lvls.1)
            }
        } else if self.map == m {
            "You are here".into()
        } else {
            format!("In: {}", self.inside)
        };
        let mut rows = self.news(p);
        let (b, a) = (rows.remove(1), rows.remove(0));
        [
            (MAPS[m].name.into(), AMBER, right),
            row(self.sky(p), if self.lit(p) { 0xffe9a0 } else { 0x9fb0e0 }),
            row(a.0, a.1),
            row(b.0, b.1),
        ]
    }

    fn name(&self, p: usize) -> &'static str {
        if self.known(p) {
            MAPS[PLACES[p].map].name
        } else {
            "somewhere new"
        }
    }

    /// What the panel says about a place the player has not been to.
    fn about_unknown(&self, p: usize) -> [(String, Rgb, String); 4] {
        let row = |s: String, c: Rgb| (s, c, String::new());
        let from = next_to(p).find(|&n| self.known(n)).map_or("nowhere", |n| self.name(n));
        let sea = next_to(p).any(|n| self.known(n) && PLACES[n].page != PLACES[p].page);
        let ship = if PLACES[p].page == SOLMARK { "Second Candle" } else { "ferry" };
        [
            row("Unexplored".into(), DIM),
            row(
                if sea {
                    format!("The {ship} from {from} sails this way.")
                } else {
                    format!("There is a way here from {from}.")
                },
                CREAM,
            ),
            row("Nobody has drawn this part of the chart yet.".into(), DIM),
            row(String::new(), DIM),
        ]
    }

    /// Whether the lights burn over a place.
    fn sky(&self, p: usize) -> String {
        let m = PLACES[p].map;
        let lamp = |n: usize| ["Moss", "Kiln", "Salt"][n];
        let on = self.lit(p);
        if m == RAFTERING {
            let lamps = if on { "Its lamp is lit." } else { "Its lamps are dark." };
            return format!("Lies at {}. {lamps}", Mooring::now(&self.flags).place());
        }
        if PLACES[p].page == SOLMARK {
            return if on { "The lamps are lit again." } else { "Every lamp here is dark." }.into();
        }
        match (beacon(p), light(p)) {
            (Some(n), _) => {
                if self.flags[F_BEACON + n] {
                    format!("The {} Light is burning.", lamp(n))
                } else {
                    format!("The {} Light is out.", lamp(n))
                }
            }
            (_, F_ALWAYS) => "The lights never went out here.".into(),
            (_, F_START) => {
                if on {
                    "The lamps are lit, and the Hush has gone.".into()
                } else {
                    "The lamps are lit, but the Hush is close.".into()
                }
            }
            (_, f @ F_BEACON..=83) => {
                if on {
                    format!("Bright again, by the {} Light.", lamp(f - F_BEACON))
                } else {
                    format!("Under the Hush until the {} Light burns.", lamp(f - F_BEACON))
                }
            }
            _ if m == TALLOW => {
                if on {
                    "The Tallow Light is burning.".into()
                } else {
                    "The Tallow Light is out.".into()
                }
            }
            _ => {
                if on {
                    "The Hush has lifted.".into()
                } else {
                    "The Hush lies thick here.".into()
                }
            }
        }
    }

    /// The two most pressing lines about a place the player knows.
    fn news(&self, p: usize) -> Vec<(String, Rgb)> {
        let (mine, ask): (Vec<_>, Vec<_>) = self.favours(p).partition(|f| f.state == 1);
        let mut rows: Vec<(String, Rgb)> = mine
            .iter()
            .map(|f| {
                if f.ready {
                    (format!("Favour ready: {}", crate::data::QUESTS[f.quest].name), AMBER)
                } else {
                    (format!("Favour: {}", f.line), CREAM)
                }
            })
            .collect();
        match ask.len() {
            0 => {}
            1 => rows.push(("Somebody here has a favour to ask.".into(), CREAM)),
            n => rows.push((format!("{n} people here have favours to ask."), CREAM)),
        }
        if let Some((_, kind)) = self.gathered.filter(|g| g.0 == p) {
            rows.insert(
                0,
                (format!("{} are gathering here, round a strange light.", crate::data::SPECIES[kind].name), AMBER),
            );
        }
        if rows.len() > 2 {
            let n = rows.len() - 1;
            rows.truncate(1);
            rows.push((format!("and {n} more favours"), DIM));
        }
        if rows.is_empty() {
            rows.push(("No open favours here.".into(), DIM));
        }
        if rows.len() < 2 {
            let mut who: Vec<&str> = self.relit.iter().filter(|r| r.0 == p).map(|r| r.1).collect();
            if !who.is_empty() {
                let mut s = format!("Lantern relit: {}", who.join(", "));
                while text_w(&s) > 280 {
                    who.pop();
                    s = format!("Lantern relit: {}, ...", who.join(", "));
                }
                rows.push((s, AMBER));
            }
        }
        if rows.len() < 2 {
            let mut to: Vec<&str> = next_to(p).filter(|&n| self.known(n)).map(|n| self.name(n)).collect();
            if next_to(p).any(|n| !self.known(n)) {
                to.push("somewhere new");
            }
            let mut s = format!("Leads to {}", to.join(", "));
            while text_w(&s) > 280 {
                to.pop();
                s = format!("Leads to {}, ...", to.join(", "));
            }
            rows.push((s, DIM));
        }
        rows
    }

    /// Everything the painted part of a page depends on.
    fn key(&self, page: usize) -> u64 {
        PLACES.iter().enumerate().filter(|p| p.1.page == page).fold(1, |k, (p, _)| {
            k * 7 % 0xffff_ffff_fffb + 1 + self.lit(p) as u64 + 2 * (self.known(p) as u64 + self.visible(p) as u64)
        })
    }
}

/// The open map screen: its cursor, and the pages painted so far.
#[derive(Default)]
pub struct Chart {
    pub cur: usize,
    turn: Option<(i32, usize)>,
    page: [Option<(u64, Sprite)>; 3],
    face: Option<(Outfit, Sprite)>,
    was: (i32, i32),
    slide: i32,
}

/// The places on a page, with their numbers.
fn on_page(page: usize) -> impl Iterator<Item = (usize, &'static Place)> {
    PLACES.iter().enumerate().filter(move |p| p.1.page == page)
}

impl Chart {
    pub fn open(&mut self, map: usize) {
        self.cur = place_of(map);
        (self.turn, self.slide) = (None, 0);
    }

    /// Moves the cursor; true if it went somewhere.
    pub fn steer(&mut self, pad: &Pad, v: &View) -> bool {
        if self.turn.is_some() {
            return false;
        }
        for (b, d) in WAYS {
            if !pad.hit(b) {
                continue;
            }
            let Some(n) = v.step(self.cur, d) else { return false };
            let (from, to) = (&PLACES[self.cur], &PLACES[n]);
            // Holding the button never turns the page, or it would flick back and forth.
            if from.page != to.page {
                if pad.repeating() {
                    return false;
                }
                self.turn = Some((0, from.page));
            }
            (self.was, self.slide) = (if from.page == to.page { (from.x, from.y) } else { (to.x, to.y) }, 6);
            self.cur = n;
            return true;
        }
        false
    }

    pub fn tick(&mut self) {
        self.slide = (self.slide - 1).max(0);
        self.turn = self.turn.and_then(|(t, p)| (t < TURN).then_some((t + 1, p)));
    }

    pub fn draw(&mut self, c: &mut Canvas, v: &View, t: i32) {
        let page = PLACES[self.cur].page;
        match self.turn {
            Some((k, old)) => {
                let u = k as f32 / TURN as f32;
                let y = (DEEP as f32 * RES as f32 * u * u * (3.0 - 2.0 * u)) as i32;
                self.sheet(c, v, old, -y, t);
                self.sheet(c, v, page, DEEP * RES - y, t);
            }
            None => self.sheet(c, v, page, 0, t),
        }
        let title = match page {
            0 => "Tarnholm",
            SOLMARK if v.known(place_of(DIMHAVEN)) => "Solmark",
            _ if v.known(place_of(LOW)) => "The outer isles",
            _ => "Out at sea",
        };
        c.panel(5, 4, text_w(title) + 18, 20);
        c.text(14, 9, title, AMBER);
        c.rect(0, DEEP, W, H - DEEP, NAVY);
        c.panel(0, DEEP, W, H - DEEP);
        for (i, (s, col, r)) in v.about(self.cur).iter().enumerate() {
            let y = DEEP + 6 + i as i32 * 13;
            c.text(12, y, s, *col);
            c.text_right(W - 12, y, r, if place_of(v.map) == self.cur { AMBER } else { DIM });
        }
    }

    /// One page with everything that moves on it, `oy` real pixels down the screen.
    fn sheet(&mut self, c: &mut Canvas, v: &View, page: usize, oy: i32, t: i32) {
        let key = v.key(page);
        if self.page[page].as_ref().is_none_or(|p| p.0 != key) {
            self.page[page] = Some((key, paint(v, page)));
        }
        c.org = (0, oy);
        c.blit(&self.page[page].as_ref().unwrap().1, 0, 0, false);
        self.sweep(c, v, page, t);
        self.drift(c, v, page, t);
        self.marks(c, v, page, t);
        self.ways_off(c, v, page, t);
        self.brackets(c, page, t);
        self.pin(c, v, page, t);
        c.org = (0, 0);
    }

    /// Lit beacons sweep the country with light.
    fn sweep(&self, c: &mut Canvas, v: &View, page: usize, t: i32) {
        for (p, q) in on_page(page) {
            if !v.known(p) || !v.lit(p) || (beacon(p).is_none() && MAPS[q.map].biome != Biome::Tower) {
                continue;
            }
            let (x, y) = lamp_at(q);
            glow(c, x, y, 26, 26, 0xfff0b0, 150);
            let a = t as f32 * 0.02 + p as f32;
            for s in [0.0, std::f32::consts::PI] {
                beam(c, x, y, a + s);
            }
            glow(c, x, y, 6, 6, 0xffffe8, 256);
        }
    }

    /// The Hush drifts wherever no light has reached.
    fn drift(&self, c: &mut Canvas, v: &View, page: usize, t: i32) {
        for (p, q) in on_page(page).filter(|_| page != SOLMARK) {
            if v.lit(p) || !v.visible(p) {
                continue;
            }
            for i in 0..4i32 {
                let a = t as f32 * 0.006 + i as f32 * 1.7 + p as f32;
                let (x, y) = (
                    q.x * RES + ((a.sin() * 20.0) as i32) + (i - 1) * 16 - 8,
                    q.y * RES + 14 - i * 13 + (a * 0.7).cos() as i32 * 3,
                );
                glow(c, x, y, 40, 11, 0xa9a2cc, 92);
            }
        }
    }

    /// What waits at each place: a relit lantern, a favour, a gathering, or only a question mark.
    fn marks(&self, c: &mut Canvas, v: &View, page: usize, t: i32) {
        for (p, q) in on_page(page) {
            let (x, y) = (q.x * RES, q.y * RES);
            if v.known(p) {
                if v.relit.iter().any(|r| r.0 == p) && self.cur != p {
                    c.rounded(x + 21, y - 6, 18, 24, 6, INK);
                    c.rounded(x + 23, y - 4, 14, 20, 5, 0x4a3f7c);
                    crate::features::rekindle::flame(c, x + 30, y + 13, 14, t + p as i32 * 9, 0xf07a3c, 0xffd86a);
                }
                if v.favours(p).next().is_some() && place_of(v.map) != p && self.cur != p {
                    let y = y - 36 - (t / 24 + p as i32) % 2 * 2;
                    let x = x - 46;
                    c.rounded(x + 14, y - 1, 18, 26, 6, INK);
                    c.rounded(x + 16, y + 1, 14, 22, 5, CREAM);
                    c.fine(x + 21, y + 5, 4, 9, 0xc8453c);
                    c.fine(x + 21, y + 16, 4, 4, 0xc8453c);
                }
                if let Some((_, kind)) = v.gathered.filter(|g| g.0 == p && (self.cur != p || t / 40 % 2 == 0)) {
                    crate::features::gather::draw_mark(c, x, y - 2, kind, t);
                }
            } else if v.visible(p) {
                for (r, k) in [(13, 0x5a4634), (11, 0xf4e6c0)] {
                    c.rounded(x - r, y - r, r * 2, r * 2, r, k);
                }
                c.text_flat(q.x, q.y - 5, "?", 0x7a5a40);
            }
        }
    }

    /// The way to the other page.
    fn ways_off(&self, c: &mut Canvas, v: &View, page: usize, t: i32) {
        for &(a, b) in roads() {
            let (a, b) = if PLACES[a].page == page { (a, b) } else { (b, a) };
            if PLACES[a].page != page || PLACES[b].page == page || !v.visible(a) || !v.visible(b) {
                continue;
            }
            let s = match page {
                0 if PLACES[b].page == SOLMARK && v.known(b) => "Solmark",
                0 if v.known(b) => "Outer isles",
                0 => "Out to sea",
                _ => "Tarnholm",
            };
            // Beside the way out, but two of them leave this page close together.
            let gap = if PLACES[b].page == SOLMARK { 6 } else { 16 };
            let (x, y) = (PLACES[a].x - text_w(s) - gap, DEEP - 15);
            c.text(x + 10, y, s, CREAM);
            let y = y * RES + 6 + (t / 20 % 2) * 2;
            for i in 0..8 {
                c.fine(x * RES - 1 + i, y + i, 17 - i * 2, 2, INK);
            }
            for i in 0..7 {
                c.fine(x * RES + 1 + i, y + i, 13 - i * 2, 1, AMBER);
            }
        }
    }

    /// Brackets round the chosen place, sliding there from the last one.
    fn brackets(&self, c: &mut Canvas, page: usize, t: i32) {
        let cur = &PLACES[self.cur];
        if cur.page == page {
            let k = self.slide;
            let (x, y) = ((cur.x * (6 - k) + self.was.0 * k) * RES / 6, (cur.y * (6 - k) + self.was.1 * k) * RES / 6);
            let g = 27 + (t / 16 % 2) * 2;
            for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                for (o, w, l, col) in [(0, 7, 17, INK), (2, 3, 13, AMBER)] {
                    let (px, py) = (x + sx * (g + 3 - o), y - 2 + sy * (g - 1 - o));
                    c.fine(if sx < 0 { px } else { px - l }, if sy < 0 { py } else { py - w }, l, w, col);
                    c.fine(if sx < 0 { px } else { px - w }, if sy < 0 { py } else { py - l }, w, l, col);
                }
            }
        }
    }

    /// You: a lantern-gold pin with your own face on it.
    fn pin(&mut self, c: &mut Canvas, v: &View, page: usize, t: i32) {
        let me = &PLACES[place_of(v.map)];
        if me.page == page {
            if self.face.as_ref().is_none_or(|(outfit, _)| *outfit != v.outfit) {
                self.face = Some((v.outfit, tiles::hero(&v.outfit)[1][0].clone()));
            }
            let Some((_, face)) = &self.face else { return };
            let (x, y) = (me.x * RES, me.y * RES - 46 - ((t as f32 * 0.09).sin() * 3.0) as i32);
            glow(c, x, y + 4, 34, 34, 0xffe08a, 120);
            for (r, tip, col) in [(18, 33, INK), (16, 29, AMBER)] {
                for i in 8..tip {
                    let w = (r - 2) * (tip - i) / (tip - 8);
                    c.fine(x - w, y + i, w * 2 + 1, 1, col);
                }
                c.rounded(x - r, y - r, r * 2, r * 2, r, col);
            }
            c.rounded(x - 13, y - 13, 26, 26, 13, 0x4a3f7c);
            let (fx, fy) = (face.w / 2, face.h / 3);
            for yy in -14..14i32 {
                for xx in -14..14i32 {
                    if xx * xx + yy * yy > 13 * 13 + 6 {
                        continue;
                    }
                    let (sx, sy) = (fx + xx, fy + yy + 1);
                    if sx < 0 || sy < 0 || sx >= face.w || sy >= face.h {
                        continue;
                    }
                    let p = face.px[(sy * face.w + sx) as usize];
                    if p != 0 {
                        c.dot(x + xx, y + yy, p & 0xffffff);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{KEEPERS, QUESTS};

    fn view(been: &[usize], map: usize, lit: bool) -> View {
        let mut flags = vec![lit; N_FLAGS];
        flags[F_ALWAYS] = true;
        let favours = QUESTS
            .iter()
            .enumerate()
            .map(|(quest, q)| Favour {
                quest,
                state: (quest % 3) as u8,
                ready: quest % 2 == 0,
                line: format!("{} - Kinds befriended: 30/30", q.name),
            })
            .collect();
        View {
            inside: MAPS[map].name,
            outfit: Outfit::default(),
            flags,
            been: (0..MAPS.len()).map(|m| been.contains(&m)).collect(),
            map,
            favours,
            gathered: Some((been.len() * 7 % PLACES.len(), 9)),
            relit: KEEPERS
                .iter()
                .enumerate()
                .map(|(k, r)| (k % PLACES.len(), r.name))
                .chain(KEEPERS.iter().map(|r| (3, r.name)))
                .collect(),
        }
    }

    const HOW: &str =
        "src/world/worldmap/mod.rs draws the map screen. Add a line to PLACES there, such as `at(0, NEW_MAP, x, \
        y, 20),` (page 0 is Tarnholm, 1 the outer isles, SOLMARK the land across the sea; keep 30 from its neighbours, on the side its exit points \
        to), or, if it is a cellar or hideout that shares a place's spot, add `(NEW_MAP, PLACE_MAP)` to INSIDE.";

    #[test]
    fn every_map_is_on_the_chart() {
        for (i, m) in MAPS.iter().enumerate() {
            assert!(
                listed(i).is_some() || m.biome == Biome::Indoor,
                "Map {i}, {}, is missing from the map screen. {HOW}",
                m.name
            );
            assert!(
                nearest(i, listed).is_some(),
                "Map {i}, {}, has no way out to any place on the map screen. {HOW}",
                m.name
            );
            assert_eq!(
                PLACES.iter().filter(|p| p.map == i).count() + INSIDE.iter().filter(|p| p.0 == i).count(),
                listed(i).is_some() as usize,
                "{} is listed twice. {HOW}",
                m.name
            );
        }
        for (i, a) in PLACES.iter().enumerate() {
            let n = MAPS[a.map].name;
            assert!(
                (24..=296).contains(&a.x) && (34..=142).contains(&a.y) && a.page <= SOLMARK,
                "{n} is too near the edge of the chart. {HOW}"
            );
            for b in &PLACES[i + 1..] {
                assert!(
                    a.page != b.page || (a.x - b.x).pow(2) + (a.y - b.y).pow(2) >= 900,
                    "{n} and {} overlap on the chart. {HOW}",
                    MAPS[b.map].name
                );
            }
        }
    }

    #[test]
    fn roads_match_the_doors() {
        let warp =
            |a: usize, b: usize| (0..MAPS.len()).any(|m| place_of(m) == a && doors(m).any(|to| place_of(to) == b));
        for &(a, b) in roads() {
            assert!(
                warp(a, b) && warp(b, a),
                "the chart draws a road between {} and {}, but no door joins them",
                MAPS[PLACES[a].map].name,
                MAPS[PLACES[b].map].name
            );
        }
        for m in 0..MAPS.len() {
            for to in doors(m) {
                let (a, b) = (place_of(m), place_of(to));
                assert!(
                    a == b || roads().contains(&(a.min(b), a.max(b))),
                    "no road drawn from {} to {}",
                    MAPS[m].name,
                    MAPS[to].name
                );
            }
        }
    }

    /// Wherever the player has been, in whatever order, the cursor gets from any visible place to any other.
    #[test]
    fn the_cursor_reaches_every_visible_place() {
        let mut rng = crate::battle::Rng(7);
        for round in 0..400 {
            // A random walk from home, of any length.
            let (mut been, mut m) = (vec![WICK], WICK);
            for _ in 0..round * 2 {
                let d: Vec<_> = doors(m).collect();
                m = d[rng.below(d.len() as u32) as usize];
                if !been.contains(&m) {
                    been.push(m);
                }
            }
            if round == 399 {
                been = (0..MAPS.len()).collect();
            }
            let v = view(&been, m, false);
            let all: Vec<usize> = (0..PLACES.len()).filter(|&p| v.visible(p)).collect();
            for &from in &all {
                let (mut seen, mut q) = (vec![from], vec![from]);
                while let Some(p) = q.pop() {
                    for d in 0..4 {
                        if let Some(n) = v.step(p, d) {
                            assert!(v.visible(n));
                            if !seen.contains(&n) {
                                seen.push(n);
                                q.push(n);
                            }
                        }
                    }
                }
                for &p in &all {
                    assert!(
                        seen.contains(&p),
                        "the map screen's cursor cannot get from {} to {} (been: {been:?}). Move one of them in \
                        PLACES, src/world/worldmap/mod.rs, so that one lies within 45 degrees of straight up, down, left or \
                        right of the other.",
                        MAPS[PLACES[from].map].name,
                        MAPS[PLACES[p].map].name
                    );
                }
            }
        }
    }

    #[test]
    fn the_panel_fits_and_gives_nothing_away() {
        for lit in [false, true] {
            for here in 0..MAPS.len() {
                for all in [false, true] {
                    let v = view(&if all { (0..MAPS.len()).collect() } else { vec![here] }, here, lit);
                    for p in 0..PLACES.len() {
                        let rows = v.about(p);
                        for (l, _, r) in &rows {
                            assert!(
                                text_w(l) + text_w(r) + if r.is_empty() { 0 } else { 8 } <= W - 24,
                                "too long for the map panel: {l} / {r}"
                            );
                            assert!(l.chars().chain(r.chars()).all(has_glyph), "{l} / {r}");
                        }
                        for (q, z) in PLACES.iter().enumerate() {
                            if !v.known(q) {
                                assert!(
                                    !rows.iter().any(|r| r.0.contains(MAPS[z.map].name)),
                                    "{} is given away",
                                    MAPS[z.map].name
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// Through the real menu: open, look around, close, and keep the places visited in the save.
    #[test]
    fn the_map_opens_from_the_menu_and_saves_what_you_have_seen() {
        use crate::{battle::Kin, game::Game};
        let start = |save: &str| {
            let mut g = Game::new(6, Some(save));
            for b in [0, Pad::A] {
                g.tick(b);
            }
            for _ in 0..200 {
                g.tick(0);
            }
            assert!(g.idle() && !g.party.is_empty(), "the save did not load");
            g
        };
        let mut g = Game::new(5, None);
        g.party = vec![Kin::new(3, 20)];
        for f in [F_START, F_BEACON, 0, 1, 2] {
            g.flags[f] = true;
        }
        let new = g.to_save().replace("pos 0 6 9 1", &format!("pos {HMOSS} 6 4 1"));
        // A save from before the map: same thing without the new line.
        let old: String = new.lines().filter(|l| !l.starts_with("been ")).map(|l| format!("{l}\n")).collect();
        assert_ne!(old, new);
        let mut g = start(&old);
        assert!([WICK, FERN, MOSS, HMOSS].iter().all(|&m| g.been[m]) && !g.been[CAVE]);
        // One with fewer maps in it, as after an update that adds some.
        assert!(start(&format!("{old}been 101\n")).been[..4] == [true, false, true, false]);
        for b in [Pad::START, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::A] {
            g.tick(b);
            g.tick(0);
        }
        let first = g.canvas.px.clone();
        for _ in 0..90 {
            g.tick(Pad::DOWN);
        }
        assert!(first != g.canvas.px && !g.idle());
        for _ in 0..2 {
            g.tick(Pad::B);
            g.tick(0);
        }
        assert!(g.idle(), "{}", g.debug());
        assert_eq!(start(&g.to_save()).been, g.been);
    }

    #[test]
    fn old_saves_remember_the_way_they_came() {
        let none = [(0, 0); QUESTS.len()];
        let mut flags = [false; N_FLAGS];
        flags[F_ALWAYS] = true;
        let names = |f: &[bool], q: &[(u8, i32)], at: &[usize]| {
            let b = retrace(f, q, at);
            (0..MAPS.len()).filter(|&m| b[m]).collect::<Vec<_>>()
        };
        assert_eq!(names(&flags, &none, &[LODGE]), [WICK, LODGE]);
        // Standing in Kilnrow with nothing else to show for it still means having come through the caves.
        flags[F_START] = true;
        assert_eq!(names(&flags, &none, &[KILN, HMOSS]), [WICK, LODGE, FERN, MOSS, CAVE, KILN, HMOSS]);
        // Beating Warden Marlo and going home again does not forget the coast.
        flags[8] = true;
        let far = names(&flags, &none, &[LODGE]);
        assert!(
            [KILN, SHORE, SALT].iter().all(|m| far.contains(m))
                && ![MARSH, LOW, FELL, CSALT].iter().any(|m| far.contains(m)),
            "{far:?}"
        );
        let mut asked = none;
        asked[8] = (1, 0);
        assert!(names(&flags, &asked, &[LODGE]).contains(&VAULT));
    }
}
