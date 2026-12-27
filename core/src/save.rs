//! A small save for machines that don't keep the full game's: where the player is, their kin, and what they carry.
//! Everything is checked on the way in, so a damaged save is refused rather than half believed.
use crate::data::*;
use crate::edition::LITE;
use crate::kin::Kin;
use crate::prelude::*;
use crate::tale;

#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    /// The map, the tile and the direction.
    pub at: (u8, u8, u8, u8),
    pub coins: i32,
    pub bag: [i32; N_ITEMS],
    pub party: Vec<Kin>,
    pub lodge: Vec<Kin>,
    /// Where to wake up after losing: the map and the tile.
    pub home: (u8, u8, u8),
    /// What has happened so far, by the full game's own numbers: keepers beaten come first.
    pub flags: tale::Flags,
    /// Goes up with every save, so that the latest of several can be told.
    pub stamp: u32,
}

/// The format's own number is at the end; raise it when the format changes, and keep reading the old ones.
const MARK: [u8; 4] = *b"LKS3";
/// From before there was a story: keepers and finds had places of their own, and the first had no finds and no stamp.
const SECOND: [u8; 4] = *b"LKS2";
const FIRST: [u8; 4] = *b"LKS1";
/// How many keepers there were then.
const OLD_KEEPERS: usize = 34;
/// About how many bytes a kin takes.
const KIN: usize = 24;

fn sum(b: &[u8]) -> u32 {
    b.iter().fold(0x811c_9dc5, |s, b| (s ^ *b as u32).wrapping_mul(0x0100_0193))
}

