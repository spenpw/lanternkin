//! How battles begin and end for the rest of the game: teams, weather, spoils, wins and losses.
use crate::battle::arena::Arena;
use crate::battle::{Battle, Foe, Outcome};
use crate::data::{keeper, mat_of, Goal, Weather, MATS, N_COMMON, QUESTS, SPECIES};
use crate::engine::audio::Tune;
use crate::features::hooks;
use crate::game::{Event, Game, Mode, N_CHARMS};
use crate::kin::{Kin, MAX_LEVEL};
use crate::story::{self, Duel, Pair};
use crate::world::maps::{Biome, F_BEACON, F_END};

/// Most kin that travel together.
pub(crate) const PARTY: usize = 6;
/// The stag at the top of the tower, and what becomes of it.
const GLOAM: u16 = 24;
pub(super) const DAWN: u16 = 25;

/// A keeper who only wants to practise, if that's who this is.
fn friendly(foe: Foe) -> Option<&'static Duel> {
    foe.flag().and_then(story::duel).filter(|duel| duel.friendly.is_some())
}

impl Game {
    /// A rival's team, nudged by the difficulty setting.
    pub(crate) fn rivals(&self, team: &[(u16, u8)]) -> Vec<Kin> {
        team.iter()
            .map(|&(kind, level)| {
                let nudge = if level < 6 { 0 } else { self.difficulty as i32 * 2 - 2 };
                let mut kin = Kin::new(kind, (level as i32 + nudge).clamp(2, MAX_LEVEL as i32) as u8);
                if self.difficulty == 2 {
                    kin.gift = [11; 4];
                    kin.hp = kin.max_hp();
                }
                kin
            })
            .collect()
    }

    /// Each round of the trial brings more kin, stronger ones, and in the end the grown forms.
    pub(super) fn trial_team(&mut self, round: u32) -> Vec<Kin> {
        let best = self.party.iter().map(|kin| kin.level).max().unwrap_or(5) as i32;
        let level = (best - 4 + round as i32 / 2).clamp(5, MAX_LEVEL as i32) as u8;
        let suits = |kind: usize| {
            let species = &SPECIES[kind];
            let young = species.evo.is_none_or(|(at, _)| at > level);
            let strength = species.base.iter().sum::<i32>();
            kind != GLOAM as usize && (young || round < 4) && strength < 270 + round as i32 * 8
        };
        let size = (1 + round / 3).min(5);
        (0..size)
            .map(|_| loop {
                let kind = self.rng.below(N_COMMON as u32) as usize;
                if suits(kind) {
                    break Kin::wild(kind as u16, level, &mut self.rng);
                }
            })
            .collect()
    }

    pub(super) fn start_fight(&mut self, foe: Foe, theirs: Vec<Kin>) {
        for kin in &theirs {
            self.seen[kin.kind as usize] = true;
        }
        let sky = self.battle_sky(foe);
        let pair = foe.flag().and_then(story::duel).map_or(Pair::No, |duel| duel.pair);
        let ally = if let Pair::With(who) = pair { Some(who(self)) } else { None };
        let mut mine = std::mem::take(&mut self.party);
        let mut two = !matches!(pair, Pair::No);
        if let Foe::Window(window) = foe {
            self.party = mine;
            mine = self.window_team(window);
            two = self.window_is_for_pairs(window);
            self.resting = Some(std::mem::take(&mut self.party));
        }
        let mut battle = match two {
            false => Battle::under(sky, foe, mine, theirs),
            true => Battle::pair(sky, foe, mine, theirs, ally),
        };
        battle.edge = self.difficulty as i32 * 15 - 15;
        hooks::ready(self, &mut battle);
        let mut arena = Arena::new(battle, self.this_map().biome, self.fast_text);
        if let Some(air) = self.shade() {
            arena = arena.in_air(air);
        }
        self.synth.play(arena.tune());
        self.mode = Mode::Battle(Box::new(arena));
    }

