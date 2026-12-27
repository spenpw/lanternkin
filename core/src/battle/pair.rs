//! Two against two. A battle has four places: the player's side has the even ones and the other side the odd ones, so
//! whoever stands at `place ^ 2` is a partner. One against one uses only the first two, `PLAYER` and `FOE`.
use super::*;

/// The second place of each side.
pub const PLAYER_TOO: usize = 2;
pub const FOE_TOO: usize = 3;
pub const PLACES: usize = 4;

/// What is left of a blow for each foe when it lands on two.
const SPREAD: f32 = 0.75;

/// Somebody who fights beside the player, with kin of their own and a mind of their own.
pub struct Ally {
    pub name: &'static str,
    pub skill: u32,
    pub team: Vec<Kin>,
}

/// What is said of an ally once the battle has begun. Their kin are the last ones of `Battle::mine`.
#[derive(Clone, Copy)]
pub(super) struct Beside {
    pub name: &'static str,
    pub skill: u32,
}

impl Battle {
    /// Whether somebody is out at this place and still going.
    pub fn standing(&self, place: usize) -> bool {
        self.sides[place].out && self.kin(place).alive()
    }

    /// The places across the field where somebody is still going.
    pub fn foes_of(&self, place: usize) -> Vec<usize> {
        let first = 1 - place % 2;
        [first, first + 2].into_iter().filter(|&foe| self.standing(foe)).collect()
    }

    /// Whom this place is dealing with: the one it aims at, or whoever is left.
    pub fn across(&self, place: usize) -> usize {
        let first = 1 - place % 2;
        if !self.pair {
            return first;
        }
        let foes = self.foes_of(place);
        if foes.contains(&self.aim[place]) {
            self.aim[place]
        } else {
            foes.first().copied().unwrap_or(first)
        }
    }

    /// Whom a move lands on.
    pub(super) fn targets(&self, place: usize, mv: &Move) -> Vec<usize> {
        if self.pair && mv.sweeps() {
            self.foes_of(place)
        } else {
            vec![self.across(place)]
        }
    }

    /// What is left of a blow that lands on this many.
    pub(super) fn spread(targets: usize) -> f32 {
        if targets > 1 {
            SPREAD
        } else {
            1.0
        }
    }

    /// Who gets the good of a move: its user, and the partner too if it is one to share.
    pub(super) fn helped(&self, place: usize, mv: &Move) -> Vec<usize> {
        if self.pair && mv.shares() && self.standing(place ^ 2) {
            vec![place, place ^ 2]
        } else {
            vec![place]
        }
    }

    /// Whether the player has to say whom this move is for.
    pub fn needs_aim(&self, place: usize, mv: &Move) -> bool {
        self.pair && mv.aimed() && !mv.sweeps() && self.foes_of(place).len() > 1
    }

    /// The places the player gives orders to.
    pub fn commanded(&self) -> Vec<usize> {
        let too = self.pair && self.beside.is_none();
        [PLAYER, PLAYER_TOO]
            .into_iter()
            .take(1 + too as usize)
            .filter(|&place| self.standing(place))
            .collect()
    }

    /// The player's own kin, without an ally's.
    pub fn own(&self) -> &[Kin] {
        &self.mine[..self.own]
    }

    /// How many of the player's own kin could still step in.
    fn reserves(&self) -> usize {
        (0..self.own).filter(|&i| self.may_step_in(i)).count()
    }

    /// Whether this kin of the player's is well enough to step in, and not out already.
    pub fn may_step_in(&self, whom: usize) -> bool {
        whom < self.own
            && self.mine[whom].alive()
            && ![PLAYER, PLAYER_TOO].into_iter().any(|place| self.sides[place].out && self.sides[place].at == whom)
    }

    /// The first of the player's places with nobody going.
    fn hole(&self) -> Option<usize> {
        let too = self.pair && self.beside.is_none();
        [PLAYER, PLAYER_TOO].into_iter().take(1 + too as usize).find(|&place| !self.standing(place))
    }

    /// Nobody steps in here any more.
    fn leave(&mut self, place: usize) {
        if self.sides[place].out {
            self.sides[place].out = false;
            self.steps.push(Step::Leave(place));
        }
    }

