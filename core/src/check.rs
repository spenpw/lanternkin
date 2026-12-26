//! One number for everything that happens in a battle, so that two machines can be shown to play it the same way.
#[cfg(target_arch = "ez80")]
use crate::int::i32;
use crate::battle::*;
use crate::data::*;
use crate::edition::LITE;
use alloc::vec::Vec;

/// How many bouts there are to compare, and what they come to.
pub const BOUTS: [u32; 6] = [4133518281, 2265279695, 3948572311, 1239430715, 770591906, 502153132];

struct Sum(u32);
impl Sum {
    fn add(&mut self, bytes: &[u8]) { for b in bytes { self.0 = (self.0 ^ *b as u32).wrapping_mul(0x0100_0193); } }
    fn num(&mut self, n: i32) { self.add(&(n as core::primitive::i32).to_le_bytes()); }
}

/// Plays a whole battle from a seed: wild for even ones, against a keeper for odd.
pub fn bout(seed: u32) -> u32 {
    let mut r = Rng(seed as u64 * 2654435761 + 99);
    let mut team = |n: usize, lvl: u8| -> Vec<Kin> { (0..n).map(|_| { let sp = r.below(N_COMMON as u32) as u16; Kin::wild(sp, lvl, &mut r) }).collect() };
    let mine = team(3, 24);
    let (foe, theirs) = if seed % 2 == 0 { (Foe::Wild, team(1, 22)) } else { (Foe::Keeper(8), team(2, 22)) };
    let mut b = Battle::new(&LITE, foe, mine, theirs);
    let mut sum = Sum(0x811c_9dc5);
    for _ in 0..60 {
        for s in core::mem::take(&mut b.steps) {
            match s {
                Step::Say(t) => sum.add(t.as_bytes()),
                Step::Hp(s, n) | Step::Focus(s, n) => { sum.num(s as i32); sum.num(n); }
                Step::Level(l) => sum.num(l as i32),
                Step::Xp(f) => sum.add(&f.to_bits().to_le_bytes()),
                _ => sum.num(-1),
            }
        }
        if b.over.is_some() { break; }
        if b.need_swap { let i = b.mine.iter().position(|k| k.alive()).unwrap_or(0); b.send_in(i); continue; }
        let can: Vec<usize> = (0..b.kin(0).moves.len()).filter(|&i| b.affordable(0, i)).collect();
        let act = match r.below(8) {
            0 => Action::Brace,
            1 => Action::Item(HONEY, b.side[0].at),
            2 if foe == Foe::Wild => Action::Item(LANTERN, 0),
            _ if can.is_empty() => Action::Brace,
            n => Action::Move(can[n as usize % can.len()]),
        };
        b.turn(act, &mut r);
    }
    for k in &b.mine { sum.num(k.hp); sum.num(k.xp); sum.num(k.lvl as i32); }
    sum.0
}

#[cfg(test)]
mod tests {
    #[test]
    fn bouts_come_out_as_ever() {
        let now: Vec<u32> = (0..super::BOUTS.len() as u32).map(super::bout).collect();
        assert_eq!(now, super::BOUTS, "if the rules changed on purpose, put the new numbers in BOUTS");
    }
}
