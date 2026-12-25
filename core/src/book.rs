//! Kin and keepers as one block of bytes. The calculator keeps it in its archive and reads each record where it lies, so
//! names and notes take no memory and only those in play are ever unpacked. Everyone else uses the tables in data.rs.
use crate::data::*;
use alloc::{boxed::Box, vec::Vec};

const MARK: &[u8; 4] = b"LKB1";

pub struct Reader { b: &'static [u8], at: usize }
impl Reader {
    fn u8(&mut self) -> u8 { self.at += 1; self.b[self.at - 1] }
    fn u16(&mut self) -> u16 { u16::from_le_bytes([self.u8(), self.u8()]) }
    fn u32(&mut self) -> u32 { self.u16() as u32 | (self.u16() as u32) << 16 }
    fn text(&mut self) -> &'static str {
        let n = self.u16() as usize;
        self.at += n;
        core::str::from_utf8(&self.b[self.at - n..self.at]).unwrap_or("?")
    }
    fn maybe(&mut self) -> Option<u16> { match self.u16() { u16::MAX => None, n => Some(n) } }
}
fn u16(o: &mut Vec<u8>, n: usize) { assert!(n <= 0xffff); o.extend((n as u16).to_le_bytes()); }
fn u32(o: &mut Vec<u8>, n: u32) { o.extend(n.to_le_bytes()); }
fn text(o: &mut Vec<u8>, s: &str) { u16(o, s.len()); o.extend(s.as_bytes()); }
fn maybe(o: &mut Vec<u8>, n: Option<usize>) { assert!(n != Some(0xffff)); u16(o, n.unwrap_or(0xffff)); }

/// Something the book has a table of. `write` names every field, so that a new one can't be forgotten.
pub trait Entry: Sized + 'static {
    const TABLE: usize;
    fn write(&self, o: &mut Vec<u8>);
    fn read(r: &mut Reader) -> Self;
}
impl Entry for Species {
    const TABLE: usize = 0;
    fn write(&self, o: &mut Vec<u8>) {
        let Species { name, ty, ty2, traits, base, evo, alt, from, learn, catch, note } = self;
        text(o, name);
        o.extend([*ty as u8, ty2.map_or(255, |t| t as u8), traits[0] as u8, traits[1] as u8]);
        for b in base { u16(o, *b as usize); }
        maybe(o, evo.map(|e| e.1 as usize));
        o.push(evo.map_or(0, |e| e.0));
        o.push(alt.len() as u8);
        for (item, to) in alt { o.push(*item as u8); u16(o, *to as usize); }
        maybe(o, from.map(|f| f as usize));
        o.push(learn.len() as u8);
        for (l, m) in learn { o.extend([*l, *m]); }
        o.push(*catch as u8);
        text(o, note);
    }
    fn read(r: &mut Reader) -> Self {
        let name = r.text();
        let ty = Ty::ALL[r.u8() as usize];
        let ty2 = Ty::ALL.get(r.u8() as usize).copied();
        let traits = [Trait::ALL[r.u8() as usize], Trait::ALL[r.u8() as usize]];
        let base = core::array::from_fn(|_| r.u16() as i32);
        let (to, at) = (r.maybe(), r.u8());
        let alt = (0..r.u8()).map(|_| (r.u8() as usize, r.u16())).collect();
        let from = r.maybe();
        let learn = (0..r.u8()).map(|_| (r.u8(), r.u8())).collect();
        Species { name, ty, ty2, traits, base, evo: to.map(|t| (at, t)), alt, from, learn, catch: r.u8() as u32, note: r.text() }
    }
}
impl Entry for Keeper {
    const TABLE: usize = 1;
    fn write(&self, o: &mut Vec<u8>) {
        let Keeper { name, look, intro, beaten, after, pay, skill, team, beacon } = self;
        for s in [name, intro, beaten, after] { text(o, s); }
        for c in look { u32(o, *c); }
        u16(o, *pay as usize);
        o.push(*skill as u8);
        maybe(o, *beacon);
        o.push(team.len() as u8);
        for (sp, l) in *team { u16(o, *sp as usize); o.push(*l); }
    }
    fn read(r: &mut Reader) -> Self {
        let [name, intro, beaten, after] = core::array::from_fn(|_| r.text());
        let look = core::array::from_fn(|_| r.u32());
        let (pay, skill, beacon) = (r.u16() as i32, r.u8() as u32, r.maybe().map(|b| b as usize));
        let team: Vec<(u16, u8)> = (0..r.u8()).map(|_| (r.u16(), r.u8())).collect();
        Keeper { name, look, intro, beaten, after, pay, skill, team: Box::leak(team.into_boxed_slice()), beacon }
    }
}

