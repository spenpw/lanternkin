//! The map screen: a painted chart of Tarnholm and the outer isles.
//!
//! To add a map to it, add one line to `PLACES`. Land, scenery, roads and the text all follow from the map itself.
//! Rooms (`Biome::Indoor`) need nothing: they belong to whatever their door opens onto.
use crate::data::look;
use crate::engine::gfx::*;
use crate::game::Pad;
use crate::world::houses::region;
use crate::world::maps::*;
use crate::world::tiles::{self, blob, cloud, hash, put};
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
    at(1, LOW, 150, 138, 18),
    at(1, RIME, 72, 126, 25),
    at(1, ASH, 58, 72, 24),
    at(1, CIDER, 134, 100, 17),
    at(1, NIGHT, 170, 66, 18),
    at(1, STAR, 138, 36, 15),
    at(1, FLATS, 226, 124, 26),
    at(1, FOUNDRY, 278, 92, 21),
];
/// Maps that are not rooms but still share the spot of the place around them, as (map, place's map): a cellar, a
/// hideout.
const INSIDE: &[(usize, usize)] = &[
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
];
/// Height of the chart in logical pixels; the text panel covers the rest.
const DEEP: i32 = 178;
const TURN: i32 = 22;

/// What the chart needs to know about the game.
pub struct View {
    pub flags: Vec<bool>,
    pub been: Vec<bool>,
    pub map: usize,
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
    MAPS[m].all().filter_map(|e| if let Ent::Warp(to, ..) = e { Some(*to) } else { None })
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
    nearest(m, |n| Some(MAPS[n].lit_by).filter(|_| MAPS[n].biome != Biome::Cave)).unwrap_or(F_ALWAYS)
}
fn beacon(p: usize) -> Option<usize> {
    MAPS[PLACES[p].map].all().find_map(|e| if let Ent::Beacon(n) = e { Some(*n) } else { None })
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
                Ent::Item(i, ..) => flags[item_flag(i)],
                Ent::Keeper(k, _) => flags[k],
                Ent::Guardian(_, _, f) => flags[f],
                Ent::Beacon(n) => flags[F_BEACON + n],
                Ent::Asker(q, ..) => quests[q].0 > 0,
                Ent::Boss => flags[F_END],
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
        self.known(p) || next_to(p).any(|n| self.known(n))
    }
    fn lit(&self, p: usize) -> bool {
        self.flags[light(p)]
    }
    fn favours(&self, p: usize) -> impl Iterator<Item = &Favour> {
        self.favours.iter().filter(move |f| {
            f.state < 2
                && self.known(p)
                && (0..MAPS.len())
                    .any(|m| place_of(m) == p && MAPS[m].all().any(|e| matches!(e, Ent::Asker(q, ..) if *q == f.quest)))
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
        let name = |n: usize| if self.known(n) { MAPS[PLACES[n].map].name } else { "somewhere new" };
        let row = |s: String, c: Rgb| (s, c, String::new());
        if !self.known(p) {
            let from = next_to(p).find(|&n| self.known(n)).map_or("nowhere", name);
            let sea = next_to(p).any(|n| self.known(n) && PLACES[n].page != PLACES[p].page);
            return [
                row("Unexplored".into(), DIM),
                row(
                    if sea {
                        format!("The ferry from {from} sails this way.")
                    } else {
                        format!("There is a way here from {from}.")
                    },
                    CREAM,
                ),
                row("Nobody has drawn this part of the chart yet.".into(), DIM),
                row(String::new(), DIM),
            ];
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
            format!("In: {}", MAPS[self.map].name)
        };
        let lamp = |n: usize| ["Moss", "Kiln", "Salt"][n];
        let on = self.lit(p);
        let sky = match (beacon(p), light(p)) {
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
        };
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
        if let Some((_, sp)) = self.gathered.filter(|g| g.0 == p) {
            rows.insert(
                0,
                (format!("{} are gathering here, round a strange light.", crate::data::SPECIES[sp].name), AMBER),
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
            let mut to: Vec<&str> = next_to(p).filter(|&n| self.known(n)).map(name).collect();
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
        let (b, a) = (rows.remove(1), rows.remove(0));
        [
            (MAPS[m].name.into(), AMBER, right),
            row(sky, if on { 0xffe9a0 } else { 0x9fb0e0 }),
            row(a.0, a.1),
            row(b.0, b.1),
        ]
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
    page: [Option<(u64, Sprite)>; 2],
    face: Option<Sprite>,
    was: (i32, i32),
    slide: i32,
}

impl Chart {
    pub fn open(&mut self, map: usize) {
        self.cur = place_of(map);
        (self.turn, self.slide) = (None, 0);
    }
    /// Moves the cursor; true if it went somewhere.
    pub fn steer(&mut self, p: &Pad, v: &View) -> bool {
        if self.turn.is_some() {
            return false;
        }
        for (b, d) in [(Pad::UP, UP), (Pad::DOWN, DOWN), (Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT)] {
            if !p.hit(b) {
                continue;
            }
            let Some(n) = v.step(self.cur, d) else { return false };
            let (from, to) = (&PLACES[self.cur], &PLACES[n]);
            // Holding the button never turns the page, or it would flick back and forth.
            if from.page != to.page {
                if p.repeating() {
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
        let here = |p: &&(usize, &Place)| p.1.page == page;
        let all: Vec<(usize, &Place)> = PLACES.iter().enumerate().collect();
        // Lit beacons sweep the country with light.
        for (p, q) in all.iter().filter(here) {
            if !v.known(*p) || !v.lit(*p) || (beacon(*p).is_none() && MAPS[q.map].biome != Biome::Tower) {
                continue;
            }
            let (x, y) = lamp_at(q);
            glow(c, x, y, 26, 26, 0xfff0b0, 150);
            let a = t as f32 * 0.02 + *p as f32;
            for s in [0.0, std::f32::consts::PI] {
                beam(c, x, y, a + s);
            }
            glow(c, x, y, 6, 6, 0xffffe8, 256);
        }
        // The Hush drifts wherever no light has reached.
        for (p, q) in all.iter().filter(here) {
            if v.lit(*p) || !v.visible(*p) {
                continue;
            }
            for i in 0..4i32 {
                let a = t as f32 * 0.006 + i as f32 * 1.7 + *p as f32;
                let (x, y) = (
                    q.x * RES + ((a.sin() * 20.0) as i32) + (i - 1) * 16 - 8,
                    q.y * RES + 14 - i * 13 + (a * 0.7).cos() as i32 * 3,
                );
                glow(c, x, y, 40, 11, 0xa9a2cc, 92);
            }
        }
        for (p, q) in all.iter().filter(here) {
            let (x, y) = (q.x * RES, q.y * RES);
            if v.known(*p) {
                if v.relit.iter().any(|r| r.0 == *p) && self.cur != *p {
                    c.rounded(x + 21, y - 6, 18, 24, 6, INK);
                    c.rounded(x + 23, y - 4, 14, 20, 5, 0x4a3f7c);
                    crate::features::rekindle::flame(c, x + 30, y + 13, 14, t + *p as i32 * 9, 0xf07a3c, 0xffd86a);
                }
                if v.favours(*p).next().is_some() && place_of(v.map) != *p && self.cur != *p {
                    let y = y - 36 - (t / 24 + *p as i32) % 2 * 2;
                    let x = x - 46;
                    c.rounded(x + 14, y - 1, 18, 26, 6, INK);
                    c.rounded(x + 16, y + 1, 14, 22, 5, CREAM);
                    c.fine(x + 21, y + 5, 4, 9, 0xc8453c);
                    c.fine(x + 21, y + 16, 4, 4, 0xc8453c);
                }
                if let Some((_, sp)) = v.gathered.filter(|g| g.0 == *p && (self.cur != *p || t / 40 % 2 == 0)) {
                    crate::features::gather::draw_mark(c, x, y - 2, sp, t);
                }
            } else if v.visible(*p) {
                for (r, k) in [(13, 0x5a4634), (11, 0xf4e6c0)] {
                    c.rounded(x - r, y - r, r * 2, r * 2, r, k);
                }
                c.text_flat(q.x, q.y - 5, "?", 0x7a5a40);
            }
        }
        // The way to the other page.
        for &(a, b) in roads() {
            let (a, b) = if PLACES[a].page == page { (a, b) } else { (b, a) };
            if PLACES[a].page != page || PLACES[b].page == page || !v.visible(a) || !v.visible(b) {
                continue;
            }
            let s = match page {
                0 if v.known(b) => "Outer isles",
                0 => "Out to sea",
                _ => "Tarnholm",
            };
            let (x, y) = (PLACES[a].x - text_w(s) - 16, DEEP - 15);
            c.text(x + 10, y, s, CREAM);
            let y = y * RES + 6 + (t / 20 % 2) * 2;
            for i in 0..8 {
                c.fine(x * RES - 1 + i, y + i, 17 - i * 2, 2, INK);
            }
            for i in 0..7 {
                c.fine(x * RES + 1 + i, y + i, 13 - i * 2, 1, AMBER);
            }
        }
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
        // You: a lantern-gold pin with your own face on it.
        let me = &PLACES[place_of(v.map)];
        if me.page == page {
            let face = self.face.get_or_insert_with(|| tiles::person(look::HERO, true)[1][0].clone());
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
        c.org = (0, 0);
    }
}

/// Soft light or mist, in real pixels.
fn glow(c: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, col: Rgb, k: u32) {
    for y in -ry..=ry {
        for x in -rx..=rx {
            let d = (x as f32 / rx as f32).powi(2) + (y as f32 / ry as f32).powi(2);
            if d < 1.0 {
                c.blend_dot(cx + x, cy + y, col, (k as f32 * (1.0 - d)) as u32);
            }
        }
    }
}
fn beam(c: &mut Canvas, cx: i32, cy: i32, a: f32) {
    let (s, k) = a.sin_cos();
    for y in -46..=46i32 {
        for x in -78..=78i32 {
            // Squashed, as if seen from a little above.
            let (u, v) = (x as f32, y as f32 * 1.7);
            let (along, off) = (u * k + v * s, (v * k - u * s).abs());
            if along < 6.0 || along > 78.0 || off > along * 0.2 {
                continue;
            }
            c.blend_dot(
                cx + x,
                cy + y,
                0xfff4bc,
                ((1.0 - along / 78.0) * (1.0 - off / (along * 0.2)).min(0.6) * 220.0) as u32,
            );
        }
    }
}
/// Centre of the lamp room, in real pixels.
fn lamp_at(q: &Place) -> (i32, i32) {
    if MAPS[q.map].biome == Biome::Tower {
        (q.x * RES, q.y * RES - 34)
    } else {
        (q.x * RES + 20, q.y * RES - 32)
    }
}

// ---------------------------------------------------------------- painting
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Points along a road, a gentle bend in real pixels.
fn trail(a: &Place, b: &Place) -> Vec<(i32, i32)> {
    let (x0, y0) = ((a.x * RES) as f32, (a.y * RES) as f32);
    // The ferry leaves by the bottom of the page.
    let (x1, y1) = if a.page == b.page {
        ((b.x * RES) as f32, (b.y * RES) as f32)
    } else {
        (x0 + 8.0, (DEEP * RES) as f32)
    };
    let bend = if hash(a.map as i32, b.map as i32) % 2 == 0 { 0.16 } else { -0.16 };
    let (mx, my) = ((x0 + x1) / 2.0 - (y1 - y0) * bend, (y0 + y1) / 2.0 + (x1 - x0) * bend);
    let n = (x1 - x0).hypot(y1 - y0) as i32 + 1;
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let f = |a: f32, m: f32, b: f32| a * (1.0 - t) * (1.0 - t) + 2.0 * m * t * (1.0 - t) + b * t * t;
            ((f(x0, mx, x1) + (i as f32 * 0.16).sin() * 1.6) as i32, f(y0, my, y1) as i32)
        })
        .collect()
}

/// Paints a page: sea, land, roads, scenery, landmarks, then the Hush over whatever is still dark.
/// Country nobody has walked yet is left as bare paper with a pencilled coast.
fn paint(v: &View, page: usize) -> Sprite {
    let (w, h) = (PW, DEEP * RES);
    let mut s = Sprite { w, h, px: vec![0xff000000; (w * h) as usize] };
    let on_page: Vec<(usize, &Place)> = PLACES.iter().enumerate().filter(|p| p.1.page == page).collect();
    // Isles nobody has heard of are left off the chart; Tarnholm's own outline is common knowledge.
    let shown = |p: usize| page == 0 || v.visible(p);
    let mut land: Vec<(f32, f32, f32)> =
        on_page.iter().filter(|p| shown(p.0)).map(|p| (p.1.x as f32, p.1.y as f32, p.1.r as f32)).collect();
    let near = |x: i32, y: i32| on_page.iter().min_by_key(|p| (p.1.x - x).pow(2) + (p.1.y - y).pow(2)).unwrap().0;
    land.extend(
        LAND.iter()
            .filter(|l| l.0 == page && shown(near(l.1, l.2)))
            .map(|l| (l.1 as f32, l.2 as f32, l.3 as f32)),
    );

    // Slow-changing fields on a coarse grid, blended between its points.
    const G: i32 = 4;
    let (gw, gh) = (w / G + 2, h / G + 2);
    let mut grid = vec![[0f32; 3]; (gw * gh) as usize];
    let mut owner = vec![0usize; (gw * gh) as usize];
    for gy in 0..gh {
        for gx in 0..gw {
            let (x, y) = ((gx * G) as f32 / RES as f32, (gy * G) as f32 / RES as f32);
            let mut l = -99f32;
            for a in &land {
                let d = a.2 - (x - a.0).hypot((y - a.1) * 1.12);
                let k = (10.0 - (l - d).abs()).max(0.0) / 10.0;
                l = l.max(d) + k * k * 2.5;
            }
            let far = |f: &dyn Fn(usize) -> bool| {
                on_page
                    .iter()
                    .filter(|p| f(p.0))
                    .map(|p| (x - p.1.x as f32).hypot(y - p.1.y as f32))
                    .fold(200f32, f32::min)
            };
            let i = (gy * gw + gx) as usize;
            grid[i] = [l, far(&|p| v.lit(p)) - far(&|p| !v.lit(p)), far(&|p| v.known(p)) - far(&|p| !v.known(p))];
            owner[i] = near(x as i32, y as i32);
        }
    }
    let at = |x: i32, y: i32| {
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        let (gx, gy, u, t) = (x / G, y / G, (x % G) as f32 / G as f32, (y % G) as f32 / G as f32);
        let i = (gy * gw + gx) as usize;
        let j = i + gw as usize;
        std::array::from_fn::<f32, 3, _>(|k| {
            (grid[i][k] * (1.0 - u) + grid[i + 1][k] * u) * (1.0 - t)
                + (grid[j][k] * (1.0 - u) + grid[j + 1][k] * u) * t
        })
    };
    // How far inland, in logical pixels, with a ragged coast.
    let shore: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            at(x, y)[0] + (cloud(x, y, 34) - 0.5) * 11.0 + (cloud(x + 90, y, 11) - 0.5) * 5.0
        })
        .collect();
    let inland = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= w || y >= h {
            -50.0
        } else {
            shore[(y * w + x) as usize]
        }
    };
    let who = |x: i32, y: i32| {
        let (x, y) = (x + ((cloud(x, y, 22) - 0.5) * 26.0) as i32, y + ((cloud(x, y + 70, 22) - 0.5) * 26.0) as i32);
        owner[(y.clamp(0, h - 1) / G * gw + x.clamp(0, w - 1) / G) as usize]
    };
    let paper = |x: i32, y: i32| smooth(-5.0, 5.0, at(x, y)[2] + (cloud(x, y, 18) - 0.5) * 16.0);

    for y in 0..h {
        for x in 0..w {
            let d = inland(x, y);
            let n = hash(x, y);
            let c = if d <= 0.0 {
                // A little cliff below every south-facing coast, foam, then the old mapmakers' ripple lines.
                let drop = (1..=7).find(|k| inland(x, y - k) > 0.0);
                let bare = paper(x, y);
                let sea = if let Some(k) = drop {
                    let c = if k <= 1 {
                        0x6a5040
                    } else if k > 6 {
                        0xd6f2f2
                    } else if (x / 3 + (n % 2) as i32) % 4 == 0 {
                        0x8a6a4c
                    } else {
                        0xa88460
                    };
                    mix(c, 0x9a8468, bare)
                } else if d > -1.1 {
                    0xd6f2f2
                } else if d > -2.2 {
                    0x8accE4
                } else {
                    let deep = smooth(-4.0, -34.0, d);
                    let base = mix(0x5aa2d2, 0x3a72ac, deep);
                    let ring = [(-5.2f32, 0.62), (-9.2, 0.40), (-14.5, 0.22)]
                        .iter()
                        .find(|r| (d - r.0).abs() < 0.42)
                        .map_or(0.0, |r| r.1);
                    let gap = cloud(x + 31, y, 15) > 0.3;
                    let row = y.div_euclid(26);
                    let along = (x + row * 57 + (hash(row, 5) % 40) as i32).rem_euclid(104);
                    let crest = y.rem_euclid(26) - 10 - ((along % 12) - 6).abs() / 3;
                    if ring > 0.0 && gap {
                        mix(base, 0xb8e4f0, ring)
                    } else if d < -20.0 && along < 24 && crest == 0 {
                        mix(base, 0xb8e4f0, 0.5)
                    } else if cloud(x, y, 44) > 0.6 {
                        mix(base, 0x2f5f95, 0.14)
                    } else {
                        base
                    }
                };
                sea
            } else {
                let map = &MAPS[PLACES[who(x, y)].map];
                let g = region(map.biome).grass;
                let g = match map.biome {
                    Biome::Cave | Biome::Tower => [0x9a94a4, 0xa6a0ae, 0xb2acb8],
                    Biome::Marsh => [0x5f9068, 0x6a9a70, 0x78a67c],
                    _ => g,
                };
                let lie = cloud(x, y, 30) * 0.7 + cloud(x, y, 9) * 0.3;
                let mut c = if d < 0.8 {
                    0x6f5a48
                } else if d < 2.6 && map.biome != Biome::Snow {
                    if n % 6 == 0 {
                        0xe0c890
                    } else {
                        0xf0dca8
                    }
                } else {
                    let c = g[if lie > 0.56 {
                        2
                    } else if lie > 0.42 {
                        1
                    } else {
                        0
                    }];
                    if n % 19 == 0 {
                        mix(c, 0x2a4a48, 0.14)
                    } else {
                        c
                    }
                };
                let bare = paper(x, y);
                if bare > 0.0 {
                    let grain = (cloud(x, y, 26) * 0.6 + (n & 15) as f32 / 40.0).min(1.0);
                    let mut q = mix(0xf2e2b8, 0xdcc592, grain);
                    if d < 0.8 {
                        q = 0x8a6c50;
                    } else if d < 5.5 && (x + y) % 6 == 0 {
                        q = mix(q, 0x8a6c50, 0.45);
                    }
                    // Paint dries darkest where a wash ends.
                    if bare < 0.5 && d >= 0.8 {
                        c = mix(c, 0x3a4a50, bare * 0.35);
                    }
                    c = mix(c, q, bare);
                }
                c
            };
            put(&mut s, x, y, c);
        }
    }

    // Roads: trodden over land, dashed over water, and only pencilled in towards the unknown.
    let mut busy: Vec<(i32, i32)> = vec![];
    for &(a, b) in roads() {
        let (a, b) = if PLACES[a].page == page { (a, b) } else { (b, a) };
        if PLACES[a].page != page || !v.visible(a) || !v.visible(b) || !(v.known(a) || v.known(b)) {
            continue;
        }
        let pts = trail(&PLACES[a], &PLACES[b]);
        let sure = v.known(a) && v.known(b);
        for pass in 0..2 {
            for (i, &(x, y)) in pts.iter().enumerate() {
                let dry = inland(x, y) > 0.5;
                if dry && sure && paper(x, y) < 0.6 {
                    let r = if pass == 0 { 4 } else { 2 };
                    for yy in -r..=r {
                        for xx in -r..=r {
                            if xx * xx + yy * yy <= r * r + 1 && inland(x + xx, y + yy) > 0.0 {
                                put(
                                    &mut s,
                                    x + xx,
                                    y + yy,
                                    if pass == 0 {
                                        0x9a7a58
                                    } else if hash(x + xx, y + yy) % 7 == 0 {
                                        0xd4aa78
                                    } else {
                                        0xe9c896
                                    },
                                );
                            }
                        }
                    }
                } else if i % 13 < if dry { 6 } else { 8 } {
                    if pass == 1 {
                        tiles::rect(&mut s, x - 1, y - 1, 3, 3, if dry { 0x8a6c50 } else { 0xf6f0dc });
                    } else if !dry {
                        tiles::rect(&mut s, x - 1, y + 1, 4, 2, 0x2f5f95);
                    }
                }
            }
        }
        busy.extend(pts.iter().step_by(6));
    }

    // Scenery, and a landmark for each place, back to front.
    let art = Art::get();
    let mut list: Vec<(i32, i32, &Sprite)> = vec![];
    for gy in 0..h / 15 {
        for gx in 0..w / 17 {
            let n = hash(gx * 3 + 1, gy * 5 + page as i32 * 77);
            let (x, y) = (gx * 17 + (n % 11) as i32 + gy % 2 * 8, gy * 15 + (n >> 5) as i32 % 9);
            let p = who(x, y);
            if !v.known(p) || paper(x, y) > 0.35 || inland(x, y) < 6.0 || inland(x, y - 14) < 1.0 {
                continue;
            }
            if on_page
                .iter()
                .any(|q| ((q.1.x * RES - x) as f32 / 40.0).hypot((q.1.y * RES + 2 - y) as f32 / 30.0) < 1.0)
            {
                continue;
            }
            if busy.iter().any(|q| (q.0 - x).pow(2) + (q.1 - y + 5).pow(2) < 190) {
                continue;
            }
            let k = (n >> 9) as usize % 12;
            if let Some(a) = scenery(MAPS[PLACES[p].map].biome, k) {
                list.push((y, x, &art.0[a]));
            }
        }
    }
    for (p, q) in &on_page {
        if !v.known(*p) {
            continue;
        }
        let (x, y, m) = (q.x * RES, q.y * RES, &MAPS[q.map]);
        let lit = v.lit(*p);
        if beacon(*p).is_some() {
            list.push((y + 2, x + 20, &art.0[if lit { LAMP_ON } else { LAMP_OFF }]));
        }
        if m.roof != 0 {
            let r = &art.0[HOUSE + ROOFS.iter().position(|r| *r == m.roof).unwrap_or(0)];
            for (dx, dy) in [(-18, -2), (2, -9), (-4, 13)] {
                list.push((y + dy, x + dx, r));
            }
            continue;
        }
        for &(dx, dy, a) in landmark(m.biome, lit) {
            list.push((y + dy, x + dx, &art.0[a]));
        }
    }
    list.sort_by_key(|l| (l.0, l.1));
    for (y, x, a) in list {
        for sx in -a.w / 3..=a.w / 3 {
            for sy in -2..=2 {
                if sx * sx * 36 + sy * sy * a.w * a.w <= a.w * a.w * 4 {
                    let (px, py) = (x + sx, y + sy);
                    if px >= 0 && py >= 0 && px < w && py < h {
                        let i = (py * w + px) as usize;
                        s.px[i] = 0xff000000 | mix(s.px[i] & 0xffffff, INK, 0.25);
                    }
                }
            }
        }
        stamp(&mut s, a, x - a.w / 2, y - a.h + 2);
    }

    // The Hush: no colour, no warmth.
    for y in 0..h {
        for x in 0..w {
            let k = smooth(-11.0, 11.0, at(x, y)[1] + (cloud(x + 200, y, 26) - 0.5) * 18.0);
            if k <= 0.0 {
                continue;
            }
            let i = (y * w + x) as usize;
            let c = s.px[i] & 0xffffff;
            let grey = ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 5 + (c & 255) * 2) / 10;
            let dull = mix(mix(c, grey << 16 | grey << 8 | grey, 0.62), 0x3a3560, 0.40);
            s.px[i] = 0xff000000 | mix(c, dull, if shore[i] > 0.0 { k * (1.0 - 0.3 * paper(x, y)) } else { k });
        }
    }
    compass(&mut s, 296 * RES, 154 * RES);
    s
}
fn stamp(s: &mut Sprite, a: &Sprite, x: i32, y: i32) {
    for yy in 0..a.h {
        for xx in 0..a.w {
            let p = a.px[(yy * a.w + xx) as usize];
            if p != 0 {
                put(s, x + xx, y + yy, p & 0xffffff);
            }
        }
    }
}
fn compass(s: &mut Sprite, cx: i32, cy: i32) {
    for r in [27.0f32, 22.0] {
        for i in 0..400 {
            let a = i as f32 * 0.0157;
            put(s, cx + (a.cos() * r) as i32, cy + (a.sin() * r) as i32, 0xd8c08a);
        }
    }
    for (dir, long, light, dark) in [(0.785f32, 13.0f32, 0xd8c08a, 0xa8854f), (0.0, 25.0, 0xfdf3d8, 0xb9793f)] {
        for y in -27..=27i32 {
            for x in -27..=27i32 {
                let (sn, cs) = dir.sin_cos();
                let (u, v) = (x as f32 * cs + y as f32 * sn, y as f32 * cs - x as f32 * sn);
                let (a, b) = (u.abs().max(v.abs()), u.abs().min(v.abs()));
                if a / long + b / 5.0 > 1.0 {
                    continue;
                }
                let up = v < 0.0 && v.abs() > u.abs() && dir == 0.0;
                put(
                    s,
                    cx + x,
                    cy + y,
                    if (u * v > 0.0) ^ (u.abs() > v.abs()) {
                        if up {
                            0x9a3a3a
                        } else {
                            dark
                        }
                    } else if up {
                        0xe8584f
                    } else {
                        light
                    },
                );
            }
        }
    }
}

const TREE: usize = 0;
const PINE: usize = 1;
const SNOWPINE: usize = 2;
const PEAK: usize = 3;
const SNOWPEAK: usize = 4;
const APPLE: usize = 5;
const NIGHTTREE: usize = 6;
const DEAD: usize = 7;
const REED: usize = 8;
const TUFT: usize = 9;
const ROCK: usize = 10;
const CRYSTAL: usize = 11;
const MOUTH: usize = 12;
const VOLCANO: usize = 13;
const WORKS: usize = 14;
const POST: usize = 15;
const LAMP_OFF: usize = 16;
const LAMP_ON: usize = 17;
const TOWER_OFF: usize = 18;
const TOWER_ON: usize = 19;
const GROVE: usize = 20;
const STORM: usize = 21;
const PALM: usize = 22;
const BOAT: usize = 23;
const STAR_STONE: usize = 24;
const GOLD: usize = 25;
const HOUSE: usize = 26;
/// Village roofs that have their own little houses. Any other colour borrows the first.
const ROOFS: [u32; 5] = [0xc65a45, 0x4f9a68, 0xd98a3f, 0x4a7fc0, 0x4f8f9a];

fn scenery(b: Biome, k: usize) -> Option<usize> {
    let set: [Option<usize>; 4] = match b {
        Biome::Forest => [Some(TREE), Some(PINE), Some(PINE), Some(TREE)],
        Biome::Fell => [Some(PEAK), Some(ROCK), Some(PEAK), Some(PINE)],
        Biome::Cave => [Some(PEAK), Some(ROCK), Some(PINE), None],
        Biome::Snow => [Some(SNOWPINE), Some(SNOWPEAK), Some(SNOWPINE), None],
        Biome::Ash => [Some(DEAD), Some(ROCK), None, None],
        Biome::Flats => [Some(GOLD), Some(GOLD), Some(DEAD), None],
        Biome::Orchard => [Some(APPLE), Some(APPLE), Some(APPLE), Some(TUFT)],
        Biome::Night => [Some(NIGHTTREE), Some(NIGHTTREE), Some(CRYSTAL), None],
        Biome::Foundry | Biome::Tower => [Some(ROCK), Some(ROCK), None, None],
        Biome::Star => [Some(CRYSTAL), Some(NIGHTTREE), None, None],
        Biome::Marsh => [Some(REED), Some(REED), None, Some(REED)],
        Biome::Shore => [Some(PALM), Some(TUFT), None, Some(PALM)],
        Biome::Meadow | Biome::Indoor => [Some(TREE), Some(TUFT), Some(PINE), Some(TREE)],
    };
    set[k % 4]
}
/// What marks a place without houses, as (x, y, picture) around its middle.
fn landmark(b: Biome, lit: bool) -> &'static [(i32, i32, usize)] {
    match b {
        Biome::Cave => &[(0, 12, MOUTH)],
        Biome::Tower => {
            if lit {
                &[(0, 12, TOWER_ON)]
            } else {
                &[(0, 12, TOWER_OFF)]
            }
        }
        Biome::Forest => &[(0, 12, GROVE), (-20, 9, PINE), (19, 10, PINE)],
        Biome::Fell => &[(8, 4, PEAK), (-10, 11, SNOWPEAK), (17, 13, ROCK)],
        Biome::Snow => &[(9, 3, SNOWPEAK), (-9, 11, SNOWPEAK), (16, 13, SNOWPINE)],
        Biome::Ash => &[(0, 14, VOLCANO)],
        Biome::Flats => &[(0, 10, STORM)],
        Biome::Orchard => &[(-12, 4, APPLE), (12, 5, APPLE), (0, 14, APPLE)],
        Biome::Night => &[(0, 11, NIGHTTREE), (-15, 6, NIGHTTREE), (15, 13, CRYSTAL)],
        Biome::Foundry => &[(0, 13, WORKS)],
        Biome::Star => &[(0, 12, STAR_STONE)],
        Biome::Marsh => &[(-14, 4, REED), (13, 2, REED), (-9, 14, REED), (15, 13, REED), (0, 9, POST)],
        Biome::Shore => &[(-12, 6, PALM), (8, 13, BOAT)],
        Biome::Meadow | Biome::Indoor => &[(0, 9, POST), (-15, 7, TREE), (16, 12, TUFT)],
    }
}

/// The chart's little pictures, painted once.
struct Art(Vec<Sprite>);
impl Art {
    fn get() -> &'static Art {
        static A: OnceLock<Art> = OnceLock::new();
        A.get_or_init(Art::new)
    }
    fn new() -> Art {
        use S::*;
        let draw = |n: i32, pal: &[Rgb], sh: &[S]| {
            let mut p = Painter::new(n, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        let tree = |leaf: Rgb, fruit: Option<Rgb>| {
            let mut a = draw(
                24,
                &[0x7a5040, leaf],
                &[
                    L(12., 21., 1.8, 12., 14., 1.6, 0),
                    E(7.5, 11., 5., 4.6, 0., 1),
                    E(16.5, 11., 5., 4.6, 0., 1),
                    E(12., 7.5, 6.4, 5.6, 0., 1),
                ],
            );
            if let Some(c) = fruit {
                for (x, y) in [(7, 11), (12, 6), (16, 12), (11, 12), (17, 7)] {
                    blob(&mut a, x, y, 1, 1, c);
                }
            }
            a
        };
        let pine = |leaf: Rgb, snow: bool| {
            let mut v = vec![
                L(11., 20., 1.5, 11., 15., 1.5, 0),
                P(&[(3., 17.5), (11., 8.), (19., 17.5)], 1),
                P(&[(5., 12.), (11., 4.), (17., 12.)], 1),
                P(&[(7., 7.), (11., 1.), (15., 7.)], if snow { 2 } else { 1 }),
            ];
            if snow {
                v.push(M(8., 11., 2., 1.2, 0., 2));
                v.push(M(13., 15., 3., 1.2, 0., 2));
            }
            draw(22, &[0x7a5040, leaf, 0xf4faff], &v)
        };
        let peak = |rock: Rgb, snow: bool| {
            let mut a = draw(
                40,
                &[rock],
                &[P(&[(2., 37.), (12., 20.), (16., 14.), (20., 5.), (25., 13.), (30., 22.), (38., 37.)], 0)],
            );
            for y in 0..40 {
                for x in 0..40i32 {
                    let i = (y * 40 + x) as usize;
                    if a.px[i] == 0 {
                        continue;
                    }
                    let c = a.px[i] & 0xffffff;
                    // Lit from the west, with a ragged ridge between light and shade.
                    let ridge = 20 + (y - 5) / 5 + [0, 1, 2, 1, -1, -2][(y / 2 % 6) as usize];
                    let edge = 13 + [0, 3, 1, 4, 2, 0, 3][(x / 2 % 7) as usize];
                    let c = if snow && y < edge {
                        if x < ridge {
                            0xf8fcff
                        } else {
                            0xc4d2ea
                        }
                    } else if x >= ridge {
                        mix(c, 0x3a3058, 0.38)
                    } else if hash(x / 2, y / 2) % 9 == 0 {
                        ramp(rock, 1)
                    } else {
                        c
                    };
                    a.px[i] = 0xff000000 | c;
                }
            }
            a
        };
        let lamp = |n: i32, on: bool| {
            let k = n as f32 / 40.0;
            let mut v = vec![];
            let bands = 5;
            for i in 0..bands {
                let (a, b) = (37.0 - i as f32 * 4.6, 37.0 - (i + 1) as f32 * 4.6);
                let wd = |y: f32| 3.4 + (y - 14.0) * 0.13;
                v.push(Q(
                    [(20. - wd(a), a), (20. - wd(b), b), (20. + wd(b), b), (20. + wd(a), a), (0., 0.), (0., 0.)]
                        .map(|p| (p.0 * k, p.1 * k)),
                    4,
                    (i % 2) as u8,
                ));
            }
            v.extend([
                M(20. * k, 35. * k, 1.4 * k, 2.4 * k, 0., 4),
                L(15.4 * k, 14. * k, 0.9 * k, 24.6 * k, 14. * k, 0.9 * k, 4),
                E(20. * k, 10.4 * k, 3.4 * k, 3.4 * k, 0., 2),
                Q([(14.8, 8.), (20., 2.), (25.2, 8.), (0., 0.), (0., 0.), (0., 0.)].map(|p| (p.0 * k, p.1 * k)), 3, 3),
            ]);
            draw(n, &[0xf0e6da, 0xc85a55, if on { 0xffe27a } else { 0x4a4668 }, 0xb8504a, 0x4a3448], &v)
        };
        let mut art: Vec<Sprite> = vec![
            tree(0x5fa85e, None),
            pine(0x3f7a5a, false),
            pine(0x4f7a80, true),
            peak(0x94889c, false),
            peak(0x8a8aa8, true),
            tree(0x74b858, Some(0xe0504a)),
            tree(0x6a5aa8, Some(0xffe9a0)),
            draw(
                22,
                &[0x6a5a5c],
                &[
                    L(11., 20., 1.8, 11., 11., 1.3, 0),
                    L(11., 12., 1.2, 5., 5., 0.7, 0),
                    L(11., 11., 1.1, 16., 4., 0.7, 0),
                    L(8., 9., 0.8, 3., 9., 0.6, 0),
                    L(13., 8., 0.8, 19., 9., 0.6, 0),
                ],
            ),
            draw(
                18,
                &[0x4a8a5c, 0x9a6a48],
                &[
                    L(5., 16., 0.8, 3., 6., 0.6, 0),
                    L(9., 16., 0.8, 9., 5., 0.6, 0),
                    L(13., 16., 0.8, 15., 7., 0.6, 0),
                    E(9., 4.6, 1.2, 2.4, 0., 1),
                    E(15., 6.4, 1.1, 2., 10., 1),
                ],
            ),
            draw(
                14,
                &[0x4f9a55],
                &[
                    L(4., 12., 0.7, 2.4, 6.5, 0.6, 0),
                    L(7., 12., 0.8, 7., 4.5, 0.6, 0),
                    L(10., 12., 0.7, 11.8, 6.5, 0.6, 0),
                ],
            ),
            draw(18, &[0x8a8094], &[E(6., 12., 4.4, 3.6, 0., 0), E(12., 11., 4.4, 4.8, 0., 0)]),
            draw(
                20,
                &[0xa08ff0, 0xd6c9ff],
                &[
                    P(&[(3., 18.), (3., 11.), (6., 7.), (9., 18.)], 0),
                    P(&[(12., 18.), (13., 10.), (17., 7.), (17., 18.)], 0),
                    P(&[(7., 18.), (7., 6.), (10., 1.5), (13., 6.), (13., 18.)], 1),
                ],
            ),
            // A cave mouth in a hillock.
            draw(
                48,
                &[0x94889c, 0x2a1f3a, 0x7fb06a],
                &[
                    E(24., 32., 21., 14., 0., 0),
                    E(13., 27., 9., 10., 0., 0),
                    E(33., 24., 10., 11., 0., 0),
                    P(&[(14., 46.), (15., 34.), (20., 28.), (28., 28.), (33., 34.), (34., 46.)], 1),
                    M(11., 19., 5., 1.6, -20., 2),
                    M(35., 14.6, 5., 1.6, 10., 2),
                ],
            ),
            draw(
                56,
                &[0x86707c, 0xff8a3a, 0xffd070, 0x9a90a0],
                &[
                    E(33., 9., 7., 5., 0., 3),
                    E(24., 5., 5., 4., 0., 3),
                    P(&[(3., 53.), (13., 34.), (19., 18.), (37., 18.), (43., 34.), (53., 53.)], 0),
                    E(28., 18., 9., 3., 0., 1),
                    M(28., 18., 6., 1.6, 0., 2),
                    M(24., 27., 1.6, 9., 4., 1),
                    M(33., 31., 1.6, 12., -6., 1),
                    M(33., 27., 0.7, 7., -6., 2),
                ],
            ),
            draw(
                52,
                &[0xa07858, 0x6a5f78, 0x8ff0e8, 0xb9a9b8, 0x5a4a58],
                &[
                    E(17., 7., 5., 4., 0., 3),
                    E(24., 4., 4., 3., 0., 3),
                    P(&[(12., 34.), (13., 12.), (20., 12.), (21., 34.)], 0),
                    P(&[(30., 34.), (31., 17.), (37., 17.), (38., 34.)], 0),
                    P(
                        &[
                            (5., 49.),
                            (5., 32.),
                            (16., 25.),
                            (16., 32.),
                            (27., 25.),
                            (27., 32.),
                            (38., 25.),
                            (38., 32.),
                            (47., 32.),
                            (47., 49.),
                        ],
                        1,
                    ),
                    M(13., 40., 2.6, 3., 0., 2),
                    M(23., 40., 2.6, 3., 0., 2),
                    M(36., 43., 4., 6., 0., 4),
                ],
            ),
            draw(
                22,
                &[0x9a6a48, 0xd2a670, 0x6a4a40],
                &[
                    L(11., 20., 1.3, 11., 4., 1.3, 0),
                    P(&[(4., 4.), (16., 4.), (19.5, 7.), (16., 10.), (4., 10.)], 1),
                    M(10., 7., 4.5, 0.6, 0., 2),
                ],
            ),
            lamp(46, false),
            lamp(46, true),
            lamp(54, false),
            lamp(54, true),
            draw(
                44,
                &[0x7a5040, 0x2f7050, 0x4a9060],
                &[
                    L(22., 41., 4., 22., 26., 3., 0),
                    E(12., 23., 9., 8., 0., 1),
                    E(32., 23., 9., 8., 0., 1),
                    E(15., 13., 9., 8., 0., 2),
                    E(29., 13., 9., 8., 0., 2),
                    E(22., 9., 9., 7.4, 0., 2),
                ],
            ),
            // A thundercloud over the gold.
            draw(
                52,
                &[0x6a6a90, 0x8a8ab0, 0xffe27a],
                &[
                    P(&[(26., 24.), (32., 24.), (28., 33.), (33., 33.), (23., 48.), (26., 37.), (21., 37.)], 2),
                    E(13., 20., 10., 7., 0., 0),
                    E(39., 20., 10., 7., 0., 0),
                    E(20., 12., 10., 9., 0., 1),
                    E(32., 13., 10., 9., 0., 1),
                    E(26., 21., 13., 6., 0., 0),
                ],
            ),
            draw(
                28,
                &[0x9a7050, 0x57a862],
                &[
                    L(12., 26., 1.5, 14., 17., 1.4, 0),
                    L(14., 17., 1.4, 16., 10., 1.2, 0),
                    L(16., 9., 1.7, 7., 9., 0.8, 1),
                    L(7., 9., 1.3, 4., 14., 0.5, 1),
                    L(16., 9., 1.7, 23., 8., 0.9, 1),
                    L(23., 8., 1.2, 26., 13., 0.5, 1),
                    L(16., 9., 1.6, 11., 3., 0.7, 1),
                    L(16., 9., 1.6, 21., 3., 0.7, 1),
                ],
            ),
            draw(
                28,
                &[0x9a5a40, 0xfdf3d8, 0x7a5040],
                &[
                    L(14., 21., 0.8, 14., 3., 0.7, 2),
                    P(&[(15.5, 4.), (24., 17.), (15.5, 17.)], 1),
                    P(&[(12.5, 7.), (12.5, 17.), (6., 17.)], 1),
                    P(&[(3., 20.), (25., 20.), (21., 26.), (7., 26.)], 0),
                ],
            ),
            draw(
                46,
                &[0x5a4c80, 0xffe9a0, 0xb8a0f0],
                &[
                    E(23., 38., 19., 6., 0., 0),
                    P(
                        &[
                            (23., 4.),
                            (28., 17.),
                            (41., 19.),
                            (31., 27.),
                            (34., 40.),
                            (23., 33.),
                            (12., 40.),
                            (15., 27.),
                            (5., 19.),
                            (18., 17.),
                        ],
                        1,
                    ),
                    E(7., 37., 3., 4., 0., 2),
                    E(39., 38., 3., 4., 0., 2),
                ],
            ),
            draw(
                16,
                &[0xd8b848],
                &[
                    L(4., 14., 0.8, 2.4, 6., 0.6, 0),
                    L(8., 14., 0.9, 8., 3.5, 0.7, 0),
                    L(12., 14., 0.8, 13.6, 6., 0.6, 0),
                ],
            ),
        ];
        art.extend(ROOFS.map(|r| {
            draw(
                28,
                &[0xf0dcb8, r, 0x7a5040, 0xffe27a, 0x9a8a98],
                &[
                    P(&[(19., 5.), (22., 5.), (22., 11.), (19., 11.)], 4),
                    P(&[(5., 14.), (23., 14.), (23., 26.), (5., 26.)], 0),
                    P(&[(2., 15.5), (7., 5.5), (21., 5.5), (26., 15.5)], 1),
                    M(10., 22.5, 1.9, 3.6, 0., 2),
                    M(18., 20., 2., 2., 0., 3),
                ],
            )
        }));
        Art(art)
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
    const HOW: &str = "src/worldmap.rs draws the map screen. Add a line to PLACES there, such as `at(0, NEW_MAP, x, \
        y, 20),` (page 0 is Tarnholm, 1 the outer isles; keep 30 from its neighbours, on the side its exit points \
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
                (24..=296).contains(&a.x) && (34..=142).contains(&a.y) && a.page < 2,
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
                        PLACES, src/worldmap.rs, so that one lies within 45 degrees of straight up, down, left or \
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
        let first = g.cv.px.clone();
        for _ in 0..90 {
            g.tick(Pad::DOWN);
        }
        assert!(first != g.cv.px && !g.idle());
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
