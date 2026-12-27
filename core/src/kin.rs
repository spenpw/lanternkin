//! One kin that belongs to somebody, or might: its level, health, moves and gifts.
use crate::data::*;
use crate::prelude::*;
use crate::rng::Rng;

/// As far as the numbers go. An edition may stop earlier.
pub const MAX_LEVEL: u8 = 80;
/// How warmly a kin feels about somebody it has just met.
pub const NEW_BOND: u8 = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Kin {
    /// Its species: a row of SPECIES.
    pub kind: u16,
    pub level: u8,
    /// Glow gathered towards the next level.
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
    /// A row of CHARMS. 0 is none.
    pub charm: u8,
    /// Born golden, which is rare.
    pub gild: bool,
    /// Which of the species' two traits it was born with.
    pub knack: u8,
    /// Moves it was taught, on top of those it learns by growing. See features/lessons.
    pub taught: Vec<u8>,
    /// The name painted on its lantern, if it has one. Made by features/names.rs only, so it is always safe to draw and save.
    pub nick: Option<&'static str>,
    /// Its flame has been read, so its page shows its gifts. See features/flame.rs.
    pub read: bool,
    /// How warmly it feels about the player. See features/friendship.
    pub bond: u8,
    /// It sits by the fire in the Warming House, which only somebody at the lodge can. See features/nursery.
    pub by_fire: bool,
}

impl Kin {
    pub fn new(kind: u16, level: u8) -> Self {
        let mut kin = Kin {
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
            bond: NEW_BOND,
            by_fire: false,
        };
        let known = kin.known();
        kin.moves = known[known.len().saturating_sub(4)..].to_vec();
        // Always keep a free attack available.
        let free = |id: &&u8| MOVES[**id as usize].cost == 0 && MOVES[**id as usize].power > 0;
        if !kin.moves.iter().any(|id| free(&id)) {
            if let Some(&id) = known.iter().rev().find(free) {
                kin.moves[0] = id;
            }
        }
        kin.hp = kin.max_hp();
        kin
    }

    /// A kin met in the wild, with its own temper, gifts and trait. About one in two hundred is gilded.
    pub fn wild(kind: u16, level: u8, rng: &mut Rng) -> Self {
        let mut kin = Kin::new(kind, level);
        kin.temper = rng.below(TEMPERS.len() as u32) as u8;
        kin.gild = rng.below(200) == 0;
        kin.gift = core::array::from_fn(|_| if kin.gild { 10 + rng.below(6) } else { rng.below(16) } as u8);
        kin.knack = rng.below(2) as u8;
        kin.hp = kin.max_hp();
        kin
    }

    /// The same kin with none of its gifts below this.
    pub fn gifted(mut self, least: u8) -> Self {
        for gift in &mut self.gift {
            *gift = (*gift).max(least);
        }
        self.hp = self.max_hp();
        self
    }

    /// Whoever steps out of the grass, given how common each kind is there and how strong they get.
    pub fn met(wild: &[(u16, u32)], (least, most): (u8, u8), rng: &mut Rng) -> Self {
        let kind = rng.weighted(wild);
        let level = least + rng.below((most - least + 1) as u32) as u8;
        Kin::wild(kind, level, rng)
    }

    /// Turns into a later form, keeping all it knows.
    pub fn blaze(&mut self, form: u16) {
        let (max_hp, knew) = (self.max_hp(), self.known());
        self.kind = form;
        self.keep(&knew);
        self.hp += self.max_hp() - max_hp;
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
        let grown_into = learnset(self.kind as usize).into_iter().filter(|(level, _)| *level <= self.level);
        let mut known = vec![];
        for id in grown_into.map(|(_, id)| id).chain(self.taught.iter().copied()) {
            if !known.contains(&id) {
                known.push(id);
            }
        }
        known
    }

    pub fn max_hp(&self) -> i32 {
        let base = self.species().base[0] + (self.gift[0] as i32 - 7) / 2;
        let level = self.level as i32;
        (10 + level + base * (level + 6) / 42) * (100 + self.train[0] as i32) / 100
    }

    /// ATTACK, GUARD or SPEED.
    pub fn stat(&self, stat: usize) -> i32 {
        let base = self.species().base[stat + 1] + (self.gift[stat + 1] as i32 - 7) / 2;
        let (_, up, down) = TEMPERS[self.temper as usize % TEMPERS.len()];
        let mood = 100 + if up == stat { 10 } else { 0 } - if down == stat { 10 } else { 0 };
        (4 + base * (self.level as i32 + 10) / 32) * (100 + self.train[stat + 1] as i32) / 100 * mood / 100
    }

    /// Glow it takes to reach the next level.
    pub fn xp_need(&self) -> i32 {
        let level = self.level as i32;
        10 + 5 * level + level * level * 6 / 10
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
            FERNHEART..=DAYHEART => self.alive() && self.species().alt.iter().any(|(stone, _)| *stone == item),
            _ => false,
        }
    }

    pub fn apply(&mut self, item: usize) {
        // What mends a good part of a kin of level 50 should do so for a larger one as well.
        let larger = (self.level as i32 - 50).max(0);
        match item {
            DEW => self.hp = (self.hp + 25 + larger / 2).min(self.max_hp()),
            HONEY => self.hp = (self.hp + 70 + larger).min(self.max_hp()),
            BALM => self.status = Status::Fine,
            EMBERSEED => self.hp = self.max_hp() / 2,
            _ => {}
        }
    }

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
