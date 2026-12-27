//! One turn: what both sides chose, in the order it happens, and what becomes of everybody at the end of it.
use super::*;

/// Goes before every ordinary move, however fast the other side is.
const FIRST: f32 = 10_000.0;

impl Battle {
    pub fn turn(&mut self, mine: Action, rng: &mut Rng) {
        self.turn_pair([Some(mine), None], rng);
    }

    /// The same with something for each of the player's two places. None where there is nobody to give orders to.
    pub fn turn_pair(&mut self, mine: [Option<Action>; 2], rng: &mut Rng) {
        if self.over.is_some() || self.need_swap {
            return;
        }
        (self.acts, self.used, self.took) = ([mine[0], None, mine[1], None], [None; PLACES], [0; PLACES]);
        for place in [FOE, FOE_TOO, PLAYER_TOO] {
            let own = place == PLAYER_TOO && self.beside.is_none();
            if !own && self.standing(place) {
                let (action, aim) = self.foe_choice(place, rng);
                (self.acts[place], self.aim[place]) = (Some(action), aim);
            }
        }
        if let (Some(trick), Some(mine)) = (self.trick, mine[0]) {
            if !(trick.before)(self, mine, rng) {
                return;
            }
        }
        let acts = self.acts;
        for place in [FOE, FOE_TOO, PLAYER, PLAYER_TOO] {
            let Some(action) = acts[place] else { continue };
            if place % 2 == FOE {
                self.foe_prepares(place, action);
            } else {
                self.player_prepares(place, action, rng);
            }
        }
        if self.over.is_some() {
            return;
        }
        for place in [FOE, FOE_TOO] {
            if let Some(Action::Brace) = acts[place] {
                self.brace(place);
            }
        }
        self.trade_moves(acts, rng);
        for place in 0..PLACES {
            self.end_side(place);
        }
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
    fn foe_prepares(&mut self, place: usize, action: Action) {
        match action {
            Action::Swap(next) => {
                self.foe_swaps += 1;
                let (old, new) = (self.kin(place).name(), self.theirs[next].name());
                let who = self.rival();
                self.say(format!("{who} calls {old} back and sends {new}!"));
                self.enter(place, next);
            }
            Action::Item(item, whom) => {
                self.foe_heals += 1;
                self.theirs[whom].apply(item);
                let (who, name, hp) = (self.rival(), self.theirs[whom].name(), self.theirs[whom].hp);
                self.say(format!("{who} gives {name} some Honeyglow."));
                self.steps.push(Step::Aura(place, HEALING));
                self.steps.push(Step::Hp(place, hp));
            }
            _ => {}
        }
    }

    /// May end the battle, by leaving it or by making a friend.
    fn player_prepares(&mut self, place: usize, action: Action, rng: &mut Rng) {
        match action {
            Action::Swap(next) => {
                let name = self.kin(place).name();
                self.say(format!("{name}, come back and rest."));
                self.enter(place, next);
            }
            Action::Item(lantern @ (LANTERN | BRIGHT), _) => self.offer(lantern, rng),
            Action::Item(item, whom) => {
                self.mine[whom].apply(item);
                let name = self.mine[whom].name();
                self.say(format!("You used {} on {name}.", ITEMS[item].name));
                let out = |place: &usize| self.sides[*place].out && self.sides[*place].at == whom;
                if let Some(place) = [PLAYER, PLAYER_TOO].into_iter().find(out) {
                    let (hp, status) = (self.mine[whom].hp, self.mine[whom].status);
                    self.steps.push(Step::Aura(place, HEALING));
                    self.steps.push(Step::Hp(place, hp));
                    self.steps.push(Step::Mood(place, status));
                }
            }
            Action::Flee => self.flee(rng),
            Action::Brace => self.brace(place),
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

    /// A kin has just guttered out, and the player may run from this foe rather than send in the next. Once for each.
    pub fn may_run(&self) -> bool {
        self.need_swap && self.over.is_none() && self.foe.wild() && !self.stumbled
    }

    /// Runs, or finds out that there's no way round sending in the next one.
    pub fn run_for_it(&mut self, rng: &mut Rng) {
        if self.may_run() {
            self.flee(rng);
            self.stumbled = true;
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

    /// The faster ones move first; a coin decides between equals.
    fn trade_moves(&mut self, actions: [Option<Action>; PLACES], rng: &mut Rng) {
        let mut order: Vec<(f32, usize, Action)> = vec![];
        for (place, action) in actions.into_iter().enumerate() {
            let Some(action) = action else { continue };
            let haste = self.haste(place, action);
            let mut spot = order.len();
            while spot > 0 && (haste > order[spot - 1].0 || (haste == order[spot - 1].0 && rng.below(2) == 1)) {
                spot -= 1;
            }
            order.insert(spot, (haste, place, action));
        }
        for (_, place, action) in order {
            if let Action::Move(slot) = action {
                if self.standing(place) && !self.foes_of(place).is_empty() {
                    self.use_move(place, slot, rng);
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
        if !self.standing(side) {
            return;
        }
        let label = self.label(side);
        if !self.foes_of(side).is_empty() {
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
        let fallen = |battle: &Battle, places: [usize; 2]| -> Vec<usize> {
            places.into_iter().filter(|&place| battle.sides[place].out && !battle.standing(place)).collect()
        };
        let (foes, mine) = (fallen(self, [FOE, FOE_TOO]), fallen(self, [PLAYER, PLAYER_TOO]));
        for &place in &foes {
            let label = self.label(place);
            self.steps.push(Step::Faint(place));
            self.say(if self.foe == Foe::Boss {
                "The fog tears open, and light pours in!".into()
            } else {
                format!("{label} guttered out.")
            });
            self.award(place);
        }
        for &place in &mine {
            let label = self.label(place);
            self.steps.push(Step::Faint(place));
            self.say(format!("{label} guttered out!"));
        }
        if !self.theirs.iter().any(|kin| kin.alive()) {
            self.over = Some(Outcome::Won);
            return;
        }
        for place in foes {
            self.replace(place);
        }
        if self.beside.is_some() && mine.contains(&PLAYER_TOO) {
            self.replace(PLAYER_TOO);
        }
        self.close_ranks();
    }
}