    fn battle_sky(&mut self, foe: Foe) -> Weather {
        if let Some(own) = foe.flag().and_then(story::duel).and_then(|duel| duel.sky) {
            return own;
        }
        let open_air = matches!(
            self.this_map().biome,
            Biome::Meadow | Biome::Shore | Biome::Forest | Biome::Orchard | Biome::Night | Biome::Star
        );
        match story::sky(self.map) {
            Weather::Clear if open_air && self.flags[F_BEACON] && self.rng.pct(15) => {
                [Weather::Sun, Weather::Rain, Weather::Gale][self.rng.below(3) as usize]
            }
            sky => sky,
        }
    }

    pub(super) fn end_fight(&mut self, mut battle: Battle) {
        if let (Some(party), Foe::Window(window)) = (self.resting.take(), battle.foe) {
            self.party = party;
            hooks::time(self, 30);
            self.synth.play(self.this_map().tune);
            self.window_done(window, battle.over == Some(Outcome::Won));
            return self.autosave();
        }
        // An ally goes home with their own kin.
        battle.mine.truncate(battle.own().len());
        self.spoils(&battle.downed);
        hooks::time(self, 30);
        self.party = battle.mine.clone();
        self.grace = 5;
        self.synth.play(self.this_map().tune);
        if !hooks::ended(self, &battle) {
            self.outcome(&battle);
            let gentle = matches!(battle.foe, Foe::Trial(_)) || friendly(battle.foe).is_some();
            if battle.over == Some(Outcome::Lost) && !gentle {
                return self.autosave();
            }
        }
        // Whoever was still standing when it ended, that is: by now a friendly foe may have mended everyone.
        let stood = |i: usize| battle.mine.get(i).is_some_and(|kin| kin.alive());
        for (i, kin) in self.party.iter().enumerate() {
            if let Some((level, form)) = kin.species().evo {
                if stood(i) && kin.level >= level && battle.grew.get(i) == Some(&true) {
                    self.events.push_front(Event::Evolve(i, 0, form, false));
                }
            }
        }
        self.autosave();
    }

    /// Materials and favours for every kin bested.
    fn spoils(&mut self, downed: &[u16]) {
        let mut got = [0; MATS.len()];
        for &kind in downed {
            let species = &SPECIES[kind as usize];
            for ty in std::iter::once(species.ty).chain(species.ty2) {
                if self.rng.pct(65) {
                    got[mat_of(ty)] += 1;
                }
            }
            for (quest, (state, count)) in QUESTS.iter().zip(&mut self.quests) {
                if *state == 1 && matches!(quest.goal, Goal::Defeat(ty, _) if species.types().contains(&ty)) {
                    *count += 1;
                }
            }
        }
        let mut words = vec![];
        for (i, &count) in got.iter().enumerate().filter(|(_, count)| **count > 0) {
            self.mats[i] = (self.mats[i] + count).min(999);
            words.push(format!("+{count} {}{}", MATS[i], if count > 1 { "s" } else { "" }));
        }
        if !words.is_empty() {
            self.toast = (150, words.join(", "));
        }
    }

    /// What a battle usually leads to.
    fn outcome(&mut self, battle: &Battle) {
        match (battle.over, battle.foe) {
            (Some(Outcome::Caught), foe) => {
                if let Foe::Rare(flag) = foe {
                    self.flags[flag] = true;
                }
                self.befriend(battle.theirs[battle.sides[1].at].clone());
            }
            (Some(Outcome::Lost), foe) => self.lost(foe),
            (Some(Outcome::Won), Foe::Wild) => self.coins += 4 + battle.theirs[0].level as i32 * 2,
            (Some(Outcome::Won), Foe::Keeper(keeper)) => self.won_against(keeper),
            (Some(Outcome::Won), Foe::Boss) => self.won_the_tower(),
            (Some(Outcome::Won), Foe::Trial(round)) => self.won_round(round),
            (Some(Outcome::Won), Foe::Rare(_)) => self.say(&format!(
                "{} fades into the light, unhurt. It will be back. Perhaps a lantern would say more than a battle.",
                battle.theirs[0].name()
            )),
            _ => {}
        }
    }

