//! A small save for machines that don't keep the full game's: where the player is, their kin, and what they carry.
//! Everything is checked on the way in, so a damaged save is refused rather than half believed.
#[cfg(target_arch = "ez80")]
use crate::int::i32;
use crate::battle::{Kin, MAX_LVL};
use crate::data::*;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    /// The map, the tile and the direction.
    pub at: (u8, u8, u8, u8),
    pub coins: i32,
    pub bag: [i32; N_ITEMS],
    pub party: Vec<Kin>,
    pub lodge: Vec<Kin>,
    /// Which keepers have been beaten.
    pub beaten: [bool; N_KEEPERS],
    /// Which things lying about have been picked up, a bit for each.
    pub found: u64,
    /// Goes up with every save, so that the latest of several can be told.
    pub stamp: u32,
}

/// The format's own number is at the end; raise it when the format changes, and keep reading the old ones.
const MARK: [u8; 4] = *b"LKS2";
/// Without `found` and `stamp`.
const FIRST: [u8; 4] = *b"LKS1";
const KIN: usize = 24;

fn sum(b: &[u8]) -> u32 { b.iter().fold(0x811c_9dc5, |s, b| (s ^ *b as u32).wrapping_mul(0x0100_0193)) }

/// Names are left out: only the full game gives them.
fn put(o: &mut Vec<u8>, k: &Kin) {
    let status = [Status::Fine, Status::Scorch, Status::Chill, Status::Snooze, Status::Daze].iter().position(|s| *s == k.status).unwrap_or(0);
    o.extend(k.sp.to_le_bytes());
    o.extend([k.lvl, status as u8, k.temper, k.charm, k.gild as u8 | k.knack << 1 | (k.read as u8) << 2]);
    o.extend((k.xp as u16).to_le_bytes());
    o.extend((k.hp as u16).to_le_bytes());
    o.extend(k.gift);
    o.extend(k.train);
    for l in [&k.moves, &k.taught] { o.push(l.len() as u8); o.extend(l); }
}
struct Bytes<'a>(&'a [u8]);
impl Bytes<'_> {
    fn u8(&mut self) -> Option<u8> { let (a, b) = self.0.split_first()?; self.0 = b; Some(*a) }
    fn u16(&mut self) -> Option<u16> { Some(u16::from_le_bytes([self.u8()?, self.u8()?])) }
    fn below(&mut self, n: usize) -> Option<u8> { self.u8().filter(|v| (*v as usize) < n) }
    fn four(&mut self, n: usize) -> Option<[u8; 4]> { Some([self.below(n)?, self.below(n)?, self.below(n)?, self.below(n)?]) }
    fn moves(&mut self) -> Option<Vec<u8>> { (0..self.u8()?).map(|_| self.below(MOVES.len())).collect() }
    fn kin(&mut self) -> Option<Kin> {
        let sp = self.u16().filter(|s| (*s as usize) < N_SPECIES)?;
        let lvl = self.u8().filter(|l| (1..=MAX_LVL).contains(l))?;
        let mut k = Kin::new(sp, lvl);
        k.status = [Status::Fine, Status::Scorch, Status::Chill, Status::Snooze, Status::Daze][self.below(5)? as usize];
        (k.temper, k.charm) = (self.below(TEMPERS.len())?, self.below(CHARMS.len())?);
        let f = self.below(8)?;
        (k.gild, k.knack, k.read) = (f & 1 > 0, f >> 1 & 1, f & 4 > 0);
        (k.xp, k.hp) = (self.u16()? as i32, self.u16()? as i32);
        (k.gift, k.train) = (self.four(16)?, self.four(21)?);
        (k.moves, k.taught) = (self.moves()?, self.moves()?);
        ((1..=4).contains(&k.moves.len()) && k.hp <= k.max_hp()).then_some(k)
    }
}

