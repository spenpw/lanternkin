//! Puzzle rooms: boulders, plates and pits, levers and gates, mirrors and light, lamps lit in order.
//!
//! To add a room, draw it in a map and mark its parts with `Entity::Piece(..)` in the map's entity list, then add a `Room`
//! giving its bounds and the story flag that remembers it. A room is solved once every plate is weighed down, every pit
//! filled, every crystal lit, every bowl burning in the right order and every wheel turned, whichever of those it has.
//! Then its gates open for good. Rules that keep rooms fair, all checked by `tests/puzzles.rs`:
//! - Boulders roll only on flagstones ('q'), never on gravel, so keep a room's way in and its bell on gravel.
//! - Every room has one bell. Ringing it puts the room back, with the player on the tile below the bell. Loading a save
//!   made inside an unsolved room does the same.
//! - A room needs exactly as many boulders as it has plates and pits together.
mod play;
mod ruins;
use crate::data::Prize;
use crate::features::Feature;
use crate::game::{Figure, Game, What};
use crate::world::maps::{delta, solid, Entity, DOWN, F_NONE, LEFT, MAPS, RIGHT, UP};
pub use {play::*, ruins::*};
pub mod art;
use std::sync::LazyLock;

pub static FEATURE: Feature = Feature {
    tick: Game::puzzle_frame,
    pace: |g, _| g.puzzle.rolling().then_some(3),
    blocks: |g, x, y| g.map == g.puzzle.map && g.puzzle.solid(x, y),
    shove: |g, x, y, dir| {
        let gives = g.lean(x, y, dir);
        (gives || g.puzzle.can_push(x, y, dir)).then_some(gives)
    },
    touch: |g, x, y| {
        let mine = g.puzzle.solid(x, y);
        if mine {
            g.touch_piece(x, y);
        }
        mine
    },
    floor: |g, c, _| g.puzzle.draw_floor(c),
    stand: |g, figures| {
        let step = g.step_done();
        for (depth, x, y, piece) in g.puzzle.standing(step) {
            let draw = move |g: &mut Game, t| g.puzzle.draw(&mut g.canvas, piece, step, t);
            figures.push(Figure { depth, x, y, what: What::Own(Box::new(draw)) });
        }
    },
    light: |g, c, t| {
        let camera = (-c.org.0, -c.org.1);
        c.org = (0, 0);
        g.puzzle.draw_light(c, camera, t);
    },
    ..Feature::PLAIN
};

