//! The first story, for machines that can't run the whole of the full game. Places and everyone in them are read from files,
//! and whatever people say and do is a small script there: see `op`. examples/lite_files/story.rs makes the files from the
//! full game's own maps, so the two tell the same story. Nothing here draws: a target walks the player with `World::walk`,
//! shows whatever `World::next` hands it, and reports back.
use crate::battle::*;
use crate::data::*;
use crate::pad::Pad;
use crate::prelude::*;
use crate::reader::{plain, Reader};
use crate::save::Save;
use crate::walk::{delta, solid, wild_tile, Walker, DOWN, UP};
use alloc::{collections::VecDeque, rc::Rc};

/// What a script is made of. Numbers are a byte, skips and lengths two. A skip counts from the end of its own instruction.
pub mod op {
    pub const END: u8 = 0;
    /// Text. `{}` in it becomes the name of whoever HELPER found.
    pub const SAY: u8 = 1;
    pub const SET: u8 = 2;
    pub const UNSET: u8 = 3;
    /// Item, how many.
    pub const GIVE: u8 = 4;
    /// Species (two bytes), level.
    pub const JOIN: u8 = 5;
    /// Everyone is rested, and this is where to wake up from now on.
    pub const HEAL: u8 = 6;
    /// A beacon wakes: its flag.
    pub const LIGHT: u8 = 7;
    /// How many things are sold besides the usual, and which.
    pub const SHOP: u8 = 8;
    pub const LODGE: u8 = 9;
    /// Text, and how much to skip for a no.
    pub const ASK: u8 = 10;
    /// Flag, and how much to skip if it isn't set.
    pub const IF: u8 = 11;
    /// The same, if it is.
    pub const UNLESS: u8 = 12;
    /// A battle with this keeper. The rest only happens once it is won.
    pub const DUEL: u8 = 13;
    /// The same against the Hush: species (two bytes), level.
    pub const BOSS: u8 = 14;
    /// Place, x, y, direction.
    pub const GO: u8 = 15;
    pub const ENDING: u8 = 16;
    /// Skill, and how much to skip if nobody in the party who is awake has it.
    pub const HELPER: u8 = 17;
    /// Skill, and how much to skip if any kin of the player's has it.
    pub const LACKING: u8 = 18;
    /// Coins, two bytes.
    pub const PAY: u8 = 19;
}
/// How a thing behaves while it is there.
pub mod bit {
    pub const SOLID: u8 = 1;
    /// Its script runs when someone steps on it.
    pub const STEP: u8 = 2;
    /// Its script runs when someone walks into it, and not only when they press A.
    pub const BUMP: u8 = 4;
    /// It looks out for the player, four tiles ahead.
    pub const SIGHT: u8 = 8;
    /// It makes way over a tile that is otherwise solid.
    pub const BRIDGE: u8 = 16;
}
/// Stands for no flag at all.
pub const NEVER: u8 = 255;
pub const F_START: u8 = 80;
pub const F_BEACON: u8 = 81;
pub const F_END: u8 = 84;
pub const F_ALWAYS: u8 = 91;
pub const F_SKILL: u8 = 164;
/// While the sea has the middle of the causeway.
pub const F_GAP: u8 = 169;
/// Things in the way and things to find have numbers from here on.
pub const F_NOOK: u8 = 170;
/// Villages the player has been to.
pub const F_BEEN: u8 = 226;
const SHINE: u8 = 1;
pub const FLY: u8 = 3;
const SWIM: u8 = 4;
/// The number of the file with what belongs to no place.
pub const TALE: usize = 255;
/// Where a new game begins, and where its hearth is.
const DAWN: (usize, (i32, i32)) = (0, (6, 9));
pub const HEARTH: (u8, u8, u8) = (1, 7, 7);

pub type Flags = [u8; 32];
pub fn has(f: &Flags, n: u8) -> bool {
    f[n as usize / 8] >> (n % 8) & 1 > 0
}
pub fn mark(f: &mut Flags, n: u8, on: bool) {
    let b = 1 << (n % 8);
    if on {
        f[n as usize / 8] |= b
    } else {
        f[n as usize / 8] &= !b
    }
}
fn there(f: &Flags, on: u8, off: u8) -> bool {
    (on == NEVER || has(f, on)) && (off == NEVER || !has(f, off))
}

