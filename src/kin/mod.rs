//! One kin that belongs to somebody, or might: its level, health, moves and gifts. `art` draws it, out of the parts in `kit`.
pub mod art;
pub mod kit;

use crate::data::*;
use crate::engine::rng::Rng;

pub const MAX_LEVEL: u8 = 50;

#[derive(Clone, Debug, PartialEq)]
pub struct Kin {
    pub kind: u16,
    pub level: u8,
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
    pub fn new(kind: u16, level: u8) -> Self {
        let mut k = Kin {
            kind,
            level,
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
        if !k.moves.iter().any(|&m| MOVES[m as usize].cost == 0 && MOVES[m as usize].power > 0) {
            let free = known.iter().rev().find(|&&m| MOVES[m as usize].cost == 0 && MOVES[m as usize].power > 0);
            if let Some(&f) = free {
                k.moves[0] = f;
            }
        }
        k.hp = k.max_hp();
        k
    }

    /// A kin met in the wild, with its own temper, gifts and trait. About one in two hundred is gilded.
    pub fn wild(kind: u16, level: u8, r: &mut Rng) -> Self {
        let mut k = Kin::new(kind, level);
        k.temper = r.below(TEMPERS.len() as u32) as u8;
        k.gild = r.below(200) == 0;
        k.gift = std::array::from_fn(|_| if k.gild { 10 + r.below(6) } else { r.below(16) } as u8);
        k.knack = r.below(2) as u8;
        k.hp = k.max_hp();
        k
    }

    /// The same kin with none of its gifts below this.
    pub fn gifted(mut self, least: u8) -> Self {
        for gift in &mut self.gift {
            *gift = (*gift).max(least);
        }
        self.hp = self.max_hp();
        self
    }

    pub fn talent(&self) -> Trait {
        self.species().traits[self.knack as usize & 1]
    }

    pub fn points_left(&self) -> i32 {
        self.level as i32 - self.train.iter().map(|t| *t as i32).sum::<i32>()
    }

    pub fn species(&self) -> &'static Species {
        &SPECIES[self.kind as usize]
    }

    /// What it is called: its own name, or else its species. For the species alone, ask `species().name`.
    pub fn name(&self) -> &'static str {
        self.nick.unwrap_or(self.species().name)
    }

    /// All moves this kin has learned so far, oldest first, then those it was taught.
    pub fn known(&self) -> Vec<u8> {
        let mut v = vec![];
        for (l, m) in learnset(self.kind as usize) {
            if l <= self.level && !v.contains(&m) {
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
        let (b, l) = (self.species().base[0], self.level as i32);
        let b = b + (self.gift[0] as i32 - 7) / 2;
        (10 + l + b * (l + 6) / 42) * (100 + self.train[0] as i32) / 100
    }

    pub fn stat(&self, i: usize) -> i32 {
        let b = self.species().base[i + 1] + (self.gift[i + 1] as i32 - 7) / 2;
        let t = TEMPERS[self.temper as usize % TEMPERS.len()];
        let mood = 100 + if t.1 == i { 10 } else { 0 } - if t.2 == i { 10 } else { 0 };
        (4 + b * (self.level as i32 + 10) / 32) * (100 + self.train[i + 1] as i32) / 100 * mood / 100
    }

    pub fn xp_need(&self) -> i32 {
        let l = self.level as i32;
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