#[derive(Clone, Copy)]
pub enum Piece {
    Boulder,
    /// Wants a boulder on it.
    Plate,
    /// Blocks the way until a boulder drops in and becomes floor.
    Pit,
    /// Mark, and whether it starts open. Mark 0 opens when the room is solved; 1 to 3 flip with levers.
    Gate(u8, bool),
    /// The marks it flips, one bit each: 1 for mark 1, 2 for mark 2, 4 for mark 3.
    Lever(u8),
    /// Solves its room when turned: put it at the end of a maze of gates.
    Wheel,
    /// Shines a beam this way, always.
    Lamp(u8),
    /// Whether it leans like '/', at the start and in the solution.
    Mirror(bool, bool),
    /// Splits a beam to both sides.
    Prism,
    /// Wants light, and lets it pass.
    Crystal,
    /// Its turn in the lighting order, its emblem, and what is carved on it.
    Bowl(u8, Emblem, &'static str),
    Bell,
    Tablet(&'static str),
    /// Flag and contents.
    Chest(usize, &'static [Prize]),
    /// A gilded kin waiting to be met: species, level, and the flag set once it is befriended.
    Friend(u16, u8, usize),
}

use Piece::*;
#[derive(Clone, Copy, PartialEq)]
pub enum Emblem {
    Sun,
    Kettle,
    Moon,
    Wave,
    Leaf,
    Brick,
    Candle,
}

/// One puzzle: its map, bounds (left, top, right, bottom, gates included) and the flag set for good once solved.
/// With `F_NONE` for a flag the room is only solved until the player leaves the map.
#[derive(Clone, Copy)]
pub struct Room {
    pub map: usize,
    pub area: [i32; 4],
    pub flag: usize,
}

impl Room {
    pub fn holds(&self, x: i32, y: i32) -> bool {
        let a = self.area;
        (a[0]..=a[2]).contains(&x) && (a[1]..=a[3]).contains(&y)
    }
}

/// Every room: these, then the ones the story chunks add.
pub static ROOMS: LazyLock<Vec<Room>> = LazyLock::new(|| RUINS.iter().copied().chain(crate::story::rooms()).collect());

// ---------------------------------------------------------------- rules
/// Everything a player can change in a map's puzzles.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct State {
    /// Boulders still standing, and pits that have swallowed one.
    pub at: Vec<(i32, i32)>,
    pub filled: Vec<(i32, i32)>,
    /// Levers, mirrors and wheels that have been turned, one bit per piece.
    pub turned: u128,
    /// Chests emptied and kin befriended, likewise.
    pub taken: u128,
    /// Bowls burning, in the order they were lit.
    pub lit: Vec<usize>,
    /// Solved rooms, one bit each, numbered as in ROOMS.
    pub done: u64,
}

/// Half a tile of light: which tile, which way it travels, and whether it is leaving the middle or arriving there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ray {
    pub x: i32,
    pub y: i32,
    pub d: u8,
    pub out: bool,
}

/// The puzzles of the current map. The rules live here without any drawing or input, so tests can search them.
#[derive(Clone, Default)]
pub struct Live {
    pub map: usize,
    pub parts: Vec<(i32, i32, Piece)>,
    pub st: State,
    grid: Vec<u8>,
    pub rays: Vec<Ray>,
    // What follows only matters for show.
    pub(crate) shown: usize,
    pub(crate) ease: Vec<i32>,
    pub(crate) roll: Option<Roll>,
    pub(crate) spin: Vec<[[f32; 3]; 3]>,
    pub(crate) flash: i32,
    lean: i32,
    lean_at: u64,
    dirty: bool,
}

/// A boulder on the move: from, to, how it was turned, and whether it is about to drop into a pit.
#[derive(Clone, Copy)]
pub(crate) struct Roll {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub d: u8,
    pub spin: [[f32; 3]; 3],
    pub falls: bool,
}

const NONE: u8 = 255;
const STILL: [[f32; 3]; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];

impl Live {
    /// A map's puzzles as they stand on arrival: solved rooms solved, all others untouched.
    pub fn new(map: usize, flags: &[bool]) -> Self {
        let m = &MAPS[map];
        let mut l = Live { map, grid: vec![NONE; (m.w() * m.h()) as usize], ..Default::default() };
        if !m.entities.iter().any(|e| matches!(e.2, Entity::Piece(_))) {
            return l;
        }
        for y in 0..m.h() {
            for x in 0..m.w() {
                if let Some(Entity::Piece(p)) = m.ent(x, y) {
                    if !matches!(p, Boulder) {
                        l.grid[(y * m.w() + x) as usize] = l.parts.len() as u8;
                    }
                    l.parts.push((x, y, *p));
                }
            }
        }
        for (i, r) in ROOMS.iter().enumerate() {
            if r.map == map && r.flag != F_NONE && flags[r.flag] {
                l.st.done |= 1 << i;
            }
        }
        for &(x, y, p) in &l.parts {
            let done = l.done_at(x, y);
            match p {
                Boulder if !done => l.st.at.push((x, y)),
                Plate if done => l.st.at.push((x, y)),
                Pit if done => l.st.filled.push((x, y)),
                _ => {}
            }
        }
        l.note_taken(flags);
        l.spin = vec![STILL; l.st.at.len()];
        l.rays = l.trace();
        l.shown = l.rays.len();
        l.ease = (0..l.parts.len()).map(|i| l.goal(i)).collect();
        l
    }

    /// Chests emptied and kin befriended, as the story flags remember them.
    fn note_taken(&mut self, flags: &[bool]) {
        for (i, p) in self.parts.iter().enumerate() {
            if let Chest(f, _) | Friend(_, _, f) = p.2 {
                if flags[f] {
                    self.st.taken |= 1 << i;
                }
            }
        }
    }

    pub fn part_at(&self, x: i32, y: i32) -> Option<usize> {
        let m = &MAPS[self.map];
        if self.parts.is_empty() || x < 0 || y < 0 || x >= m.w() || y >= m.h() {
            return None;
        }
        Some(self.grid[(y * m.w() + x) as usize]).filter(|i| *i != NONE).map(|i| i as usize)
    }

    pub fn room_at(&self, x: i32, y: i32) -> Option<usize> {
        ROOMS.iter().position(|r| r.map == self.map && r.holds(x, y))
    }

    fn done_at(&self, x: i32, y: i32) -> bool {
        self.room_at(x, y).is_some_and(|r| self.st.done >> r & 1 == 1)
    }

    fn turned(&self, i: usize) -> bool {
        self.st.turned >> i & 1 == 1
    }

    pub fn gone(&self, i: usize) -> bool {
        self.st.taken >> i & 1 == 1
    }