pub struct Thing {
    pub x: i32,
    pub y: i32,
    on: u8,
    off: u8,
    bits: u8,
    dir: u8,
    script: u8,
}
/// A bit of picture that is only there at times. `at` is where its squeezed dots start in `Place::blobs`.
pub struct Overlay {
    on: u8,
    off: u8,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub at: usize,
}
impl Overlay {
    pub fn seen(&self, f: &Flags) -> bool {
        there(f, self.on, self.off)
    }
}

pub struct Place {
    pub id: usize,
    pub name: &'static str,
    pub w: i32,
    pub h: i32,
    /// Which backdrop its battles have, and the weather.
    pub back: u8,
    sky: Weather,
    /// Colours stay muted until this flag is set, by this much in 32.
    pub lit: u8,
    pub gloom: u8,
    pub dark: bool,
    /// Whether kin can fly from here, and weather come over.
    pub open: bool,
    /// Whether kin will swim here, once the light is back.
    swims: bool,
    lvls: (u8, u8),
    wild: Vec<(u16, u32)>,
    /// Those met on the water.
    fish: Vec<(u16, u32)>,
    pub things: Vec<Thing>,
    scripts: Vec<&'static [u8]>,
    pub grid: &'static [u8],
    pub palette: Vec<u16>,
    pub overlays: Vec<Overlay>,
    /// Which file each square of the picture is in, and where: three bytes for each.
    pub squares: &'static [u8],
    pub tops: &'static [u8],
    pub blobs: &'static [u8],
}
fn at(r: &mut Reader) -> (i32, i32) {
    (r.u8() as i32, r.u8() as i32)
}
fn list<T>(r: &mut Reader, mut one: impl FnMut(&mut Reader) -> T) -> Vec<T> {
    (0..r.u8()).map(|_| one(r)).collect()
}
impl Place {
    #[inline(never)]
    pub fn read(id: usize, b: &'static [u8]) -> Option<Place> {
        if b.len() < 64 {
            return None;
        }
        let r = &mut Reader::new(b);
        let name = r.text();
        let (w, h) = at(r);
        let back = r.u8();
        let sky = [Weather::Clear, Weather::Sun, Weather::Rain, Weather::Gale, Weather::Fog][r.u8() as usize % 5];
        let (lit, gloom, how, lvls) = (r.u8(), r.u8(), r.u8(), (r.u8(), r.u8()));
        let wild = list(r, |r| (r.u16(), r.u8() as u32));
        let fish = list(r, |r| (r.u16(), r.u8() as u32));
        let scripts = list(r, |r| {
            let n = r.u16() as usize;
            r.bytes(n)
        });
        let things = list(r, |r| {
            let (x, y) = at(r);
            Thing { x, y, on: r.u8(), off: r.u8(), bits: r.u8(), dir: r.u8(), script: r.u8() }
        });
        let grid = r.bytes((w * h) as usize);
        let palette = list(r, |r| r.u16());
        let overlays = list(r, |r| Overlay {
            on: r.u8(),
            off: r.u8(),
            x: r.u16() as i32,
            y: r.u16() as i32,
            w: r.u16() as i32,
            h: r.u16() as i32,
            at: r.u16() as usize,
        });
        let n = r.u16() as usize;
        let squares = r.bytes(n);
        let n = r.u16() as usize;
        let tops = r.bytes(n);
        Some(Place {
            id,
            name,
            w,
            h,
            back,
            sky,
            lit,
            gloom,
            dark: how & 1 > 0,
            open: how & 2 > 0,
            swims: how & 4 > 0,
            lvls,
            wild,
            fish,
            things,
            scripts,
            grid,
            palette,
            overlays,
            squares,
            tops,
            blobs: r.rest(),
        })
    }
    fn tile(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            ' '
        } else {
            self.grid[(y * self.w + x) as usize] as char
        }
    }
}

