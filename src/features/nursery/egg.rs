//! Who gets on with whom, and what a baby takes from its parents.
use crate::data::{is_late_move, learnset, MOVES, N_COMMON, SPECIES, TEMPERS};
use crate::engine::rng::Rng;
use crate::kin::Kin;

/// Steps by the fire until there is an egg, and steps in the coat until it hatches.
pub(super) const COMES: i32 = 400;
const HATCHES: i32 = 500;
const LEVEL: u8 = 5;
/// The strongest move a baby can pick up by the fire. Those that a kin learns past level 50 are too much for it anyway.
const STRONGEST: i32 = 70;
/// There is only one of each of these, and there will never be a small one.
const LEGENDS: [u16; 6] = [24, 25, 48, 49, 250, 253];

#[derive(Clone, Debug, PartialEq)]
pub struct Egg {
    pub(super) kind: u16,
    gift: [u8; 4],
    temper: u8,
    knack: u8,
    gild: bool,
    /// A move that it wouldn't learn by growing.
    legacy: Option<u8>,
    /// Steps until it hatches.
    pub(super) left: i32,
}

/// Two kin get on if they have a type in common.
pub(super) fn get_on(a: &Kin, b: &Kin) -> bool {
    let types = |kin: &Kin| [Some(kin.species().ty), kin.species().ty2];
    let legend = |kin: &Kin| LEGENDS.contains(&kin.kind) || kin.kind as usize >= N_COMMON;
    !legend(a) && !legend(b) && types(a).iter().flatten().any(|ty| types(b).contains(&Some(*ty)))
}

/// What a species was before it ever blazed up.
fn first_form(kind: u16) -> u16 {
    let before = |kind: u16| {
        let grows = |s: &crate::data::Species| {
            s.evo.is_some_and(|(_, to)| to == kind) || s.alt.iter().any(|(_, to)| *to == kind)
        };
        SPECIES.iter().position(grows).map(|from| from as u16)
    };
    // No line is longer than three.
    (0..3).fold(kind, |kind, _| before(kind).unwrap_or(kind))
}

impl Egg {
    pub(super) fn of(a: &Kin, b: &Kin, rng: &mut Rng) -> Egg {
        let either = |rng: &mut Rng| if rng.pct(50) { a } else { b };
        let kind = first_form(either(rng).kind);
        let grown: Vec<u8> = learnset(kind as usize).into_iter().map(|(_, id)| id).collect();
        let shown: Vec<u8> = a.moves.iter().chain(&b.moves).copied().collect();
        let new: Vec<u8> = shown
            .into_iter()
            .filter(|id| !grown.contains(id) && !is_late_move(*id))
            .filter(|id| (1..=STRONGEST).contains(&MOVES[*id as usize].power))
            .collect();
        let gild = rng.below(if a.gild || b.gild { 40 } else { 200 }) == 0;
        Egg {
            kind,
            // Most gifts come from one parent or the other, and now and then one is all its own.
            gift: std::array::from_fn(|stat| {
                let own = if rng.pct(20) { rng.below(16) as u8 } else { either(rng).gift[stat] };
                if gild {
                    own.max(10)
                } else {
                    own
                }
            }),
            temper: if rng.pct(50) {
                either(rng).temper
            } else {
                rng.below(TEMPERS.len() as u32) as u8
            },
            knack: rng.below(2) as u8,
            gild,
            legacy: (!new.is_empty()).then(|| new[rng.below(new.len() as u32) as usize]),
            left: HATCHES,
        }
    }

    pub(super) fn open(self) -> Kin {
        let mut kin = Kin::new(self.kind, LEVEL);
        (kin.gift, kin.temper, kin.knack, kin.gild) = (self.gift, self.temper, self.knack, self.gild);
        kin.hp = kin.max_hp();
        if let Some(id) = self.legacy {
            // At this level there is nearly always room for a fourth. If not, it can be chosen later.
            let slot = (kin.moves.len() < 4).then_some(4);
            kin.teach(id, slot);
        }
        kin
    }

    pub(super) fn to_save(&self) -> String {
        let [a, b, c, d] = self.gift;
        let legacy = self.legacy.map_or(-1, |id| id as i32);
        format!(
            "egg {} {a} {b} {c} {d} {} {} {} {legacy} {}\n",
            self.kind, self.temper, self.knack, self.gild as i32, self.left
        )
    }

    pub(super) fn load(numbers: &[i32]) -> Option<Egg> {
        let &[kind, a, b, c, d, temper, knack, gild, legacy, left] = numbers else {
            return None;
        };
        Some(Egg {
            kind: u16::try_from(kind).ok().filter(|kind| (*kind as usize) < N_COMMON)?,
            gift: [a, b, c, d].map(|gift| gift.clamp(0, 15) as u8),
            temper: temper.clamp(0, TEMPERS.len() as i32 - 1) as u8,
            knack: knack.clamp(0, 1) as u8,
            gild: gild == 1,
            legacy: usize::try_from(legacy).ok().filter(|id| *id < MOVES.len()).map(|id| id as u8),
            left: left.clamp(0, HATCHES),
        })
    }

    /// How far along it is, from 0 to 1.
    pub(super) fn grown(&self) -> f32 {
        1.0 - self.left as f32 / HATCHES as f32
    }

    pub(super) fn feels(&self) -> &'static str {
        match self.left {
            ..60 => "It's rocking about! Any moment now.",
            60..200 => "Something is moving inside.",
            200..380 => "It's warm, and it hums when you hum.",
            _ => "It's glowing nicely. It will be a good while yet.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn babies_are_small_and_take_after_their_parents() {
        let mut rng = Rng(5);
        let (mut a, mut b) = (Kin::new(76, 30), Kin::new(73, 40));
        assert!(!get_on(&a, &b), "Lanternwing and Eclipanther have nothing in common");
        b = Kin::new(39, 30);
        assert!(get_on(&a, &b) && !get_on(&a, &Kin::new(48, 30)));
        (a.gift, b.gift) = ([15; 4], [15; 4]);
        let (mut legacies, mut bright) = (0, 0);
        for _ in 0..200 {
            let egg = Egg::of(&a, &b, &mut rng);
            assert!([74, 38].contains(&egg.kind), "{}", SPECIES[egg.kind as usize].name);
            bright += egg.gift.iter().filter(|gift| **gift == 15).count();
            let line = egg.to_save();
            let numbers: Vec<i32> = line.trim().split(' ').skip(1).map(|n| n.parse().unwrap()).collect();
            assert_eq!(Egg::load(&numbers), Some(egg.clone()));
            let kin = egg.clone().open();
            assert!(kin.level == LEVEL && kin.hp == kin.max_hp() && (1..=4).contains(&kin.moves.len()));
            if let Some(id) = egg.legacy {
                legacies += 1;
                assert!(kin.known().contains(&id) && kin.taught == [id]);
            }
        }
        assert!((640..720).contains(&bright), "{bright} of 800 gifts came from the parents");
        assert!(legacies > 100, "only {legacies} learned something by the fire");
    }

    #[test]
    fn every_kin_has_a_first_form() {
        for kind in 0..N_COMMON as u16 {
            let first = first_form(kind);
            assert_eq!(first_form(first), first, "{}", SPECIES[kind as usize].name);
        }
    }
}
