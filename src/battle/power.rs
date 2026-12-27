//! The sums: how strong a stat is right now, what a move costs and the harm it is likely to do.
use super::*;

impl Battle {
    /// One of ATTACK, GUARD and SPEED as it stands: with what was raised or lowered, the charm, the trait and the sky.
    pub(crate) fn stat(&self, side: usize, stat: usize) -> f32 {
        let kin = self.kin(side);
        let stage = self.sides[side].stage[stat] as f32;
        let staged = if stage >= 0.0 { 1.0 + stage * 0.35 } else { 1.0 / (1.0 - stage * 0.35) };
        let chill = if stat == SPEED && kin.status == Status::Chill { 0.5 } else { 1.0 };
        let charm = match (stat, kin.charm) {
            (ATTACK, WHETSTONE) => 1.16,
            (GUARD, OAK_BUTTON) | (SPEED, SWIFT_BELL) => 1.2,
            _ => 1.0,
        };
        let at_home =
            matches!((kin.talent(), self.sky), (Trait::SunRunner, Weather::Sun) | (Trait::WindRider, Weather::Gale));
        let runs = if stat == SPEED && at_home { 1.5 } else { 1.0 };
        kin.stat(stat) as f32 * staged * chill * charm * runs
    }

    /// The Focus a move takes.
    pub fn cost(&self, side: usize, mv: &Move) -> i32 {
        mv.cost - if mv.cost >= 2 && self.kin(side).talent() == Trait::Frugal { 1 } else { 0 }
    }

    /// How well a type does against this kin, in this battle.
    pub fn match_up(&self, kin: &Kin, ty: Ty) -> f32 {
        let usual = kin.species().takes(ty);
        if self.turned {
            1.0 / usual
        } else {
            usual
        }
    }

    /// The harm a move would do, before luck and bracing.
    pub fn estimate(&self, side: usize, mv: &Move) -> f32 {
        self.estimate_on(side, self.across(side), mv)
    }

    /// The same, to whoever is at another place.
    pub fn estimate_on(&self, side: usize, target: usize, mv: &Move) -> f32 {
        if mv.power == 0 {
            return 0.0;
        }
        let (kin, foe) = (self.kin(side), self.kin(target));
        let own_type = if kin.species().types().contains(&mv.ty) { 1.25 } else { 1.0 };
        let match_up = self.match_up(foe, mv.ty);
        let power = if mv.effect == Effect::Spend {
            mv.power * self.sides[side].focus.max(1)
        } else {
            mv.power
        };
        let mut factor = own_type * match_up * self.sky.boost(mv.ty);
        if match_up > 1.0 && kin.charm == PRISM {
            factor *= 1.2;
        }
        if own_type > 1.0 && kin.talent() == Trait::Kindled && kin.hp * 3 < kin.max_hp() {
            factor *= 1.35;
        }
        if reaction(foe.status, mv.ty).is_some() {
            factor *= 1.4;
        }
        if self.sides[target].fresh && foe.talent() == Trait::RoundShell {
            factor *= 0.5;
        }
        power as f32 * self.stat(side, ATTACK) / self.stat(target, GUARD) * (14.0 + 2.2 * kin.level as f32) / 125.0
            * factor
    }

    /// Whether a kin has the Focus for the move in this slot, and nothing forbids it.
    pub fn affordable(&self, side: usize, slot: usize) -> bool {
        self.kin(side)
            .moves
            .get(slot)
            .is_some_and(|&m| self.cost(side, &MOVES[m as usize]) <= self.sides[side].focus)
            && self.trick.is_none_or(|trick| (trick.allowed)(self, side, slot))
    }
}