/// Something for the target to do before the story goes on.
pub enum Cmd {
    Say(String),
    /// Answer with `World::answer`.
    Ask(String),
    /// Fight it with the player's party, and give it to `World::settle`.
    Fight(Foe, Vec<Kin>),
    /// The player is somewhere else.
    Moved,
    /// Something on the map has changed.
    Changed,
    /// A beacon has just been lit.
    Light,
    Shop(Vec<usize>),
    Lodge,
    Ending,
}
struct Run {
    code: &'static [u8],
    at: usize,
    name: String,
    no: usize,
}
impl Run {
    fn u8(&mut self) -> u8 {
        self.at += 1;
        self.code.get(self.at - 1).copied().unwrap_or(op::END)
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }
    fn text(&mut self) -> String {
        let n = self.u16() as usize;
        self.at += n;
        let s = plain(self.code.get(self.at - n..self.at).unwrap_or(b"?"));
        // By hand, because looking for a string in a string is a lot of code on a small machine.
        match s.as_bytes().windows(2).position(|w| w == b"{}") {
            Some(i) => format!("{}{}{}", &s[..i], self.name, &s[i + 2..]),
            None => s.into(),
        }
    }
}

pub struct World {
    pub flags: Flags,
    pub land: Rc<Place>,
    pub me: Walker,
    home: (u8, u8, u8),
    pub party: Vec<Kin>,
    /// Friends beyond the six that fit in the party.
    pub lodge: Vec<Kin>,
    pub bag: [i32; N_ITEMS],
    pub coins: i32,
    pub rng: Rng,
    /// Steps until wild kin take notice again.
    grace: i32,
    run: Option<Run>,
    queue: VecDeque<Cmd>,
    /// Finds the file of a place, by its number in the full game.
    files: fn(usize) -> Option<&'static [u8]>,
    /// What each species can do outside battles, a bit for each skill.
    able: &'static [u8],
    /// Villages, and where to land there.
    pub villages: Vec<(usize, (i32, i32), &'static str)>,
    /// What isn't tied to a place: the opening, resting, books, water, lamps, coming home by air, and
    /// water that nobody can swim yet, or that nobody along can.
    common: Vec<&'static [u8]>,
}
impl World {
    /// A new game. None if a file is missing.
    pub fn new(files: fn(usize) -> Option<&'static [u8]>, seed: u64) -> Option<World> {
        let r = &mut Reader::new(files(TALE)?);
        let able = r.bytes(SPECIES.len());
        let villages = list(r, |r| (r.u8() as usize, at(r), r.text()));
        let common = list(r, |r| {
            let n = r.u16() as usize;
            r.bytes(n)
        });
        let mut bag = [0; N_ITEMS];
        (bag[DEW], bag[LANTERN]) = (2, 3);
        let mut flags = [0; 32];
        mark(&mut flags, F_ALWAYS, true);
        let land = Rc::new(Place::read(DAWN.0, files(DAWN.0)?)?);
        let mut w = World {
            flags,
            land,
            me: Walker::new(DAWN.1, DOWN),
            home: HEARTH,
            party: vec![],
            lodge: vec![],
            bag,
            coins: 200,
            rng: Rng(seed | 1),
            grace: 5,
            run: None,
            queue: VecDeque::new(),
            files,
            able,
            villages,
            common,
        };
        w.arrived();
        w.common(0);
        Some(w)
    }
    pub fn has(&self, f: u8) -> bool {
        has(&self.flags, f)
    }
    fn set(&mut self, f: u8, on: bool) {
        mark(&mut self.flags, f, on);
    }
    fn say(&mut self, s: String) {
        self.queue.push_back(Cmd::Say(s));
    }
    fn start(&mut self, code: &'static [u8]) {
        self.run = Some(Run { code, at: 0, name: String::new(), no: 0 });
    }
    fn common(&mut self, i: usize) {
        if let Some(&c) = self.common.get(i) {
            self.start(c);
        }
    }
    /// Nothing is going on, so the player may walk, save or open a menu.
    pub fn idle(&self) -> bool {
        self.queue.is_empty() && self.run.is_none()
    }

