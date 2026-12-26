//! One turn: what both sides chose, in the order it happens, and what becomes of everybody at the end of it.
use super::*;

/// Goes before every ordinary move, however fast the other side is.
const FIRST: f32 = 10_000.0;

impl Battle {
    pub fn turn(&mut self, mine: Action, rng: &mut Rng) {
        if self.over.is_some() || self.need_swap {
            return;
        }
        let theirs = self.foe_choice(rng);
        (self.acts, self.used, self.took) = ([Some(mine), Some(theirs)], [None; 2], [0; 2]);
        if let Some(trick) = self.trick {
            if !(trick.before)(self, mine, rng) {
                return;
            }
        }
        self.foe_prepares(theirs);
        self.player_prepares(mine, rng);
        if self.over.is_some() {
            return;
        }
        if let Action::Brace = theirs {
            self.brace(FOE);
        }
        self.trade_moves([mine, theirs], rng);
        self.end_side(PLAYER);
        self.end_side(FOE);
        self.pass_weather();
        self.wake_the_boss();
        self.turns += 1;
        if let Some(trick) = self.trick {
            (trick.after)(self, rng);
            if self.over.is_some() {
                return;
            }
        }
        self.settle();
    }

    /// Swapping and using things come before any move.
    fn foe_prepares(&mut self, action: Action) {
        match action {
            Action::Swap(next) => {
                self.foe_swaps += 1;
                let (old, new) = (self.kin(FOE).name(), self.theirs[next].name());
                let who = self.rival();
                self.say(format!("{who} calls {old} back and sends {new}!"));
                self.enter(FOE, next);
            }
            Action::Item(item, whom) => {
                self.foe_heals += 1;
                self.theirs[whom].apply(item);
                let (who, name, hp) = (self.rival(), self.theirs[whom].name(), self.theirs[whom].hp);
                self.say(format!("{who} gives {name} some Honeyglow."));
                self.steps.push(Step::Aura(FOE, HEALING));
                self.steps.push(Step::Hp(FOE, hp));
            }
            _ => {}
        }
    }

    /// May end the battle, by leaving it or by making a friend.
    fn player_prepares(&mut self, action: Action, rng: &mut Rng) {
        match action {
            Action::Swap(next) => {
                let name = self.kin(PLAYER).name();
                self.say(format!("{name}, come back and rest."));
                self.enter(PLAYER, next);
            }
            Action::Item(lantern @ (LANTERN | BRIGHT), _) => self.offer(lantern, rng),
            Action::Item(item, whom) => {
                self.mine[whom].apply(item);
                let name = self.mine[whom].name();
                self.say(format!("You used {} on {name}.", ITEMS[item].name));
                if whom == self.sides[PLAYER].at {
                    let (hp, status) = (self.mine[whom].hp, self.mine[whom].status);
                    self.steps.push(Step::Aura(PLAYER, HEALING));
                    self.steps.push(Step::Hp(PLAYER, hp));
                    self.steps.push(Step::Mood(PLAYER, status));
                }
            }
            Action::Flee => self.flee(rng),
            Action::Brace => self.brace(PLAYER),
            Action::Move(_) => {}
        }
    }

    fn flee(&mut self, rng: &mut Rng) {
        self.flee_tries += 1;
        if !self.foe.wild() {
            self.say("There's no slipping away from this one!");
        } else if rng.pct(50 + 25 * self.flee_tries) || self.stat(PLAYER, SPEED) > self.stat(FOE, SPEED) {
            self.say("You slipped away safely.");
            self.over = Some(Outcome::Fled);
        } else {
            self.say("Couldn't get away!");
        }
    }

    pub(super) fn brace(&mut self, side: usize) {
        self.sides[side].brace = true;
        let label = self.label(side);
        self.say(format!("{label} braces and gathers Focus."));
        self.steps.push(Step::Aura(side, 0x8fb8ff));
        let more = if self.kin(side).talent() == Trait::Patient { 2 } else { 1 };
        self.set_focus(side, self.sides[side].focus + more);
    }

