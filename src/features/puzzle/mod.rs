//! Puzzle rooms: boulders, plates and pits, levers and gates, mirrors and light, lamps lit in order.
//!
//! To add a room, draw it in a map and mark its parts with `Ent::Piece(..)` in the map's entity list, then add a `Room`
//! giving its bounds and the story flag that remembers it. A room is solved once every plate is weighed down, every pit
//! filled, every crystal lit, every bowl burning in the right order and every wheel turned, whichever of those it has.
//! Then its gates open for good. Rules that keep rooms fair, all checked by `tests/puzzles.rs`:
//! - Boulders roll only on flagstones ('q'), never on gravel, so keep a room's way in and its bell on gravel.
//! - Every room has one bell. Ringing it puts the room back, with the player on the tile below the bell. Loading a save
//!   made inside an unsolved room does the same.
//! - A room needs exactly as many boulders as it has plates and pits together.
pub mod art;
use crate::battle::{Foe, Kin};
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::game::{Ev, Game, Go};
use crate::world::maps::*;
use std::sync::LazyLock;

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

pub const F_TUMBLE: usize = 150; // and 151, 152, then the chest
pub const F_GALLERY: usize = 154; // and 155, 156, then the chest
pub const F_HALL: usize = 158; // to 161, then the chest and the friend
/// Every room: these, then the ones the story chunks add.
pub static ROOMS: LazyLock<Vec<Room>> = LazyLock::new(|| RUINS.iter().copied().chain(crate::story::rooms()).collect());
const RUINS: &[Room] = &[
    Room { map: TUMBLE, area: [3, 28, 11, 36], flag: F_TUMBLE },
    Room { map: TUMBLE, area: [3, 17, 11, 27], flag: F_TUMBLE + 1 },
    Room { map: TUMBLE, area: [3, 6, 11, 16], flag: F_TUMBLE + 2 },
    Room { map: GALLERY, area: [2, 27, 12, 36], flag: F_GALLERY },
    Room { map: GALLERY, area: [2, 15, 12, 26], flag: F_GALLERY + 1 },
    Room { map: GALLERY, area: [2, 3, 12, 14], flag: F_GALLERY + 2 },
    Room { map: HALL, area: [2, 28, 12, 37], flag: F_HALL },
    Room { map: HALL, area: [2, 21, 12, 27], flag: F_HALL + 1 },
    Room { map: HALL, area: [2, 12, 12, 20], flag: F_HALL + 2 },
    Room { map: HALL, area: [2, 5, 12, 11], flag: F_HALL + 3 },
];

/// What the stones at the three beacons say. The last bowls in the Lampwrights' Hall ask for it.
pub const BEACON_STONES: [&str; 3] = [
    "Cut into its foot: 'MOSS LIGHT. SECOND BUILT, FOR THE LAKE.'",
    "Cut into its foot: 'KILN LIGHT. THIRD BUILT, FOR THE ROAD.'",
    "Cut into its foot: 'SALT LIGHT. FIRST BUILT, FOR THE SHIPS.'",
];

