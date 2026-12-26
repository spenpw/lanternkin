//! Using a move: whether it comes off, whether it lands, the harm it does and everything else it brings about.
use super::*;

impl Battle {
    pub(super) fn use_move(&mut self, side: usize, slot: usize, rng: &mut Rng) {
        if !self.can_act(side, rng) {
            return;
        }
        let label = self.label(side);
        let Some(&id) = self.kin(side).moves.get(slot) else { return };
        let mv = &MOVES[id as usize];
        let cost = self.cost(side, mv);
        if cost > self.sides[side].focus {
            self.say(format!("{label} can't find the Focus!"));
            return;
        }
        self.used[side] = Some(id);
        self.say(format!("{label} used {}!", mv.name));
        // Worked out before it is paid for: some moves grow with the Focus there is.
        let targets = self.targets(side, mv);
        let spread = Self::spread(targets.len());
        let harms: Vec<f32> = targets.iter().map(|&foe| self.estimate_on(side, foe, mv) * spread).collect();
        if cost > 0 {
            let left = if mv.effect == Effect::Spend { 0 } else { self.sides[side].focus - cost };
            self.set_focus(side, left);
        }
        let mut first = true;
        for (&foe, harm) in targets.iter().zip(harms) {
            if mv.aimed() && !rng.pct(self.chance_to_hit(side, foe, mv) as u32) {
                self.say(if targets.len() > 1 {
                    format!("But it missed {}!", self.label(foe))
                } else {
                    "But it missed!".into()
                });
                continue;
            }
            let dealt = if mv.power > 0 { self.strike(side, foe, mv, harm, rng) } else { 0 };
            self.bring_about(side, foe, mv, dealt, rng);
            if std::mem::take(&mut first) {
                for whom in self.helped(side, mv) {
                    self.do_good(whom, mv);
                }
            }
            let dozing = self.kin(foe).alive() && self.kin(foe).status == Status::Snooze;
            if mv.power > 0 && dozing && rng.pct(50) {
                self.cure(foe);
                let label = self.label(foe);
                self.say(format!("{label} was jolted awake!"));
            }
        }
    }

    /// Someone asleep or dazed may lose the turn.
    fn can_act(&mut self, side: usize, rng: &mut Rng) -> bool {
        let label = self.label(side);
        match self.kin(side).status {
            Status::Snooze => {
                if !rng.pct(40) {
                    self.say(format!("{label} is snoozing..."));
                    return false;
                }
                self.cure(side);
                self.say(format!("{label} woke up!"));
            }
            Status::Daze if rng.pct(30) => {
                self.say(format!("{label} is too dazed to act!"));
                return false;
            }
            _ => {}
        }
        true
    }

    fn cure(&mut self, side: usize) {
        self.kin_mut(side).status = Status::Fine;
        self.steps.push(Step::Mood(side, Status::Fine));
    }

    fn chance_to_hit(&self, side: usize, foe: usize, mv: &Move) -> f32 {
        let mut chance = mv.accuracy as f32;
        if self.sky == Weather::Fog && !self.kin(side).species().types().contains(&Ty::Gloom) {
            chance *= 0.88;
        }
        if self.sky == Weather::Fog && self.kin(foe).talent() == Trait::FogBorn {
            chance *= 0.75;
        }
        chance
    }

    /// Lands the blow and tells about it. Returns the HP it took.
    fn strike(&mut self, side: usize, foe: usize, mv: &Move, harm: f32, rng: &mut Rng) -> i32 {
        let foe_label = self.label(foe);
        self.steps.push(Step::Strike(side, foe, mv.ty));
        let luck = if self.kin(side).talent() == Trait::Lucky { 14 } else { 0 }
            + if self.kin(side).charm == CLOVER { 9 } else { 0 };
        let brilliant = rng.pct(6 + luck);
        let mut harm = harm * (0.9 + rng.below(21) as f32 / 100.0);
        if brilliant {
            harm *= 1.5;
        }
        if self.sides[foe].brace {
            harm *= 0.5;
        }
        let hp = self.kin(foe).hp;
        let mut dealt = (harm.round() as i32).max(1).min(hp);
        let holds_on = dealt >= hp && hp == self.kin(foe).max_hp() && hp > 1 && self.kin(foe).charm == LAST_WICK;
        if holds_on {
            dealt = hp - 1;
        }
        let softened = self.sides[foe].fresh && self.kin(foe).talent() == Trait::RoundShell;
        self.sides[foe].fresh = false;
        self.hurt(foe, dealt);
        self.took[foe] += dealt;
        if brilliant {
            self.say("A brilliant hit!");
        }
        if softened {
            self.say(format!("{foe_label}'s Round Shell softened the blow."));
        }
        if holds_on {
            self.say(format!("{foe_label} holds on by its Last Wick!"));
        }
        let match_up = self.kin(foe).species().takes(mv.ty);
        if match_up > 1.0 {
            self.say("It burns bright! Strong match-up.");
        }
        if match_up < 1.0 {
            self.say("It barely flickers. Weak match-up.");
        }
        if let Some(message) = reaction(self.kin(foe).status, mv.ty) {
            self.say(message);
            self.cure(foe);
        }
        self.touch(side, foe, rng);
        dealt
    }

