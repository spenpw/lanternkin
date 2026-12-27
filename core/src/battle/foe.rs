//! What the other side does with its turn. The more skill, the more often it picks what looks best.
use super::*;

impl Battle {
    /// What whoever is at this place does next, and whom they aim at. An ally of the player's chooses like this too.
    pub(super) fn foe_choice(&self, place: usize, rng: &mut Rng) -> (Action, usize) {
        let foes = self.foes_of(place);
        let any = self.across(place);
        let skill = match self.beside {
            Some(ally) if place == PLAYER_TOO => ally.skill,
            _ => self.foe_skill(),
        };
        if let Some(action) = self.trick.and_then(|trick| (trick.choose)(self, rng)) {
            return (action, any);
        }
        if place % 2 == FOE {
            if let Some(action) = self.foe_honey(place, skill, rng).or_else(|| self.foe_swap(skill, rng)) {
                return (action, any);
            }
        }
        let slots: Vec<usize> = (0..self.kin(place).moves.len()).filter(|&slot| self.affordable(place, slot)).collect();
        if slots.is_empty() {
            return (Action::Brace, any);
        }
        if !rng.pct(skill) {
            let slot = slots[rng.below(slots.len() as u32) as usize];
            let aim = if foes.len() > 1 { foes[rng.below(foes.len() as u32) as usize] } else { any };
            return (Action::Move(slot), aim);
        }
        let mut best = (f32::MIN, Action::Brace, any);
        for slot in slots {
            let mv = &MOVES[self.kin(place).moves[slot] as usize];
            if self.pair && mv.sweeps() {
                let all = foes.iter().map(|&foe| self.worth(place, foe, slot)).sum::<f32>();
                let value = all * Self::spread(foes.len()) + rng.below(5) as f32;
                if value > best.0 {
                    best = (value, Action::Move(slot), any);
                }
                continue;
            }
            let aims = if self.pair && mv.aimed() { foes.clone() } else { vec![any] };
            for aim in aims {
                let value = self.worth(place, aim, slot) + rng.below(5) as f32;
                if value > best.0 {
                    best = (value, Action::Move(slot), aim);
                }
            }
        }
        (best.1, best.2)
    }

    /// How often, in per cent, it thinks before it acts.
    fn foe_skill(&self) -> u32 {
        let skill = match self.foe {
            Foe::Wild => 10,
            Foe::Keeper(who) => (self.edition.keeper)(who).map_or(50, |k| k.skill),
            Foe::Boss => 85,
            Foe::Rare(_) => 70,
            Foe::Window(_) => 45,
            Foe::Trial(round) => (45 + round * 3).min(95),
        };
        (skill as i32 + if self.foe.wild() { 0 } else { self.edge }).clamp(5, 98) as u32
    }

    /// Once in a battle, somebody good keeps a kin going that is nearly out.
    fn foe_honey(&self, place: usize, skill: u32, rng: &mut Rng) -> Option<Action> {
        let kin = self.kin(place);
        let would = skill >= 75 && !self.foe.wild() && self.foe != Foe::Boss && self.foe_heals == 0;
        let needed = kin.hp * 10 < kin.max_hp() * 3;
        (would && needed && rng.pct(70)).then(|| Action::Item(HONEY, self.sides[place].at))
    }

    /// Pull a badly matched kin out if a friend would do better. Pairs stay together.
    fn foe_swap(&self, skill: u32, rng: &mut Rng) -> Option<Action> {
        if self.pair || skill < 60 || self.foe_swaps >= 2 || self.foe.wild() {
            return None;
        }
        let you = self.kin(PLAYER);
        let match_up = |kin: &Kin| {
            let gives = kin.species().types().iter().map(|t| self.match_up(you, *t)).fold(0.0, f32::max);
            let takes = you.species().types().iter().map(|t| self.match_up(kin, *t)).fold(0.0, f32::max);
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
    fn worth(&self, place: usize, target: usize, slot: usize) -> f32 {
        let (kin, you) = (self.kin(place), self.kin(target));
        let mv = &MOVES[kin.moves[slot] as usize];
        let hp = you.hp as f32;
        let harm = self.estimate_on(place, target, mv).min(hp);
        let mut value = harm * mv.accuracy as f32 / 100.0 - self.cost(place, mv) as f32 * 0.4;
        if harm >= hp {
            value += 40.0;
        }
        let early = kin.hp * 3 > kin.max_hp() * 2;
        let more = match mv.effect {
            Effect::Mend(part) if kin.hp * 2 < kin.max_hp() => (kin.max_hp() * part / 100) as f32,
            Effect::Inflict(_, chance) if you.status == Status::Fine => chance as f32 * 0.12,
            Effect::Raise(stat, by) if early && self.sides[place].stage[stat] < 2 => 7.0 * by as f32,
            Effect::Lower(stat, by) if self.sides[target].stage[stat] > -2 => 4.0 * by as f32,
            Effect::Gather(_) if self.sides[place].focus < 2 => 11.0,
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
            Effect::Cleanse if kin.status != Status::Fine || self.sides[place].stage.iter().any(|s| *s < 0) => 12.0,
            _ if mv.power == 0 => -20.0,
            _ => 0.0,
        };
        value + more
    }
}