    fn arrived(&mut self) {
        self.grace = 5;
        if let Some(i) = self.villages.iter().position(|v| v.0 == self.land.id) {
            self.set(F_BEEN + i as u8, true);
        }
    }
    pub fn go(&mut self, id: usize, to: (i32, i32), dir: u8) -> bool {
        if id != self.land.id {
            let Some(p) = (self.files)(id).and_then(|b| Place::read(id, b)) else {
                return false;
            };
            self.land = Rc::new(p);
        }
        self.me = Walker::new(to, dir);
        self.arrived();
        true
    }
    fn go_home(&mut self) {
        for k in &mut self.party {
            k.heal_full();
        }
        let (id, x, y) = self.home;
        self.go(id as usize, (x as i32, y as i32), UP);
        self.queue.push_back(Cmd::Moved);
    }

    fn seen(&self, t: &Thing) -> bool {
        there(&self.flags, t.on, t.off)
    }
    /// Whether something stands or lies in the way here, or it is water.
    fn wall(&self, x: i32, y: i32) -> bool {
        let mut wall = solid(self.land.tile(x, y));
        for t in self.land.things.iter().filter(|t| (t.x, t.y) == (x, y) && self.seen(t)) {
            if t.bits & bit::SOLID > 0 {
                return true;
            }
            if t.bits & bit::BRIDGE > 0 {
                wall = false;
            }
        }
        wall
    }
    /// Water that somebody in the party can cross. Even a worn-out kin floats, so nobody is ever stranded on an island.
    fn floats(&self, x: i32, y: i32) -> bool {
        // Before the light is back, only the line of old posts across the causeway is free of the Hush.
        self.wet(x, y)
            && self.has(F_SKILL + SWIM)
            && self.swimmer().is_some()
            && self.land.swims
            && (self.has(self.land.lit)
                || self.land.things.iter().any(|t| (t.x, t.y) == (x, y) && t.bits & bit::BRIDGE > 0))
    }
    pub fn wet(&self, x: i32, y: i32) -> bool {
        self.land.tile(x, y) == '~' && self.wall(x, y)
    }
    /// Whose back the player is on, out on the water.
    pub fn swimmer(&self) -> Option<&Kin> {
        self.party.iter().find(|k| self.can(k, SWIM))
    }
    pub fn afloat(&self) -> bool {
        self.wet(self.me.at.0, self.me.at.1)
    }
    /// Somebody bright is along, so dark places are less so.
    pub fn shining(&self) -> bool {
        self.has(F_SKILL + SHINE) && self.party.iter().any(|k| k.alive() && self.can(k, SHINE))
    }
    pub fn blocked(&self, x: i32, y: i32) -> bool {
        self.wall(x, y) && !self.floats(x, y)
    }
    fn script(&self, x: i32, y: i32, bits: u8) -> Option<&'static [u8]> {
        self.land
            .things
            .iter()
            .find(|t| {
                (t.x, t.y) == (x, y) && self.seen(t) && (t.bits & bits == bits) && (bits > 0 || t.bits & bit::STEP == 0)
            })
            .and_then(|t| self.land.scripts.get(t.script as usize))
            .copied()
    }