    fn is_open(&self, i: usize) -> bool {
        let (x, y, Gate(mark, open)) = self.parts[i] else { return false };
        if self.done_at(x, y) {
            return true;
        }
        let r = self.room_at(x, y);
        let flips = self
            .parts
            .iter()
            .enumerate()
            .filter(|(j, p)| {
                matches!(p.2, Lever(k) if mark > 0 && k >> (mark - 1) & 1 == 1)
                    && self.turned(*j)
                    && self.room_at(p.0, p.1) == r
            })
            .count();
        open ^ (flips % 2 == 1)
    }

    /// Whether a mirror leans like '/'.
    pub(crate) fn slash(&self, i: usize) -> bool {
        let (x, y, Mirror(start, answer)) = self.parts[i] else { return false };
        if self.done_at(x, y) {
            answer
        } else {
            start ^ self.turned(i)
        }
    }

    fn burning(&self, i: usize) -> bool {
        self.st.lit.contains(&i) || self.done_at(self.parts[i].0, self.parts[i].1)
    }
    pub(crate) fn wants(&self, i: usize) -> bool {
        let (x, y, p) = self.parts[i];
        match p {
            Plate => self.st.at.contains(&(x, y)),
            Pit => self.st.filled.contains(&(x, y)),
            Crystal => self.rays.iter().any(|r| !r.out && (r.x, r.y) == (x, y)),
            Bowl(..) => self.burning(i),
            Wheel => self.turned(i) || self.done_at(x, y),
            _ => true,
        }
    }

    /// Whether something here stops a person walking.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.st.at.contains(&(x, y))
            || self.part_at(x, y).is_some_and(|i| match self.parts[i].2 {
                Plate | Boulder => false,
                Pit => !self.st.filled.contains(&(x, y)),
                Gate(..) => !self.is_open(i),
                Friend(..) => !self.gone(i),
                _ => true,
            })
    }

    pub fn can_push(&self, x: i32, y: i32, d: u8) -> bool {
        let t = (x + delta(d).0, y + delta(d).1);
        let m = &MAPS[self.map];
        self.st.at.contains(&(x, y))
            && !self.done_at(x, y)
            && m.tile(t.0, t.1) == 'q'
            && self.room_at(x, y) == self.room_at(t.0, t.1)
            && !self.st.at.contains(&t)
            && match (m.ent(t.0, t.1), self.part_at(t.0, t.1).map(|i| self.parts[i].2)) {
                (None | Some(Entity::Piece(Boulder)), _) | (_, Some(Plate | Pit)) => true,
                _ => false,
            }
    }

    /// Moves a boulder one tile. Check `can_push` first.
    pub fn push(&mut self, x: i32, y: i32, d: u8) {
        let to = (x + delta(d).0, y + delta(d).1);
        let i = self.st.at.iter().position(|b| *b == (x, y)).expect("a boulder to push");
        let falls =
            matches!(self.part_at(to.0, to.1).map(|i| self.parts[i].2), Some(Pit)) && !self.st.filled.contains(&to);
        self.roll = Some(Roll { from: (x, y), to, d, spin: self.spin[i], falls });
        if falls {
            self.st.at.remove(i);
            self.spin.remove(i);
            self.st.filled.push(to);
        } else {
            self.st.at[i] = to;
        }
        self.changed();
    }

    /// Turns a lever, mirror or wheel. A lever will not shut a gate on `me`; then nothing moves and this is false.
    pub fn turn(&mut self, i: usize, me: (i32, i32)) -> bool {
        let shut = |l: &Self| l.part_at(me.0, me.1).is_some_and(|g| matches!(l.parts[g].2, Gate(..)) && !l.is_open(g));
        self.st.turned ^= 1 << i;
        if shut(self) {
            self.st.turned ^= 1 << i;
            return false;
        }
        self.changed();
        true
    }

    /// Lights a bowl. Once a room's last bowl burns, a wrong order puts them all out, and this is false.
    pub fn light(&mut self, i: usize) -> bool {
        if self.burning(i) {
            return true;
        }
        self.st.lit.push(i);
        self.changed();
        let r = self.room_at(self.parts[i].0, self.parts[i].1);
        let mine: Vec<usize> = (0..self.parts.len())
            .filter(|&j| matches!(self.parts[j].2, Bowl(..)) && self.room_at(self.parts[j].0, self.parts[j].1) == r)
            .collect();
        let order: Vec<usize> = self.st.lit.iter().copied().filter(|j| mine.contains(j)).collect();
        let good = order.len() < mine.len()
            || order.iter().enumerate().all(|(n, j)| matches!(self.parts[*j].2, Bowl(k, ..) if k as usize == n));
        if !good {
            self.st.lit.retain(|j| !mine.contains(j));
        }
        good
    }