#[cfg(any(target_arch = "ez80", test))]
/// Where a record starts: after the mark come both tables' lengths, then every record's place, all in two bytes each.
fn find(b: &'static [u8], table: usize, i: usize) -> Option<Reader> {
    let n = |k: usize| { let at = 4 + k * 2; u16::from_le_bytes([b[at], b[at + 1]]) as usize };
    if i >= n(table) { return None; }
    let before = if table == 1 { n(0) } else { 0 };
    Some(Reader { b, at: n(2 + before + i) })
}
pub fn sound(b: &[u8]) -> bool { b.len() > 8 && b[..4] == MARK[..] }

/// Everything in the tables of this build, bound into a book.
pub fn bind() -> Vec<u8> {
    let mut all: Vec<Vec<u8>> = Vec::new();
    for s in SPECIES.iter() { let mut o = Vec::new(); s.write(&mut o); all.push(o); }
    for k in KEEPERS.iter() { let mut o = Vec::new(); k.write(&mut o); all.push(o); }
    let mut b = MARK.to_vec();
    u16(&mut b, SPECIES.len());
    u16(&mut b, KEEPERS.len());
    let mut at = b.len() + all.len() * 2;
    for r in &all { u16(&mut b, at); at += r.len(); }
    b.extend(all.into_iter().flatten());
    b
}

#[cfg(target_arch = "ez80")]
mod shelf {
    use super::*;
    use core::cell::OnceCell;
    struct Open(OnceCell<&'static [u8]>);
    // SAFETY: the calculator has one thread, and no interrupt handler of ours reads this.
    unsafe impl Sync for Open {}
    static BOOK: Open = Open(OnceCell::new());
    /// Must come before anything about a kin or keeper is asked. False if this is not a book.
    pub fn open(b: &'static [u8]) -> bool { sound(b) && BOOK.0.set(b).is_ok() }

    /// A table in the book that reads like a slice. A record is unpacked when first asked for, and then kept.
    pub struct Shelf<T: 'static, const N: usize>([OnceCell<&'static T>; N]);
    // SAFETY: as above.
    unsafe impl<T, const N: usize> Sync for Shelf<T, N> {}
    impl<T: Entry, const N: usize> Shelf<T, N> {
        pub const fn new() -> Self { Shelf([const { OnceCell::new() }; N]) }
        pub fn len(&self) -> usize { N }
        pub fn get(&'static self, i: usize) -> Option<&'static T> {
            let slot = self.0.get(i)?;
            if let Some(t) = slot.get() { return Some(t); }
            let t: &'static T = Box::leak(Box::new(T::read(&mut find(BOOK.0.get()?, T::TABLE, i)?)));
            Some(slot.get_or_init(|| t))
        }
        pub fn iter(&'static self) -> impl Iterator<Item = &'static T> { (0..N).filter_map(|i| self.get(i)) }
    }
    impl<T: Entry, const N: usize> core::ops::Index<usize> for Shelf<T, N> {
        type Output = T;
        fn index(&self, i: usize) -> &T {
            if let Some(t) = self.0[i].get() { return t; }
            // SAFETY: shelves only exist as statics.
            unsafe { &*(self as *const Self) }.get(i).expect("the book is open")
        }
    }
}
#[cfg(target_arch = "ez80")]
pub use shelf::{open, Shelf};

#[cfg(test)]
mod tests {
    use super::*;
    fn same<T: Entry>(b: &'static [u8], i: usize, t: &T) {
        let (mut now, mut back) = (Vec::new(), Vec::new());
        t.write(&mut now);
        T::read(&mut find(b, T::TABLE, i).unwrap()).write(&mut back);
        assert_eq!(now, back, "record {i} of table {}", T::TABLE);
    }
    #[test]
    fn everything_reads_back() {
        let b: &'static [u8] = Box::leak(bind().into_boxed_slice());
        assert!(sound(b) && b.len() < 65000, "{} bytes is too much for one file", b.len());
        for (i, s) in SPECIES.iter().enumerate() {
            same(b, i, s);
            let r = Species::read(&mut find(b, 0, i).unwrap());
            assert_eq!((r.name, r.ty, r.ty2, r.traits, r.base, r.evo, &r.alt, r.from, &r.learn, r.catch, r.note), (s.name, s.ty, s.ty2, s.traits, s.base, s.evo, &s.alt, s.from, &s.learn, s.catch, s.note));
        }
        for (i, k) in KEEPERS.iter().enumerate() { same(b, i, k); }
        assert!(find(b, 0, SPECIES.len()).is_none() && find(b, 1, KEEPERS.len()).is_none());
        assert!((SPECIES.len(), KEEPERS.len()) == (N_SPECIES, N_KEEPERS));
    }
}