    /// What touching one another does: a hot hide scorches, a spiny one pricks.
    fn touch(&mut self, side: usize, foe: usize, rng: &mut Rng) {
        if self.kin(foe).alive()
            && self.kin(side).talent() == Trait::HotTouch
            && self.kin(foe).status == Status::Fine
            && rng.pct(14)
        {
            self.afflict_by(foe, Status::Scorch, Some(side));
        }
        let part = if self.kin(foe).talent() == Trait::Spiny {
            14
        } else if self.kin(foe).charm == THORN_BAND {
            11
        } else {
            return;
        };
        let prick = (self.kin(side).max_hp() / part).min(self.kin(side).hp - 1);
        if prick > 0 {
            self.hurt(side, prick);
            let label = self.label(side);
            self.say(format!("{label} was pricked!"));
        }
    }

    /// What a move does to its target besides harm, and what the harm brings its user.
    fn bring_about(&mut self, side: usize, foe: usize, mv: &Move, dealt: i32, rng: &mut Rng) {
        match mv.effect {
            Effect::Inflict(status, chance) if self.kin(foe).alive() => {
                let done = rng.pct(chance) && self.afflict_by(foe, status, Some(side));
                if !done && mv.power == 0 {
                    self.say("But nothing came of it.");
                }
            }
            Effect::Recoil if dealt > 0 => {
                let harm = (dealt / 4).max(1).min(self.kin(side).hp - 1);
                if harm > 0 {
                    self.hurt(side, harm);
                    let label = self.label(side);
                    self.say(format!("{label} is hurt by its own charge."));
                }
            }
            Effect::Lower(stat, by) => {
                if self.kin(foe).alive() && self.kin(foe).talent() == Trait::Unshaken {
                    let label = self.label(foe);
                    self.say(format!("{label} is Unshaken."));
                } else {
                    self.shift(foe, stat, -by);
                }
            }
            Effect::Drain => self.mend(side, dealt / 2),
            Effect::Siphon if self.sides[foe].focus > 0 => {
                self.set_focus(foe, self.sides[foe].focus - 1);
                self.set_focus(side, self.sides[side].focus + 1);
            }
            _ => {}
        }
    }

    /// What a move does for its user, or for a partner it is shared with. Once, however many it lands on.
    fn do_good(&mut self, side: usize, mv: &Move) {
        let label = self.label(side);
        match mv.effect {
            Effect::Sky(sky) => {
                if self.sky == sky && self.sky_left != 1 {
                    self.say("The weather is already so.");
                } else {
                    let long = self.kin(side).charm == VANE;
                    self.call_sky(sky, long);
                }
            }
            Effect::Cleanse => {
                self.kin_mut(side).status = Status::Fine;
                for stage in &mut self.sides[side].stage {
                    *stage = (*stage).max(0);
                }
                self.steps.push(Step::Aura(side, 0xfff0b0));
                self.steps.push(Step::Mood(side, Status::Fine));
                self.say(format!("{label} feels clear again."));
            }
            Effect::Raise(stat, by) => self.shift(side, stat, by),
            Effect::Mend(part) => {
                self.mend(side, self.kin(side).max_hp() * part / 100);
                self.say(format!("{label} feels better."));
            }
            Effect::Gather(more) => {
                self.steps.push(Step::Aura(side, 0xffc14d));
                self.set_focus(side, self.sides[side].focus + more);
            }
            _ => {}
        }
    }

    /// Moves one of the three stats up or down, within three steps of where it began.
    fn shift(&mut self, side: usize, stat: usize, by: i32) {
        if !self.kin(side).alive() {
            return;
        }
        let (label, up) = (self.label(side), by > 0);
        let old = self.sides[side].stage[stat];
        let new = (old + by).clamp(-3, 3);
        self.sides[side].stage[stat] = new;
        if new == old {
            self.say(format!("{label}'s {} won't budge.", STAT[stat]));
        } else {
            self.steps.push(Step::Aura(side, if up { 0xffc14d } else { 0x6a5fb0 }));
            self.say(format!("{label}'s {} {}!", STAT[stat], if up { "rose" } else { "fell" }));
        }
    }

    /// Try to give `side` a status. `bounce` stops two Mirror Hides trading it forever.
    pub(crate) fn afflict(&mut self, side: usize, status: Status, bounce: bool) -> bool {
        self.afflict_by(side, status, bounce.then_some(1 - side % 2))
    }

    /// The same, with whoever a Mirror Hide would send it back to.
    fn afflict_by(&mut self, side: usize, status: Status, from: Option<usize>) -> bool {
        let label = self.label(side);
        if !self.kin(side).alive() || self.kin(side).status != Status::Fine {
            return false;
        }
        if self.kin(side).talent() == Trait::Steadfast {
            self.say(format!("{label} is Steadfast. It shrugs that off."));
            return true;
        }
        if self.sides[side].ribbon {
            self.sides[side].ribbon = false;
            self.say(format!("{label}'s Clear Ribbon keeps it safe!"));
            return true;
        }
        self.kin_mut(side).status = status;
        self.steps.push(Step::Mood(side, status));
        self.say(match status {
            Status::Scorch => format!("{label} was scorched!"),
            Status::Chill => format!("{label} is chilled and slow!"),
            Status::Snooze => format!("{label} nodded off!"),
            _ => format!("{label} is dazed!"),
        });
        let from = from.filter(|&from| self.kin(from).status == Status::Fine);
        if let Some(from) = from.filter(|_| self.kin(side).talent() == Trait::MirrorHide) {
            self.say(format!("{label}'s Mirror Hide flashes!"));
            self.afflict_by(from, status, None);
        }
        true
    }
}