    /// The newly solved room, if any. Marks it done.
    pub fn solve(&mut self) -> Option<usize> {
        let r = (0..ROOMS.len()).find(|&r| {
            ROOMS[r].map == self.map && self.st.done >> r & 1 == 0 && {
                let mut mine = (0..self.parts.len())
                    .filter(|&i| {
                        ROOMS[r].holds(self.parts[i].0, self.parts[i].1)
                            && matches!(self.parts[i].2, Plate | Pit | Crystal | Bowl(..) | Wheel)
                    })
                    .peekable();
                mine.peek().is_some() && mine.all(|i| self.wants(i))
            }
        })?;
        self.st.done |= 1 << r;
        // From here on the solution speaks for the room, exactly as it will after a reload.
        for (i, p) in self.parts.iter().enumerate() {
            if ROOMS[r].holds(p.0, p.1) {
                self.st.turned &= !(1 << i);
                self.st.lit.retain(|j| *j != i);
            }
        }
        self.changed();
        Some(r)
    }

    fn changed(&mut self) {
        self.dirty = true;
        let new = self.trace();
        self.shown = self.shown.min(new.iter().zip(&self.rays).take_while(|(a, b)| a == b).count());
        self.rays = new;
    }

    /// Follows every beam as far as its own room goes. Water, open gates, crystals and people let light through.
    fn trace(&self) -> Vec<Ray> {
        let m = &MAPS[self.map];
        let mut out: Vec<Ray> = vec![];
        for &(x, y, p) in &self.parts {
            if let Lamp(d) = p {
                out.push(Ray { x, y, d, out: true });
            }
        }
        let mut i = 0;
        while i < out.len() {
            let r = out[i];
            i += 1;
            let mut go = |n: Ray| {
                if !out.contains(&n) {
                    out.push(n)
                }
            };
            if r.out {
                let n = (r.x + delta(r.d).0, r.y + delta(r.d).1);
                let c = m.tile(n.0, n.1);
                let hit = self.part_at(n.0, n.1).map(|i| (i, self.parts[i].2));
                if self.room_at(n.0, n.1) != self.room_at(r.x, r.y)
                    || (solid(c) && c != '~')
                    || self.st.at.contains(&n)
                    || matches!(m.ent(n.0, n.1), Some(e) if !matches!(e, Entity::Piece(_) | Entity::Warp(..)))
                {
                    continue;
                }
                if !matches!(hit, None | Some((_, Plate | Pit | Prism | Crystal | Mirror(..))))
                    && !matches!(hit, Some((i, Gate(..))) if self.is_open(i))
                {
                    continue;
                }
                go(Ray { x: n.0, y: n.1, d: r.d, out: false });
            } else {
                match self.part_at(r.x, r.y).map(|i| (i, self.parts[i].2)) {
                    Some((i, Mirror(..))) => go(Ray {
                        d: if self.slash(i) { [RIGHT, LEFT, DOWN, UP] } else { [LEFT, RIGHT, UP, DOWN] }[r.d as usize],
                        out: true,
                        ..r
                    }),
                    Some((_, Prism)) => {
                        for d in if r.d < 2 { [LEFT, RIGHT] } else { [UP, DOWN] } {
                            go(Ray { d, out: true, ..r })
                        }
                    }
                    _ => go(Ray { out: true, ..r }),
                }
            }
        }
        out
    }

    /// Where the bell of a room puts you back.
    pub fn start_of(&self, r: usize) -> (i32, i32) {
        self.parts
            .iter()
            .find(|p| matches!(p.2, Bell) && ROOMS[r].holds(p.0, p.1))
            .map(|p| (p.0, p.1 + 1))
            .expect("checked by tests")
    }

    /// Someone arriving in the middle of an unsolved room belongs at its bell instead.
    pub(crate) fn safe(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let r = self.room_at(x, y)?;
        (self.st.done >> r & 1 == 0).then(|| self.start_of(r))
    }

    // ------------------------------------------------------------ motion
    /// Where a piece's moving part is heading: gates sink, mirrors swing, levers tip.
    fn goal(&self, i: usize) -> i32 {
        match self.parts[i].2 {
            Gate(..) => self.is_open(i) as i32 * 16,
            Mirror(..) => self.slash(i) as i32 * 8,
            Lever(_) => self.turned(i) as i32 * 8,
            Wheel => self.wants(i) as i32 * 24,
            Pit if self.roll.is_some_and(|r| r.falls && r.to == (self.parts[i].0, self.parts[i].1)) => 0,
            Plate if self.roll.is_some_and(|r| r.to == (self.parts[i].0, self.parts[i].1)) => 0,
            Plate | Bowl(..) => self.wants(i) as i32 * 6,
            Pit => self.wants(i) as i32 * 10,
            Chest(..) | Friend(..) => self.gone(i) as i32,
            _ => 0,
        }
    }
    pub(crate) fn rolling(&self) -> bool {
        self.roll.is_some()
    }
}