    /// Someone else for a place on the other side, or on the ally's.
    pub(super) fn replace(&mut self, place: usize) {
        let from = if place % 2 == PLAYER { self.own } else { 0 };
        let partner = place ^ 2;
        let taken = self.sides[partner].out.then_some(self.sides[partner].at);
        let next = self
            .team(place)
            .iter()
            .enumerate()
            .position(|(i, kin)| i >= from && kin.alive() && taken != Some(i));
        let Some(next) = next else { return self.leave(place) };
        if let (FOE | FOE_TOO, Foe::Keeper(_) | Foe::Window(_)) = (place, self.foe) {
            let several = self.pair && matches!(self.foe, Foe::Keeper(_));
            let (who, calls) = (self.rival(), if several { "send in" } else { "calls on" });
            self.say(format!("{who} {calls} {}!", self.theirs[next].name()));
        }
        self.enter(place, next);
    }

    /// After somebody of the player's guttered out: either the player chooses who is next, or it goes on with fewer, or
    /// it is over.
    pub(super) fn close_ranks(&mut self) {
        let reserves = self.reserves();
        if reserves > 0 {
            self.need_swap = self.hole().is_some();
        } else if self.commanded().is_empty() {
            self.over = Some(Outcome::Lost);
        } else if let Some(place) = self.hole() {
            self.leave(place);
        }
    }

