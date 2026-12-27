//! The glow (experience) a beaten foe leaves, who gets how much of it, and growing by it.
use super::*;

/// Glow slows down for a kin ahead of its foe and speeds up for one behind, 15 per cent a level. That way keepers met
/// late or in any number don't carry a party past the story. Wild kin never fall below `WILD_LEAST`: they are always
/// some levels behind the next Warden, and training on them has to stay worth the walk.
pub fn glow_pct(foe_level: i32, own_level: i32, wild: bool) -> i32 {
    (100 + 15 * (foe_level - own_level)).clamp(if wild { WILD_LEAST } else { 10 }, 130)
}

const WILD_LEAST: i32 = 70;

impl Battle {
    /// Shares out what the foe that just fell at this place is worth, and tells about it.
    pub(super) fn award(&mut self, place: usize) {
        if self.for_show {
            return;
        }
        let fallen = self.kin(place).kind;
        self.downed.push(fallen);
        let shares = self.shares(self.sides[place].at);
        let mut told = None;
        for &(i, gain) in &shares {
            let out = self.where_is(i);
            if out.is_some() {
                let name = self.mine[i].name();
                self.say(format!("{name} gained {gain} glow."));
            } else if told != Some(gain) {
                told = Some(gain);
                let equals = shares.iter().filter(|share| self.where_is(share.0).is_none() && share.1 == gain);
                let names: Vec<&str> = equals.map(|share| self.mine[share.0].name()).collect();
                self.say(match names.split_last() {
                    Some((last, rest)) if !rest.is_empty() => {
                        format!("{} and {last} gained {gain} glow each.", rest.join(", "))
                    }
                    _ => format!("{} gained {gain} glow.", names[0]),
                });
            }
            self.mine[i].xp += gain;
            while self.mine[i].level < self.edition.top_level && self.mine[i].xp >= self.mine[i].xp_need() {
                self.level_up(i);
            }
            if let Some(place) = out {
                let part = self.mine[i].xp as f32 / self.mine[i].xp_need() as f32;
                self.steps.push(Step::Xp(place, part));
            }
        }
    }

    /// Who gets how much glow. The kin on the field go first, then everyone else, with equal shares told together.
    fn shares(&self, foe: usize) -> Vec<(usize, i32)> {
        let foe_level = self.theirs[foe].level as i32;
        let worth = if self.foe.wild() { 10 } else { 15 };
        let full = (10 + 6 * foe_level) * worth / 10;
        let share = |i: usize| {
            let kin = &self.mine[i];
            let gain = if self.fought[foe][i] { full } else { full / 2 };
            let gain = (gain * glow_pct(foe_level, kin.level as i32, self.foe.wild()) / 100).max(1);
            (i, if kin.charm == LOCKET { gain * 3 / 2 } else { gain })
        };
        let grows = |i: &usize| self.mine[*i].alive() && self.mine[*i].level < self.edition.top_level;
        let mut shares: Vec<_> = (0..self.own).filter(grows).map(share).collect();
        shares.sort_by_key(|&(i, gain)| (self.where_is(i).is_none(), -gain));
        shares
    }

    /// The place where this kin of the player's is out, if it is.
    fn where_is(&self, i: usize) -> Option<usize> {
        [PLAYER, PLAYER_TOO].into_iter().find(|&place| self.sides[place].out && self.sides[place].at == i)
    }

    fn level_up(&mut self, i: usize) {
        self.grew[i] = true;
        let kin = &mut self.mine[i];
        let (name, old_max, known) = (kin.name(), kin.max_hp(), kin.known());
        kin.xp -= kin.xp_need();
        kin.level += 1;
        kin.hp += kin.max_hp() - old_max;
        let (level, hp) = (kin.level, kin.hp);
        let mut messages = vec![format!("{name} grew to level {level}!")];
        for id in kin.known().into_iter().filter(|id| !known.contains(id)) {
            let learned = MOVES[id as usize].name;
            if kin.moves.len() < 4 {
                kin.moves.push(id);
                messages.push(format!("{name} learned {learned}!"));
            } else {
                messages.push(format!("{name} learned {learned}! Swap it in from the Kin menu."));
            }
        }
        if let Some(place) = self.where_is(i) {
            self.steps.push(Step::Xp(place, 1.0));
            self.steps.push(Step::Level(place, level));
            self.steps.push(Step::Hp(place, hp));
        }
        for message in messages {
            self.say(message);
        }
    }
}