// ---------------------------------------------------------------- maps
use crate::engine::audio::Tune;
use Ent::{Piece as Pc, Warp};
/// Quiet, unhaunted places: no wild kin, and colour returns when the last room is solved.
const fn ruin(
    name: &'static str,
    lit_by: usize,
    rows: &'static [&'static str],
    ents: &'static [(char, char, Ent)],
) -> Map {
    Map {
        name,
        biome: Biome::Cave,
        tune: Tune::Cave,
        roof: 0,
        lit_by,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows,
        ents,
    }
}
pub const TUMBLE_MAP: Map = ruin(
    "The Tumbledown",
    F_TUMBLE + 2,
    &[
        "%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%",
        "%%%%%%^qqq^%%%%",
        "%%%%%%qq$qq%%%%",
        "%%%%%%qqqqq%%%%",
        "%%%%%%%%%%o%%%%",
        "%%%%%%%%%%G%%%%",
        "%%%qqqqPqqqP%%%",
        "%%%qqqqqqqqq%%%",
        "%%%%%%%%O%%%%%%",
        "%%%qq%qqqBqq%%%",
        "%%%qBqq%Bqqq%%%",
        "%%%qqqqqqqqq%%%",
        "%%%qqq%qqqqq%%%",
        "%%%ooooooooo%%%",
        "%%%oNoooooXo%%%",
        "%%%ooooooooo%%%",
        "%%%%%G%%%%%%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qqqqqPq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%%%%O%%%%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qBqqqBq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%ooooooo%%%%",
        "%%%%oNoooSo%%%%",
        "%%%%ooooooo%%%%",
        "%%%%%%%%%G%%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qqqPqqq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qBqqqqq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%ooooooo%%%%",
        "%%%%oNoooEo%%%%",
        "%%%%ooooooo%%%%",
        "%%%%%%ooo%%%%%%",
        "%%%%%%%o%%%%%%%",
        "%%%%%%%1%%%%%%%",
    ],
    &[
        ('1', 'o', Warp(CAVE, '7', DOWN)),
        ('B', 'q', Pc(Boulder)),
        ('P', 'q', Pc(Plate)),
        ('O', 'q', Pc(Pit)),
        ('G', 'q', Pc(Gate(0, false))),
        ('N', 'o', Pc(Bell)),
        (
            'E',
            'o',
            Pc(Tablet(
                "Round stones roll on flat flags, never on gravel. Lean on one and walk. Set it on the bronze plate, \
                and the gate will lift.\n\
                Wedged it in a corner? Ring the bell, and the room puts itself back.",
            )),
        ),
        ('S', 'o', Pc(Tablet("A hole is only a floor that nobody has finished."))),
        (
            'X',
            'o',
            Pc(Tablet("Three stones, two plates, one hole. Before you push, look where you will need to stand.")),
        ),
        (
            '$',
            'q',
            Pc(Chest(F_TUMBLE + 3, &[Prize::Item(CRAGHEART, 1), Prize::Charm(CLOVER), Prize::Item(EMBERSEED, 2)])),
        ),
    ],
);
pub const GALLERY_MAP: Map = ruin(
    "Glasslight Gallery",
    F_GALLERY + 2,
    &[
        "%%%%%%%%%%%%%%%",
        "%%%%%^q$q^%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%%%G%%%%%%%",
        "%%qqqqcq*qbqq%%",
        "%%>qq*qqqqqbq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqq~~qqqqq%%",
        "%%qqqqqqqqdq*%%",
        "%%qYqqqqqqqcq%%",
        "%%qqqqqqqqqqq%%",
        "%%qbqqaqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        "%%%%%%%G%%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qqaqqq*qqqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqbqqYqqbqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqqqq*qcqq%%",
        "%%qqqqqAqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooSo%%",
        "%%ooooooooooo%%",
        "%%%%%%%%G%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qq*qqqqqbqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqq~~~~qqqq%%",
        "%%>qqqqqqqcqq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooEo%%",
        "%%ooooooooooo%%",
        "%%%%%%ooo%%%%%%",
        "%%%%%%%o%%%%%%%",
        "%%%%%%%1%%%%%%%",
    ],
    &[
        ('1', 'o', Warp(GROTTO, '2', DOWN)),
        ('>', 'q', Pc(Lamp(RIGHT))),
        ('A', 'q', Pc(Lamp(UP))),
        ('*', 'q', Pc(Crystal)),
        ('Y', 'q', Pc(Prism)),
        ('G', 'q', Pc(Gate(0, false))),
        ('N', 'o', Pc(Bell)),
        ('a', 'q', Pc(Mirror(true, true))),
        ('b', 'q', Pc(Mirror(true, false))),
        ('c', 'q', Pc(Mirror(false, true))),
        ('d', 'q', Pc(Mirror(false, false))),
        (
            'E',
            'o',
            Pc(Tablet(
                "Light walks straight until glass tells it otherwise. Turn the mirrors, and wake the crystal.\n\
                The bell puts every mirror back where it began.",
            )),
        ),
        ('S', 'o', Pc(Tablet("Ask a prism left or right, and it says yes."))),
        (
            'X',
            'o',
            Pc(Tablet(
                "One lamp, three crystals, and every mirror has a part. Start at the lamp and follow the light.",
            )),
        ),
        (
            '$',
            'q',
            Pc(Chest(F_GALLERY + 3, &[Prize::Charm(PRISM), Prize::Item(DAYHEART, 1), Prize::Item(BRIGHT, 3)])),
        ),
    ],
);
pub const HALL_MAP: Map = ruin(
    "Lampwrights' Hall",
    F_HALL + 3,
    &[
        "%%%%%%%%%%%%%%%",
        "%%%%%^qqq^%%%%%",
        "%%%%qqqFqqq%%%%",
        "%%%%q$qqqqq%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%%%G%%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qsqqtqyqqzq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        "%%%G%%%%%%%%%%%",
        "%%qqW%qjq%qiq%%",
        "%%qqq%qqqeqqq%%",
        "%%%a%%%c%%%b%%%",
        "%%qqq%hqq%qqj%%",
        "%%qqqdqqqeqqq%%",
        "%%%%%%ooo%%%%%%",
        "%%%oNoooooSo%%%",
        "%%%ooooooooo%%%",
        "%%%%%%%G%%%%%%%",
        "%%%qqqqqqqqq%%%",
        "%%%qmqqkqqlq%%%",
        "%%%qqqqqqqqq%%%",
        "%%%ooooooooo%%%",
        "%%%oNoooooEo%%%",
        "%%%ooooooooo%%%",
        "%%%%%%%G%%%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%Wqqqq%%%%%",
        "%%%%%%%e%%%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%%%f%%%%%%%",
        "%%ooooooo%qqh%%",
        "%%oNogoRoaqqq%%",
        "%%ooooooo%qqq%%",
        "%%%%ooo%%%%%%%%",
        "%%%%%o%%%%%%%%%",
        "%%%%%1%%%%%%%%%",
    ],
    &[
        ('1', 'o', Warp(VAULT, '2', DOWN)),
        ('G', 'q', Pc(Gate(0, false))),
        ('N', 'o', Pc(Bell)),
        ('W', 'q', Pc(Wheel)),
        ('a', 'q', Pc(Gate(1, false))),
        ('f', 'q', Pc(Gate(1, true))),
        ('e', 'q', Pc(Gate(2, false))),
        ('b', 'q', Pc(Gate(2, true))),
        ('c', 'q', Pc(Gate(3, false))),
        ('d', 'q', Pc(Gate(3, true))),
        ('g', 'o', Pc(Lever(1))),
        ('h', 'q', Pc(Lever(2))),
        ('i', 'q', Pc(Lever(1 | 2))),
        ('j', 'q', Pc(Lever(2 | 4))),
        ('k', 'q', Pc(Bowl(0, Emblem::Sun, "A stone bowl, carved with a rising sun."))),
        ('l', 'q', Pc(Bowl(1, Emblem::Kettle, "A stone bowl, carved with a supper kettle."))),
        ('m', 'q', Pc(Bowl(2, Emblem::Moon, "A stone bowl, carved with a moon."))),
        ('t', 'q', Pc(Bowl(0, Emblem::Wave, "A bowl carved with a wave. The rim says SALT."))),
        ('z', 'q', Pc(Bowl(1, Emblem::Leaf, "A bowl carved with a leaf. The rim says MOSS."))),
        ('s', 'q', Pc(Bowl(2, Emblem::Brick, "A bowl set with red bricks. The rim says KILN."))),
        ('y', 'q', Pc(Bowl(3, Emblem::Candle, "A bowl carved with a candle. The rim says TALLOW."))),
        (
            'R',
            'o',
            Pc(Tablet(
                "A lever flips every gate that wears its mark. Shut ones open, and open ones shut.\n\
                The great wheel frees them all. If you lose your way, ring the bell.",
            )),
        ),
        (
            'E',
            'o',
            Pc(Tablet("One wakes you. One feeds you. One sees you to bed.\nLight us the way a day goes by.")),
        ),
        ('S', 'o', Pc(Tablet("Some levers wear two marks. Mind what you shut behind you."))),
        (
            'X',
            'o',
            Pc(Tablet(
                "Four bowls, for the four great lights of Tarnholm. Wake them in the order we built them.\n\
                Tallow came last. If you've forgotten the rest, the beacons haven't. Read the stones at their feet.",
            )),
        ),
        (
            '$',
            'q',
            Pc(Chest(F_HALL + 4, &[Prize::Charm(LOCKET), Prize::Item(NIGHTHEART, 1), Prize::Item(HONEY, 3)])),
        ),
        ('F', 'q', Pc(Friend(166, 24, F_HALL + 5))),
    ],
);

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
        if !m.ents.iter().any(|e| matches!(e.2, Ent::Piece(_))) {
            return l;
        }
        for y in 0..m.h() {
            for x in 0..m.w() {
                if let Some(Ent::Piece(p)) = m.ent(x, y) {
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
                (None | Some(Ent::Piece(Boulder)), _) | (_, Some(Plate | Pit)) => true,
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
                    || matches!(m.ent(n.0, n.1), Some(e) if !matches!(e, Ent::Piece(_) | Ent::Warp(..)))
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

pub enum Act {
    Ring,
    Light(usize),
}

/// How puzzles meet the rest of the game. `game.rs` calls these.
impl Game {
    /// Runs every frame in the overworld: motion, landing boulders, and noticing a solved room.
    pub(crate) fn puzzle_frame(&mut self) {
        let l = &mut self.puzzle;
        if l.parts.is_empty() {
            return;
        }
        l.flash = (l.flash - 1).max(0);
        l.note_taken(&self.flags);
        if self.prog == 0 {
            if let Some(r) = l.roll.take() {
                if let Some(i) = l.st.at.iter().position(|b| *b == r.to) {
                    l.spin[i] = crate::features::puzzle::art::rolled(r.spin, r.d, 1.0);
                }
                (l.lean, l.lean_at) = (LEAN - 3, self.ticks);
                if r.falls {
                    self.synth.sfx(Sfx::Thud);
                } else if l.part_at(r.to.0, r.to.1).is_some() {
                    self.synth.sfx(Sfx::Clunk);
                }
            }
        }
        for i in 0..l.parts.len() {
            let g = l.goal(i);
            l.ease[i] += (g - l.ease[i]).signum();
        }
        if l.shown < l.rays.len() {
            let to = (l.shown + 3).min(l.rays.len());
            for k in l.shown..to {
                let r = l.rays[k];
                if !r.out && matches!(l.part_at(r.x, r.y).map(|i| l.parts[i].2), Some(Crystal)) {
                    self.synth.sfx(Sfx::Chime);
                }
            }
            l.shown = to;
        }
        if !l.dirty || l.roll.is_some() || l.shown < l.rays.len() {
            return;
        }
        l.dirty = false;
        if let Some(r) = l.solve() {
            l.flash = 50;
            if ROOMS[r].flag != F_NONE {
                self.flags[ROOMS[r].flag] = true;
            }
            self.synth.sfx(Sfx::Solve);
            self.toast = (150, "The way is open!".into());
            self.autosave();
        }
    }
    /// Leaning on a boulder for a moment moves it. True once it has given way.
    pub(crate) fn lean(&mut self, x: i32, y: i32, d: u8) -> bool {
        let l = &mut self.puzzle;
        if !l.can_push(x, y, d) {
            return false;
        }
        if self.ticks > l.lean_at + 1 {
            l.lean = 0;
        }
        (l.lean, l.lean_at) = (l.lean + 1, self.ticks);
        if l.lean < LEAN {
            return false;
        }
        l.push(x, y, d);
        self.synth.sfx(Sfx::Roll);
        true
    }
    pub(crate) fn poke(&mut self, x: i32, y: i32) {
        let me = (self.x, self.y);
        let l = &mut self.puzzle;
        let done = l.done_at(x, y);
        if l.st.at.contains(&(x, y)) {
            return self.say(if done {
                "A round stone, settled for good."
            } else {
                "A round stone, as high as your chest. Lean on it and it rolls."
            });
        }
        let Some(i) = l.part_at(x, y) else { return };
        match l.parts[i].2 {
            Boulder | Plate => {}
            Pit => self.say("A deep hole, too wide to jump. Something big and round would fill it nicely."),
            Gate(0, _) => self.say("A lantern is worked into the bars. This gate opens when the room is put right."),
            Gate(m, _) => self
                .say(&format!("The gate wears a {} mark. A lever with the same mark will move it.", MARKS[m as usize])),
            Lever(_) | Wheel | Mirror(..) if done => self.say("It has done its work, and won't move again."),
            Lever(_) => {
                if l.turn(i, me) {
                    self.synth.sfx(Sfx::Clunk);
                } else {
                    self.say("The lever sticks. You're standing in a gateway.");
                }
            }
            Wheel => {
                l.turn(i, me);
                self.synth.sfx(Sfx::Clunk);
            }
            Mirror(..) => {
                l.turn(i, me);
                self.synth.sfx(Sfx::Turn);
            }
            Lamp(_) => self.say("An old lens-lamp. Nobody has filled it in a hundred years, and it hasn't noticed."),
            Prism => self.say("A prism. Light that enters it leaves to both sides."),
            Crystal => {
                let s = if l.wants(i) {
                    "The crystal hums, full of light."
                } else {
                    "A dull crystal, waiting for light."
                };
                self.say(s)
            }
            Bowl(_, _, s) if l.burning(i) => self.say(&format!("{s} It burns brightly.")),
            Bowl(_, _, s) => self.ev.push_back(Ev::Ask(format!("{s} Light it?"), vec![Ev::Puzzle(Act::Light(i))])),
            Bell if done => self.say("The bell gives a soft, contented hum. All is well here."),
            Bell => self.ev.push_back(Ev::Ask(
                "A bronze bell. Ring it, and put this room back as it was?".into(),
                vec![Ev::Puzzle(Act::Ring)],
            )),
            Tablet(s) => self.say(s),
            Chest(..) if l.gone(i) => self.say("Empty, but for a pressed flower."),
            Chest(f, loot) => {
                self.flags[f] = true;
                self.synth.sfx(Sfx::Door);
                for p in loot {
                    self.ev.push_back(match *p {
                        Prize::Item(it, n) => Ev::Give(it, n),
                        Prize::Charm(c) => Ev::Charm(c),
                    });
                }
            }
            Friend(sp, lvl, f) => {
                if !self.party.iter().any(|k| k.alive()) {
                    return;
                }
                self.say(&format!(
                    "{} shines like polished brass. It has kept this hall for a long, long time.",
                    SPECIES[sp as usize].name
                ));
                let mut k = Kin::wild(sp, lvl, &mut self.rng);
                k.gild = true;
                for g in &mut k.gift {
                    *g = (*g).max(9);
                }
                k.hp = k.max_hp();
                self.ev.push_back(Ev::Fight(Foe::Rare(f), vec![k]));
            }
        }
    }
    pub(crate) fn puzzle_act(&mut self, a: Act) {
        match a {
            Act::Ring => {
                self.synth.sfx(Sfx::Bell);
                // Arriving again rebuilds every unsolved room and picks the safe spot.
                self.fade_to(Go::Warp(self.map, self.x, self.y, UP));
            }
            Act::Light(i) => {
                if self.puzzle.light(i) {
                    self.synth.sfx(Sfx::Flicker);
                } else {
                    self.synth.sfx(Sfx::Faint);
                    self.say("The flames lean together, whisper, and go out. That wasn't the order.");
                }
            }
        }
    }
}
/// Frames of leaning before a boulder gives way.
const LEAN: i32 = 8;
const MARKS: [&str; 4] = ["lantern", "red ring", "blue diamond", "green triangle"];
