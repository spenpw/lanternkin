//! What the other side does with its turn. The more skill, the more often it picks what looks best.
use super::*;

impl Battle {
    pub(super) fn foe_choice(&self, rng: &mut Rng) -> Action {
        let skill = self.foe_skill();
        if let Some(action) = self.trick.and_then(|trick| (trick.choose)(self, rng)) {
            return action;
        }
        if let Some(action) = self.foe_honey(skill, rng).or_else(|| self.foe_swap(skill, rng)) {
            return action;
        }
        let slots: Vec<usize> = (0..self.kin(FOE).moves.len()).filter(|&slot| self.affordable(FOE, slot)).collect();
        if slots.is_empty() {
            return Action::Brace;
        }
        if !rng.pct(skill) {
            return Action::Move(slots[rng.below(slots.len() as u32) as usize]);
        }
        let mut best = (f32::MIN, Action::Brace);
        for slot in slots {
            let value = self.worth(slot) + rng.below(5) as f32;
            if value > best.0 {
                best = (value, Action::Move(slot));
            }
        }
        best.1
    }

    /// How often, in per cent, it thinks before it acts.
    fn foe_skill(&self) -> u32 {
        let skill = match self.foe {
            Foe::Wild => 10,
            Foe::Keeper(who) => keeper(who).map_or(50, |k| k.skill),
            Foe::Boss => 85,
            Foe::Rare(_) => 70,
            Foe::Trial(round) => (45 + round * 3).min(95),
        };
        (skill as i32 + if self.foe.wild() { 0 } else { self.edge }).clamp(5, 98) as u32
    }

    /// Once in a battle, somebody good keeps a kin going that is nearly out.
    fn foe_honey(&self, skill: u32, rng: &mut Rng) -> Option<Action> {
        let kin = self.kin(FOE);
        let would = skill >= 75 && !self.foe.wild() && self.foe != Foe::Boss && self.foe_heals == 0;
        let needed = kin.hp * 10 < kin.max_hp() * 3;
        (would && needed && rng.pct(70)).then(|| Action::Item(HONEY, self.sides[FOE].at))
    }

    /// Pull a badly matched kin out if a friend would do better.
    fn foe_swap(&self, skill: u32, rng: &mut Rng) -> Option<Action> {
        if skill < 60 || self.foe_swaps >= 2 || self.foe.wild() {
            return None;
        }
        let you = self.kin(PLAYER).species();
        let match_up = |kin: &Kin| {
            let gives = kin.species().types().iter().map(|t| you.takes(*t)).fold(0.0, f32::max);
            let takes = you.types().iter().map(|t| kin.species().takes(*t)).fold(0.0, f32::max);
            gives - takes
        };
        let now = match_up(self.kin(FOE));
        let (_, friend) = (0..self.theirs.len())
            .filter(|&i| i != self.sides[FOE].at && self.theirs[i].alive())
            .map(|i| (match_up(&self.theirs[i]), i))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|friend| now < -0.3 && friend.0 > now + 0.6)?;
        rng.pct(55).then_some(Action::Swap(friend))
    }

    /// How good a move looks to the foe: the harm it does, what it costs, and what else it brings.
    fn worth(&self, slot: usize) -> f32 {
        let (kin, you) = (self.kin(FOE), self.kin(PLAYER));
        let mv = &MOVES[kin.moves[slot] as usize];
        let hp = you.hp as f32;
        let harm = self.estimate(FOE, mv).min(hp);
        let mut value = harm * mv.accuracy as f32 / 100.0 - self.cost(FOE, mv) as f32 * 0.4;
        if harm >= hp {
            value += 40.0;
        }
        let early = kin.hp * 3 > kin.max_hp() * 2;
        let more = match mv.effect {
            Effect::Mend(part) if kin.hp * 2 < kin.max_hp() => (kin.max_hp() * part / 100) as f32,
            Effect::Inflict(_, chance) if you.status == Status::Fine => chance as f32 * 0.12,
            Effect::Raise(stat, by) if early && self.sides[FOE].stage[stat] < 2 => 7.0 * by as f32,
            Effect::Lower(stat, by) if self.sides[PLAYER].stage[stat] > -2 => 4.0 * by as f32,
            Effect::Gather(_) if self.sides[FOE].focus < 2 => 11.0,
            Effect::Siphon => 2.0,
            Effect::Drain => harm * 0.4,
            Effect::Recoil => -harm * 0.25,
            Effect::Sky(sky) if sky != self.sky && early => {
                if kin.species().types().iter().any(|t| sky.boost(*t) > 1.0) {
                    12.0
                } else {
                    -10.0
                }
            }
            Effect::Cleanse if kin.status != Status::Fine || self.sides[FOE].stage.iter().any(|s| *s < 0) => 12.0,
            _ if mv.power == 0 => -20.0,
            _ => 0.0,
        };
        value + more
    }
}