/// Names are left out: only the full game gives them.
fn put(o: &mut Vec<u8>, k: &Kin) {
    let status = [Status::Fine, Status::Scorch, Status::Chill, Status::Snooze, Status::Daze]
        .iter()
        .position(|s| *s == k.status)
        .unwrap_or(0);
    o.extend(k.kind.to_le_bytes());
    o.extend([k.level, status as u8, k.temper, k.charm, k.gild as u8 | k.knack << 1 | (k.read as u8) << 2]);
    o.extend((k.xp as u16).to_le_bytes());
    o.extend((k.hp as u16).to_le_bytes());
    o.extend(k.gift);
    o.extend(k.train);
    for l in [&k.moves, &k.taught] {
        o.push(l.len() as u8);
        o.extend(l);
    }
}
struct Bytes<'a>(&'a [u8]);
impl Bytes<'_> {
    fn u8(&mut self) -> Option<u8> {
        let (a, b) = self.0.split_first()?;
        self.0 = b;
        Some(*a)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.u8()?, self.u8()?]))
    }
    fn below(&mut self, n: usize) -> Option<u8> {
        self.u8().filter(|v| (*v as usize) < n)
    }
    fn four(&mut self, n: usize) -> Option<[u8; 4]> {
        Some([self.below(n)?, self.below(n)?, self.below(n)?, self.below(n)?])
    }
    fn moves(&mut self) -> Option<Vec<u8>> {
        (0..self.u8()?).map(|_| self.below(MOVES.len())).collect()
    }
    fn kins(&mut self) -> Option<Vec<Kin>> {
        let mut v = Vec::new();
        for _ in 0..self.u16()? {
            v.push(self.kin()?);
        }
        Some(v)
    }
    fn kin(&mut self) -> Option<Kin> {
        let sp = self.u16().filter(|s| (*s as usize) < SPECIES.len())?;
        let lvl = self.u8().filter(|l| (1..=LITE.top_level).contains(l))?;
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
        o.extend(self.coins.to_le_bytes());
        for n in self.bag {
            o.extend((n.clamp(0, 9999) as u16).to_le_bytes());
        }
        o.extend([self.home.0, self.home.1, self.home.2]);
        o.extend(self.flags);
        for l in [&self.party, &self.lodge] {
            o.extend((l.len() as u16).to_le_bytes());
            for k in l {
                put(&mut o, k);
            }
        }
        o.extend(self.stamp.to_le_bytes());
        let s = sum(&o);
        o.extend(s.to_le_bytes());
        o
    }
    pub fn open(b: &[u8]) -> Option<Save> {
        let (b, s) = b.split_at_checked(b.len().checked_sub(4)?)?;
        if sum(b).to_le_bytes() != *s {
            return None;
        }
        let (first, old) = (b.starts_with(&FIRST), !b.starts_with(&MARK));
        let mut b = Bytes(b.strip_prefix(if first {
            &FIRST
        } else if old {
            &SECOND
        } else {
            &MARK
        })?);
        let at = (b.u8()?, b.u8()?, b.u8()?, b.below(4)?);
        let coins = i32::from_le_bytes([b.u8()?, b.u8()?, b.u8()?, b.u8()?]).clamp(0, 999_999);
        let (mut bag, mut flags, mut home) = ([0; N_ITEMS], [0; 32], tale::HEARTH);
        for n in &mut bag {
            *n = b.u16()? as i32;
        }
        if old {
            for k in 0..OLD_KEEPERS {
                if b.below(2)? == 1 {
                    tale::mark(&mut flags, k as u8, true);
                }
            }
            tale::mark(&mut flags, tale::F_START, true);
        } else {
            home = (b.u8()?, b.u8()?, b.u8()?);
            for f in &mut flags {
                *f = b.u8()?;
            }
        }
        let (party, lodge) = (b.kins()?, b.kins()?);
        let mut stamp = 0;
        if old && !first {
            for i in 0..8 {
                let found = b.u8()?;
                for k in 0..8 {
                    if i < 5 && found >> k & 1 > 0 {
                        tale::mark(&mut flags, 40 + i * 8 + k, true);
                    }
                }
            }
        }
        if !first {
            for i in 0..4 {
                stamp |= (b.u8()? as u32) << (i * 8);
            }
        }
        // Only someone who hasn't chosen their first kin yet walks alone.
        (party.len() <= 6 && !(party.is_empty() && tale::has(&flags, tale::F_START)) && b.0.is_empty())
            .then_some(Save { at, coins, bag, party, lodge, home, flags, stamp })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    fn some() -> Save {
        let mut r = Rng(77);
        let mut kin = |n: u16| -> Vec<Kin> {
            (0..n)
                .map(|i| {
                    let mut k = Kin::wild((i * 37) % SPECIES.len() as u16, 1 + (i % 50) as u8, &mut r);
                    (k.xp, k.hp, k.status, k.train[1]) = (i as i32 * 9, i as i32 % 11, Status::Chill, 20);
                    k.taught.push(5);
                    k
                })
                .collect()
        };
        let mut s = Save {
            at: (2, 11, 13, 3),
            coins: 123456,
            bag: [7; N_ITEMS],
            party: kin(6),
            lodge: kin(300),
            home: (3, 4, 5),
            flags: [0; 32],
            stamp: 70000,
        };
        for f in [3, 80, 41, 169] {
            tale::mark(&mut s.flags, f, true);
        }
        s
    }
    #[test]
    fn comes_back_as_it_was() {
        let s = some();
        assert_eq!(Save::open(&s.pack()), Some(s));
    }
    #[test]
    fn the_older_formats_still_open() {
        let mut s = some();
        (s.home, s.flags) = (tale::HEARTH, [0; 32]);
        for f in [3, 80, 41, 50] {
            tale::mark(&mut s.flags, f, true);
        }
        let b = s.pack();
        // The keepers' bytes took the place of the hearth and the flags, and the finds came before the stamp.
        let (from, to) = (12 + N_ITEMS * 2, b.len() - 8);
        for mark in [SECOND, FIRST] {
            let mut o = b[..from].to_vec();
            o[..4].copy_from_slice(&mark);
            o.extend((0..OLD_KEEPERS).map(|k| (k == 3) as u8));
            o.extend(&b[from + 35..to]);
            if mark == SECOND {
                o.extend((1u64 << 1 | 1 << 10).to_le_bytes());
                o.extend(70000u32.to_le_bytes());
            } else {
                s.stamp = 0;
                for f in [41, 50] {
                    tale::mark(&mut s.flags, f, false);
                }
            }
            o.extend(sum(&o).to_le_bytes());
            assert_eq!(Save::open(&o), Some(s.clone()));
        }
    }
    #[test]
    fn damage_is_refused() {
        let mut s = some();
        s.lodge.clear();
        let b = s.pack();
        for i in 0..b.len() {
            let mut c = b.clone();
            c[i] ^= 4;
            assert!(Save::open(&c).is_none(), "byte {i}");
            assert!(Save::open(&b[..i]).is_none(), "cut at {i}");
        }
        // Sums can be right and the rest nonsense: that must be refused too, or at least harmless.
        let mut r = Rng(5);
        for _ in 0..20000 {
            let mut c = b[..b.len() - 4].to_vec();
            for _ in 0..1 + r.below(3) {
                let i = r.below(c.len() as u32) as usize;
                c[i] = r.next() as u8;
            }
            c.extend(sum(&c).to_le_bytes());
            if let Some(s) = Save::open(&c) {
                for k in &s.party {
                    let _ = (k.name(), k.max_hp(), k.known());
                }
            }
        }
        s.party.clear();
        assert!(Save::open(&s.pack()).is_none(), "nobody to walk with");
    }
}