impl Save {
    pub fn pack(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(96 + KIN * (self.party.len() + self.lodge.len()));
        o.extend(MARK);
        let (m, x, y, d) = self.at;
        o.extend([m, x, y, d]);
        o.extend((self.coins as core::primitive::i32).to_le_bytes());
        for n in self.bag { o.extend((n.clamp(0, 9999) as u16).to_le_bytes()); }
        o.extend(self.beaten.map(|b| b as u8));
        for l in [&self.party, &self.lodge] { o.extend((l.len() as u16).to_le_bytes()); for k in l { put(&mut o, k); } }
        o.extend(self.found.to_le_bytes());
        o.extend(self.stamp.to_le_bytes());
        let s = sum(&o);
        o.extend(s.to_le_bytes());
        o
    }
    pub fn open(b: &[u8]) -> Option<Save> {
        let (b, s) = b.split_at_checked(b.len().checked_sub(4)?)?;
        if sum(b).to_le_bytes() != *s { return None; }
        let old = b.starts_with(&FIRST);
        let mut b = Bytes(b.strip_prefix(if old { &FIRST } else { &MARK })?);
        let at = (b.u8()?, b.u8()?, b.u8()?, b.below(4)?);
        let coins = core::primitive::i32::from_le_bytes([b.u8()?, b.u8()?, b.u8()?, b.u8()?]) as i32;
        let (mut bag, mut beaten) = ([0; N_ITEMS], [false; N_KEEPERS]);
        for n in &mut bag { *n = b.u16()? as i32; }
        for f in &mut beaten { *f = b.below(2)? == 1; }
        let party: Vec<Kin> = (0..b.u16()?).map(|_| b.kin()).collect::<Option<_>>()?;
        let lodge = (0..b.u16()?).map(|_| b.kin()).collect::<Option<_>>()?;
        let (mut found, mut stamp) = (0, 0);
        if !old {
            for i in 0..8 { found |= (b.u8()? as u64) << (i * 8); }
            for i in 0..4 { stamp |= (b.u8()? as u32) << (i * 8); }
        }
        ((1..=6).contains(&party.len()) && b.0.is_empty()).then_some(Save { at, coins, bag, party, lodge, beaten, found, stamp })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Rng;
    fn some() -> Save {
        let mut r = Rng(77);
        let mut kin = |n: u16| -> Vec<Kin> { (0..n).map(|i| {
            let mut k = Kin::wild((i * 37) % N_SPECIES as u16, 1 + (i % 50) as u8, &mut r);
            (k.xp, k.hp, k.status, k.train[1]) = (i as i32 * 9, i as i32 % 11, Status::Chill, 20);
            k.taught.push(5);
            k
        }).collect() };
        let mut s = Save { at: (2, 11, 13, 3), coins: 123456, bag: [7; N_ITEMS], party: kin(6), lodge: kin(300), beaten: [false; N_KEEPERS], found: 0x8000_0000_0000_0401, stamp: 70000 };
        s.beaten[3] = true;
        s
    }
    #[test]
    fn comes_back_as_it_was() { let s = some(); assert_eq!(Save::open(&s.pack()), Some(s)); }
    #[test]
    fn the_first_format_still_opens() {
        let mut s = some();
        let b = s.pack();
        let mut b = b[..b.len() - 16].to_vec();
        b[..4].copy_from_slice(&FIRST);
        b.extend(sum(&b).to_le_bytes());
        (s.found, s.stamp) = (0, 0);
        assert_eq!(Save::open(&b), Some(s));
    }
    #[test]
    fn damage_is_refused() {
        let mut s = some();
        s.lodge.clear();
        let b = s.pack();
        for i in 0..b.len() { let mut c = b.clone(); c[i] ^= 4; assert!(Save::open(&c).is_none(), "byte {i}"); assert!(Save::open(&b[..i]).is_none(), "cut at {i}"); }
        // Sums can be right and the rest nonsense: that must be refused too, or at least harmless.
        let mut r = Rng(5);
        for _ in 0..20000 {
            let mut c = b[..b.len() - 4].to_vec();
            for _ in 0..1 + r.below(3) { let i = r.below(c.len() as u32) as usize; c[i] = r.next() as u8; }
            c.extend(sum(&c).to_le_bytes());
            if let Some(s) = Save::open(&c) { for k in &s.party { let _ = (k.name(), k.max_hp(), k.known()); } }
        }
        s.party.clear();
        assert!(Save::open(&s.pack()).is_none(), "nobody to walk with");
    }
}