    /// One frame of an idle world. True if the player reached a tile.
    pub fn walk(&mut self, pad: &Pad, dots: i32) -> bool {
        let landed = self.me.advance(dots);
        if landed && self.stepped() {
            return true;
        }
        let mut me = self.me.clone();
        me.begin(pad, |x, y| self.blocked(x, y));
        self.me = me;
        if self.me.moving() {
            return landed;
        }
        let f = self.me.facing();
        if pad.hit(Pad::A) {
            self.poke(f);
        } else if pad.hit(Pad::UP | Pad::DOWN | Pad::LEFT | Pad::RIGHT) {
            if let Some(s) = self.script(f.0, f.1, bit::BUMP) {
                self.start(s);
            }
        }
        landed
    }
    /// Pressing A towards something.
    fn poke(&mut self, f: (i32, i32)) {
        if self.floats(f.0, f.1) {
            if let Some(n) = self.swimmer().map(|k| k.name()) {
                return self.say(format!("The water is cold and clear. {n} can carry you, so just walk in."));
            }
        }
        if let Some(s) = self.script(f.0, f.1, 0) {
            return self.start(s);
        }
        match self.land.tile(f.0, f.1) {
            // People talk across counters.
            'c' => {
                let d = delta(self.me.dir);
                if let Some(s) = self.script(f.0 + d.0, f.1 + d.1, 0) {
                    self.start(s);
                }
            }
            'h' => self.common(1),
            'k' => self.common(2),
            '~' => self.common(if !self.has(F_SKILL + SWIM) || !self.land.swims {
                3
            } else if self.has(self.land.lit) {
                7
            } else {
                6
            }),
            'L' => self.common(4),
            _ => {}
        }
    }
    /// What happens on reaching a tile. True if something did.
    fn stepped(&mut self) -> bool {
        let (x, y) = self.me.at;
        self.rng.0 ^= (x + y * 64) as u64;
        if let Some(s) = self.script(x, y, bit::STEP) {
            self.start(s);
            return true;
        }
        let awake = self.party.iter().any(|k| k.alive());
        if awake {
            if let Some(s) = self.spotted(x, y) {
                self.start(s);
                return true;
            }
        }
        self.grace -= 1;
        let land = self.land.clone();
        let (kinds, often) = if self.wet(x, y) {
            (&land.fish, 7)
        } else {
            (&land.wild, if wild_tile(land.tile(x, y)) { 10 } else { 0 })
        };
        if self.grace >= 0 || !awake || kinds.is_empty() || !self.rng.pct(often) {
            return false;
        }
        let k = Kin::met(kinds, land.lvls, &mut self.rng);
        self.queue.push_back(Cmd::Fight(Foe::Wild, vec![k]));
        true
    }
    /// Keepers challenge anyone who crosses their line of sight.
    fn spotted(&self, x: i32, y: i32) -> Option<&'static [u8]> {
        for t in self.land.things.iter().filter(|t| t.bits & bit::SIGHT > 0 && self.seen(t)) {
            let d = delta(t.dir);
            for i in 1..=4 {
                let p = (t.x + d.0 * i, t.y + d.1 * i);
                if p == (x, y) {
                    return self.land.scripts.get(t.script as usize).copied();
                }
                if self.wall(p.0, p.1) {
                    break;
                }
            }
        }
        None
    }

    /// The weather for a battle here.
    pub fn sky(&mut self) -> Weather {
        if self.land.sky == Weather::Clear && self.land.open && self.has(F_BEACON) && self.rng.pct(15) {
            return [Weather::Sun, Weather::Rain, Weather::Gale][self.rng.below(3) as usize];
        }
        self.land.sky
    }
    fn can(&self, k: &Kin, skill: u8) -> bool {
        self.able.get(k.kind as usize).is_some_and(|a| a >> skill & 1 > 0)
    }
    /// Somebody in the party who can do this and is awake.
    pub fn helper(&self, skill: u8) -> Option<String> {
        self.party.iter().find(|k| k.alive() && self.can(k, skill)).map(|k| k.name().into())
    }
    pub fn join(&mut self, k: Kin) {
        let n = k.name();
        if self.party.len() < 6 {
            self.party.push(k);
            return;
        }
        self.lodge.push(k);
        self.say(format!("Your party is full, so {n} went ahead to the hearth lodge. Ask at any hearth to swap."));
    }

    /// What to show next, if anything.
    pub fn next(&mut self) -> Option<Cmd> {
        loop {
            if let Some(c) = self.queue.pop_front() {
                return Some(c);
            }
            let mut r = self.run.take()?;
            if let Some(c) = self.act(&mut r) {
                self.queue.push_back(c);
            }
            if r.at < r.code.len() {
                self.run = Some(r);
            }
        }
    }
    /// Lets whatever is going on run to its end unseen, because the game is closing: a save has to have all of it. Nobody
    /// fights or agrees to anything meanwhile.
    pub fn finish(&mut self) {
        while let Some(c) = self.next() {
            match c {
                Cmd::Ask(_) => self.answer(false),
                Cmd::Fight(..) => (self.run, self.queue) = (None, VecDeque::new()),
                _ => {}
            }
        }
    }
    /// The next step of a script. It ends by moving `at` past the last one.
    #[inline(never)]
    fn act(&mut self, r: &mut Run) -> Option<Cmd> {
        let step = r.u8();
        // Nobody left to fight with: that can wait.
        if matches!(step, op::DUEL | op::BOSS) && !self.party.iter().any(|k| k.alive()) {
            r.at = r.code.len();
            return None;
        }
        match step {
            op::SAY => return Some(Cmd::Say(r.text())),
            op::SET => {
                let f = r.u8();
                self.set(f, true);
                return Some(Cmd::Changed);
            }
            op::UNSET => {
                let f = r.u8();
                self.set(f, false);
                return Some(Cmd::Changed);
            }
            op::GIVE => {
                let (i, n) = (r.u8() as usize % N_ITEMS, r.u8() as i32);
                self.bag[i] = (self.bag[i] + n).min(99);
                return Some(Cmd::Say(if n == 1 {
                    format!("You found {}!", a(ITEMS[i].name))
                } else {
                    format!("You found {n} {}s!", ITEMS[i].name)
                }));
            }
            op::JOIN => {
                let (sp, l) = (r.u16() % SPECIES.len() as u16, r.u8());
                let mut k = Kin::wild(sp, l, &mut self.rng);
                k.hp = k.max_hp();
                self.queue.push_back(Cmd::Say(format!("{} joined you!", k.name())));
                self.join(k);
            }
            op::HEAL => {
                for k in &mut self.party {
                    k.heal_full();
                }
                self.home = (self.land.id as u8, self.me.at.0 as u8, self.me.at.1 as u8);
                if !self.party.is_empty() {
                    return Some(Cmd::Say("Everyone is rested and glowing.".into()));
                }
            }
            op::LIGHT => {
                let f = r.u8();
                self.set(f, true);
                return Some(Cmd::Light);
            }
            op::SHOP => {
                let n = r.u8();
                return Some(Cmd::Shop((0..N_BATTLE).chain((0..n).map(|_| r.u8() as usize % N_ITEMS)).collect()));
            }
            op::LODGE => return Some(Cmd::Lodge),
            op::ASK => {
                let s = r.text();
                r.no = r.u16() as usize;
                return Some(Cmd::Ask(s));
            }
            op::IF => {
                let (f, n) = (r.u8(), r.u16() as usize);
                if !self.has(f) {
                    r.at += n;
                }
            }
            op::UNLESS => {
                let (f, n) = (r.u8(), r.u16() as usize);
                if self.has(f) {
                    r.at += n;
                }
            }
            op::DUEL => {
                let k = r.u8() as usize;
                return Some(Cmd::Fight(
                    Foe::Keeper(k),
                    KEEPERS.get(k)?.team.iter().map(|t| Kin::new(t.0, t.1)).collect(),
                ));
            }
            op::BOSS => {
                let (sp, l) = (r.u16() % SPECIES.len() as u16, r.u8());
                return Some(Cmd::Fight(Foe::Boss, vec![Kin::new(sp, l)]));
            }
            op::GO => {
                let (id, x, y, d) = (r.u8() as usize, r.u8() as i32, r.u8() as i32, r.u8());
                return self.go(id, (x, y), d).then_some(Cmd::Moved);
            }
            op::ENDING => return Some(Cmd::Ending),
            op::HELPER => {
                let (k, n) = (r.u8(), r.u16() as usize);
                match self.helper(k) {
                    Some(s) => r.name = s,
                    None => r.at += n,
                }
            }
            op::LACKING => {
                let (k, n) = (r.u8(), r.u16() as usize);
                if self.party.iter().chain(&self.lodge).any(|w| self.can(w, k)) {
                    r.at += n;
                }
            }
            op::PAY => {
                let n = r.u16() as i32;
                self.coins += n;
                return Some(Cmd::Say(format!("You received {n} coins.")));
            }
            _ => r.at = r.code.len(),
        }
        None
    }
    /// The answer to a `Cmd::Ask`.
    pub fn answer(&mut self, yes: bool) {
        if let (Some(r), false) = (&mut self.run, yes) {
            r.at += r.no;
            if r.at >= r.code.len() {
                self.run = None;
            }
        }
    }

    /// What a battle leads to. The rest of a script goes on only after a win.
    #[inline(never)]
    pub fn settle(&mut self, b: &mut Battle) {
        self.party = core::mem::take(&mut b.mine);
        self.grace = 5;
        match (b.over, b.foe) {
            (Some(Outcome::Caught), _) => {
                if let Some(k) = b.theirs.pop() {
                    self.join(k);
                }
            }
            (Some(Outcome::Won), Foe::Wild) => self.coins += 4 + b.theirs.first().map_or(0, |k| k.level as i32) * 2,
            (Some(Outcome::Won), _) => {}
            (Some(Outcome::Lost), _) => {
                self.run = None;
                let fee = self.coins / 10;
                self.coins -= fee;
                self.go_home();
                self.say(format!("Your lantern guttered out...\nKind hands carried you back to the hearth. You're {fee} coins lighter, but everyone is warm and well."));
                return;
            }
            _ => self.run = None,
        }
        for i in 0..self.party.len() {
            let k = &mut self.party[i];
            let Some((l, to)) = k.species().evo else { continue };
            if !k.alive() || k.level < l || b.grew.get(i) != Some(&true) {
                continue;
            }
            let old = k.name();
            k.blaze(to);
            self.say(format!("{old} blazed up into {}!", SPECIES[to as usize].name));
        }
    }

    /// Villages the player can fly to, by their place in `villages`.
    pub fn been(&self) -> Vec<usize> {
        (0..self.villages.len())
            .filter(|&i| self.has(F_BEEN + i as u8) && self.villages[i].0 != self.land.id)
            .collect()
    }
    /// Flies there, or says why not.
    pub fn fly(&mut self, i: usize) {
        let who = self.helper(FLY);
        if self.afloat() {
            self.say("Nobody can take off from the water. Swim ashore first.".into());
        } else if !self.land.open {
            self.say("You'd only bump your head. You'll have to walk out from here first.".into());
        } else if let (Some(who), Some(&(id, to, name))) = (who, self.villages.get(i)) {
            self.say(format!("{who} carries you over the sea and the rooftops, all the way to {name}."));
            self.go(id, to, DOWN);
            self.queue.push_back(Cmd::Moved);
            if id == DAWN.0 {
                self.common(5);
            }
        } else if let Some(k) = self.party.iter().find(|k| self.can(k, FLY)) {
            let n = k.name();
            self.say(format!("{n} could carry you, but it needs a rest first."));
        } else {
            self.say("None of your kin can carry you. A Gale kin could, or one with wings, if it's big enough.".into());
        }
    }

    pub fn save(&self) -> Save {
        let (x, y) = self.me.at;
        Save {
            at: (self.land.id as u8, x as u8, y as u8, self.me.dir),
            home: self.home,
            coins: self.coins,
            bag: self.bag,
            party: self.party.clone(),
            lodge: self.lodge.clone(),
            flags: self.flags,
            stamp: 0,
        }
    }
    /// Goes on from a save. Someone in a wall, or in a place that isn't there, wakes up at the hearth.
    pub fn load(&mut self, s: Save) {
        let (id, x, y, d) = s.at;
        (self.run, self.queue) = (None, VecDeque::new());
        (self.flags, self.home, self.coins, self.bag, self.party, self.lodge) =
            (s.flags, s.home, s.coins, s.bag, s.party, s.lodge);
        self.set(F_ALWAYS, true);
        if !self.go(id as usize, (x as i32, y as i32), d % 4) || self.blocked(x as i32, y as i32) {
            self.go_home();
            self.queue.clear();
        }
    }
}