    /// The faster side moves first; a coin decides between equals.
    fn trade_moves(&mut self, actions: [Action; 2], rng: &mut Rng) {
        let [mine, theirs] = [PLAYER, FOE].map(|side| self.haste(side, actions[side]));
        let first = if mine == theirs { rng.below(2) as usize } else { (theirs > mine) as usize };
        for side in [first, 1 - first] {
            if let Action::Move(slot) = actions[side] {
                if self.kin(PLAYER).alive() && self.kin(FOE).alive() {
                    self.use_move(side, slot, rng);
                }
            }
        }
    }

    fn haste(&self, side: usize, action: Action) -> f32 {
        let Action::Move(slot) = action else { return -1.0 };
        let darts = self.kin(side).moves.get(slot).is_some_and(|&m| MOVES[m as usize].effect == Effect::First);
        self.stat(side, SPEED)
            + if darts { FIRST } else { 0.0 }
            + self.trick.map_or(0.0, |trick| (trick.speed)(self, side))
    }

    /// What a status, a trait or a charm does at the end of each turn, and one more Focus.
    fn end_side(&mut self, side: usize) {
        self.sides[side].brace = false;
        if !self.kin(side).alive() {
            return;
        }
        let label = self.label(side);
        if self.kin(1 - side).alive() {
            let (hp, max) = (self.kin(side).hp, self.kin(side).max_hp());
            if self.kin(side).status == Status::Scorch {
                self.say(format!("{label} smarts from the scorch."));
                self.hurt(side, (max / 14).max(1));
                if !self.kin(side).alive() {
                    return;
                }
            }
            if hp < max && self.kin(side).talent() == Trait::DewDrinker && self.sky == Weather::Rain {
                self.mend(side, (max / 12).max(1));
                self.say(format!("{label} drinks in the rain."));
            }
            if self.kin(side).hp < max && self.kin(side).charm == WARM_STONE {
                self.mend(side, (max / 18).max(1));
                self.say(format!("{label}'s Warm Stone glows."));
            }
        }
        self.set_focus(side, self.sides[side].focus + 1);
    }

    fn pass_weather(&mut self) {
        if self.sky_left > 0 {
            self.sky_left -= 1;
            if self.sky_left == 0 {
                self.sky = self.home_sky;
                self.steps.push(Step::Sky(self.sky));
                self.say("The weather settles.");
            }
        }
    }

    /// Umbrahart changes once, at half health.
    fn wake_the_boss(&mut self) {
        let boss = self.kin(FOE);
        if self.foe != Foe::Boss || self.phase != 0 || !boss.alive() || boss.hp * 2 >= boss.max_hp() {
            return;
        }
        self.phase = 1;
        self.say("Umbrahart's antlers flare cold blue. The Hush pours in from every corner!");
        self.kin_mut(FOE).status = Status::Fine;
        self.steps.push(Step::Mood(FOE, Status::Fine));
        self.steps.push(Step::Aura(FOE, 0x7fe8ff));
        self.sides[FOE].stage = [1, 0, 0];
        self.set_focus(FOE, 3);
        self.call_sky(Weather::Fog, false);
    }

    /// Resolve anyone who guttered out this turn.
    pub(super) fn settle(&mut self) {
        if !self.kin(FOE).alive() {
            let label = self.label(FOE);
            self.steps.push(Step::Faint(FOE));
            self.say(if self.foe == Foe::Boss {
                "The fog tears open, and light pours in!".into()
            } else {
                format!("{label} guttered out.")
            });
            self.award();
        }
        let mine_down = !self.kin(PLAYER).alive();
        if mine_down {
            let label = self.label(PLAYER);
            self.steps.push(Step::Faint(PLAYER));
            self.say(format!("{label} guttered out!"));
        }
        if !self.kin(FOE).alive() {
            let Some(next) = self.theirs.iter().position(|k| k.alive()) else {
                self.over = Some(Outcome::Won);
                return;
            };
            if let Foe::Keeper(_) = self.foe {
                self.say(format!("{} calls on {}!", self.rival(), self.theirs[next].name()));
            }
            self.enter(FOE, next);
        }
        if mine_down {
            if self.mine.iter().any(|k| k.alive()) {
                self.need_swap = true;
            } else {
                self.over = Some(Outcome::Lost);
            }
        }
    }

    /// The player's next kin, after one guttered out.
    pub fn send_in(&mut self, whom: usize) {
        self.need_swap = false;
        self.enter(PLAYER, whom);
    }
}