    pub(crate) fn befriend(&mut self, mut kin: Kin) {
        let name = kin.name();
        if !std::mem::replace(&mut self.friend[kin.kind as usize], true) {
            self.say(&format!("{name}'s page was added to your journal!"));
            hooks::befriended(self);
        }
        if self.party.len() >= PARTY {
            kin.heal_full();
            self.say(&format!("Your party is full, so {name} went ahead to the hearth lodge."));
        }
        let place = self.take_in(kin);
        self.events.push_back(Event::Name(place));
    }

    /// Finds a kin its place, in the party or else at the lodge.
    pub(crate) fn take_in(&mut self, kin: Kin) -> (bool, usize) {
        let at_lodge = self.party.len() >= PARTY;
        let home = if at_lodge { &mut self.lodge } else { &mut self.party };
        home.push(kin);
        (at_lodge, home.len() - 1)
    }

    fn lost(&mut self, foe: Foe) {
        if let Foe::Trial(round) = foe {
            self.mend_all();
            return self.say(&format!(
                "The trial lamps dim. You held out for {} round{}!\n\
                Nothing is lost, and your kin are already warming up.",
                round - 1,
                if round == 2 { "" } else { "s" }
            ));
        }
        if let Some(duel) = friendly(foe) {
            self.mend_all();
            self.story.rested.push(duel.flag);
            return self.say(&format!("{}: {}", duel.who.name, duel.friendly.unwrap_or_default()));
        }
        let fee = self.coins / 10;
        self.coins -= fee;
        self.go_home();
        self.say(&format!(
            "Your lantern guttered out...\n\
            Kind hands carried you back to the hearth. You're {fee} coins lighter, but everyone is warm and well."
        ));
    }

    fn won_against(&mut self, number: usize) {
        let first = !std::mem::replace(&mut self.flags[number], true);
        let Some(keeper) = keeper(number) else { return };
        if first {
            self.synth.play(Tune::Win);
            self.say(&format!("{}: {}", keeper.name, keeper.beaten));
            if keeper.pay > 0 {
                self.events.push_back(Event::Pay(keeper.pay));
            }
        }
        hooks::beaten(self, number, first);
        if let Some(then) = story::duel(number).and_then(|duel| duel.then).filter(|_| first) {
            then(self);
        }
    }

    fn won_the_tower(&mut self) {
        self.synth.play(Tune::Dawn);
        self.friend[GLOAM as usize] = true;
        self.say(
            "The fog falls away. Beneath it stands a stag, blinking at your lantern as if it had never seen anything \
            so kind.\n\
            It was never wicked. It was only left alone in the dark.\n\
            You lift your light to the old lamp, and the Tallow Light wakes.",
        );
        self.events.extend([Event::Light(3, 0), Event::Flag(F_END), Event::Join(DAWN, 25), Event::Ending]);
    }

    fn won_round(&mut self, round: u32) {
        self.trial = self.trial.max(round);
        self.coins += 30 + round as i32 * 10;
        for kin in self.party.iter_mut().filter(|kin| kin.alive()) {
            kin.hp = (kin.hp + kin.max_hp() * 3 / 10).min(kin.max_hp());
        }
        if round.is_multiple_of(5) {
            self.mend_all();
            let charm = 1 + self.rng.below(N_CHARMS as u32 - 1) as u8;
            self.say(&format!("Round {round}! The lamps flare, and your whole party is made whole."));
            self.events.push_back(Event::Charm(charm));
        }
        let team = self.trial_team(round + 1);
        self.events.push_back(Event::Ask(
            format!("Round {round} is yours. The next lamp is lit. Go on?"),
            vec![Event::Fight(Foe::Trial(round + 1), team)],
        ));
    }
}