    /// The player's next kin, after one guttered out.
    pub fn send_in(&mut self, whom: usize) {
        let place = self.hole().unwrap_or(PLAYER);
        self.enter(place, whom);
        (self.need_swap, self.stumbled) = (false, false);
        self.close_ranks();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edition::LITE;

    #[test]
    fn after_a_fall_the_player_may_run_from_a_wild_kin_once() {
        let fallen = |foe: Foe, seed: u64| {
            let team = [0, 2, 4].map(|kind| Kin::new(kind, 5)).to_vec();
            let mut b = Battle::new(&LITE, foe, team, vec![Kin::new(58, 60)]);
            let mut rng = Rng(seed);
            while !b.need_swap {
                b.turn(Action::Brace, &mut rng);
            }
            (b, rng)
        };
        assert!(!fallen(Foe::Keeper(8), 1).0.may_run());
        let (mut fled, mut stuck) = (0, 0);
        for seed in 1..40 {
            let (mut b, mut rng) = fallen(Foe::Wild, seed);
            assert!(b.may_run());
            b.run_for_it(&mut rng);
            assert!(!b.may_run());
            if b.over == Some(Outcome::Fled) {
                fled += 1;
                continue;
            }
            stuck += 1;
            assert!(b.over.is_none() && b.need_swap);
            b.send_in(1);
            while !b.need_swap {
                b.turn(Action::Brace, &mut rng);
            }
            assert!(b.may_run(), "another fall is another chance");
        }
        assert!(fled > 20 && stuck > 0);
    }

    /// Two of everything, evenly matched, against twins.
    fn four() -> Battle {
        let team = |kinds: [u16; 3]| kinds.map(|kind| Kin::new(kind, 40)).to_vec();
        Battle::pair(&LITE, Weather::Clear, Foe::Keeper(8), team([0, 2, 4]), team([6, 8, 10]), None)
    }

    fn knows(battle: &mut Battle, place: usize, name: &str) {
        let id = MOVES.iter().position(|mv| mv.name == name).unwrap() as u8;
        battle.kin_mut(place).moves = vec![id];
        battle.sides[place].focus = 6;
    }

    #[test]
    fn a_sweeping_move_reaches_both_and_an_aimed_one_only_its_target() {
        let hit = |name: &str, aim: usize| {
            let mut b = four();
            knows(&mut b, PLAYER, name);
            b.aim[PLAYER] = aim;
            for seed in 1..4 {
                b.use_move(PLAYER, 0, &mut Rng(seed));
                b.sides[PLAYER].focus = 6;
            }
            [FOE, FOE_TOO].map(|foe| b.kin(foe).hp < b.kin(foe).max_hp())
        };
        assert_eq!(hit("Stampede", FOE), [true, true]);
        assert_eq!(hit("Nudge", FOE), [true, false]);
        assert_eq!(hit("Nudge", FOE_TOO), [false, true]);
    }

    #[test]
    fn a_shared_move_helps_the_partner() {
        let mut b = four();
        knows(&mut b, PLAYER_TOO, "Inspire");
        b.use_move(PLAYER_TOO, 0, &mut Rng(3));
        assert_eq!([0, 1, 2, 3].map(|place| b.sides[place].stage[ATTACK]), [2, 0, 2, 0]);
    }

    #[test]
    fn each_place_is_filled_until_nobody_is_left() {
        let mut b = four();
        for place in [PLAYER, PLAYER_TOO, FOE] {
            b.kin_mut(place).hp = 0;
        }
        b.settle();
        // One in reserve for two holes: it steps in, and the other place stays empty.
        assert!(b.need_swap && b.over.is_none() && b.sides[FOE].at == 2);
        assert!(b.may_step_in(2) && !b.may_step_in(0));
        b.send_in(2);
        assert!(!b.need_swap && b.commanded() == [PLAYER] && b.foes_of(PLAYER) == [FOE, FOE_TOO]);
        // The foes have nobody left to send. Aiming at an empty place finds the one who is there.
        b.kin_mut(FOE).hp = 0;
        b.settle();
        b.aim[PLAYER] = FOE;
        assert!(b.across(PLAYER) == FOE_TOO && b.over.is_none());
        b.kin_mut(PLAYER).hp = 0;
        b.settle();
        assert_eq!(b.over, Some(Outcome::Lost));
    }

    #[test]
    fn a_kin_brought_round_can_take_the_empty_place() {
        let mut b = four();
        (b.mine[1].hp, b.mine[2].hp) = (0, 0);
        b.settle();
        assert!(!b.need_swap && b.commanded() == [PLAYER]);
        b.mine[2].hp = 20;
        b.settle();
        assert!(b.need_swap);
        b.send_in(2);
        assert_eq!(b.commanded(), [PLAYER, PLAYER_TOO]);
    }

    #[test]
    fn an_ally_fights_for_itself_and_takes_none_of_the_glow() {
        let ally = Ally { name: "Maren", skill: 90, team: vec![Kin::new(12, 40), Kin::new(14, 40)] };
        let theirs = vec![Kin::new(6, 40), Kin::new(8, 40)];
        let mut b = Battle::pair(&LITE, Weather::Clear, Foe::Keeper(8), vec![Kin::new(0, 40)], theirs, Some(ally));
        assert!(b.own().len() == 1 && b.commanded() == [PLAYER] && b.sides[PLAYER_TOO].at == 1);
        let glow = b.mine[1].xp;
        b.turn(Action::Brace, &mut Rng(5));
        assert!(b.acts[PLAYER_TOO].is_some());
        b.kin_mut(PLAYER_TOO).hp = 0;
        b.kin_mut(FOE).hp = 0;
        b.settle();
        assert!(b.sides[PLAYER_TOO].at == 2 && !b.need_swap);
        assert!(b.mine[0].xp != 0 && b.mine[1].xp == glow && b.mine[2].xp == glow);
        // Without any kin of your own there is nobody to give orders to.
        b.kin_mut(PLAYER).hp = 0;
        b.settle();
        assert_eq!(b.over, Some(Outcome::Lost));
    }

    /// Plays many whole battles at random. Nothing may go on for ever, act from an empty place, or be out twice.
    #[test]
    fn every_battle_comes_to_an_end() {
        for seed in 1..400 {
            let mut rng = Rng(seed);
            let mut team = |n: u64| -> Vec<Kin> {
                (0..n).map(|_| Kin::wild(rng.below(N_COMMON as u32) as u16, 30, &mut rng)).collect()
            };
            let (mine, theirs, friends) = (team(1 + seed % 4), team(2 + seed % 3), team(2));
            let ally = (seed % 3 == 0).then_some(Ally { name: "Maren", skill: 60, team: friends });
            let mut b = Battle::pair(&LITE, Weather::Clear, Foe::Keeper(8), mine, theirs, ally);
            let mut turns = 0;
            while b.over.is_none() {
                turns += 1;
                assert!(turns < 400, "seed {seed} never ends");
                for p in 0..2 {
                    assert!(!(b.sides[p].out && b.sides[p + 2].out && b.sides[p].at == b.sides[p + 2].at));
                }
                if b.need_swap {
                    let whom = (0..b.own().len()).find(|&i| b.may_step_in(i)).unwrap();
                    b.send_in(whom);
                    continue;
                }
                let mut acts = [None; 2];
                for place in b.commanded() {
                    let slots: Vec<_> = (0..b.kin(place).moves.len()).filter(|&i| b.affordable(place, i)).collect();
                    b.aim[place] = [FOE, FOE_TOO][rng.below(2) as usize];
                    acts[place / 2] = Some(match slots.len() as u32 {
                        0 => Action::Brace,
                        n => Action::Move(slots[rng.below(n) as usize]),
                    });
                }
                assert!(acts.iter().any(|act| act.is_some()));
                b.turn_pair(acts, &mut rng);
            }
        }
    }
}
