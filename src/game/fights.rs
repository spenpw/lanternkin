//! How battles begin and end for the rest of the game: teams, spoils, wins and losses.

use crate::battle::{Battle, Foe, Outcome};
use crate::data::{keeper, mat_of, Goal, MATS, N_COMMON, QUESTS, SPECIES};
use crate::engine::audio::Tune;
use crate::game::N_CHARMS;
use crate::game::{Ev, Game};
use crate::kin::{Kin, MAX_LVL};
use crate::story;
use crate::world::maps::{Ent, F_END};

impl Game {
    /// A rival's team, nudged by the difficulty setting.
    pub(crate) fn rivals(&self, team: &[(u16, u8)]) -> Vec<Kin> {
        team.iter()
            .map(|t| {
                let l = t.1 as i32 + if t.1 < 6 { 0 } else { self.level as i32 * 2 - 2 };
                let mut k = Kin::new(t.0, l.clamp(2, MAX_LVL as i32) as u8);
                if self.level == 2 {
                    k.gift = [11; 4];
                    k.hp = k.max_hp();
                }
                k
            })
            .collect()
    }

    /// Each round of the trial brings more kin, stronger ones, and in the end the grown forms.
    pub(super) fn trial_team(&mut self, round: u32) -> Vec<Kin> {
        let top = self.party.iter().map(|k| k.lvl).max().unwrap_or(5) as i32;
        let lvl = (top - 4 + round as i32 / 2).clamp(5, MAX_LVL as i32) as u8;
        (0..(1 + round / 3).min(5))
            .map(|_| {
                let sp = loop {
                    let i = self.rng.below(N_COMMON as u32) as usize;
                    let s = &SPECIES[i];
                    let grown = s.evo.is_none_or(|e| e.0 > lvl);
                    if i != 24 && (grown || round < 4) && (s.base.iter().sum::<i32>() < 270 + round as i32 * 8) {
                        break i as u16;
                    }
                };
                Kin::wild(sp, lvl, &mut self.rng)
            })
            .collect()
    }

    /// Materials and favours for every kin bested.
    fn spoils(&mut self, downed: &[u16]) {
        let mut got = [0; 4];
        for &sp in downed {
            let s = &SPECIES[sp as usize];
            for t in std::iter::once(s.ty).chain(s.ty2) {
                if self.rng.pct(65) {
                    got[mat_of(t)] += 1;
                }
            }
            for (i, q) in QUESTS.iter().enumerate() {
                if let Goal::Defeat(t, _) = q.goal {
                    if self.quests[i].0 == 1 && s.types().contains(&t) {
                        self.quests[i].1 += 1;
                    }
                }
            }
        }
        for i in 0..4 {
            self.mats[i] = (self.mats[i] + got[i]).min(999);
        }
        let s: Vec<String> = (0..4)
            .filter(|&i| got[i] > 0)
            .map(|i| format!("+{} {}{}", got[i], MATS[i], if got[i] > 1 { "s" } else { "" }))
            .collect();
        if !s.is_empty() {
            self.toast = (150, s.join(", "));
        }
    }

    pub(super) fn end_fight(&mut self, b: Battle) {
        self.spoils(&b.downed);
        self.village.pass(30);
        self.gather();
        let grew = b.grew.clone();
        self.party = b.mine.clone();
        self.grace = 5;
        self.synth.play(self.m().tune);
        if !story::ended(self, &b) {
            self.outcome(&b);
            let kind = matches!(b.foe, Foe::Trial(_))
                || b.foe.flag().and_then(story::duel).is_some_and(|d| d.friendly.is_some());
            if b.over == Some(Outcome::Lost) && !kind {
                return self.autosave();
            }
        }
        for (i, k) in self.party.iter().enumerate() {
            if let Some((l, to)) = k.species().evo {
                if k.alive() && k.lvl >= l && grew.get(i) == Some(&true) {
                    self.ev.push_front(Ev::Evolve(i, 0, to, false));
                }
            }
        }
        self.autosave();
    }

    /// What a battle usually leads to.
    fn outcome(&mut self, b: &Battle) {
        match b.over {
            Some(Outcome::Caught) => {
                if let Foe::Rare(f) = b.foe {
                    self.flags[f] = true;
                }
                let mut k = b.theirs[b.side[1].at].clone();
                let n = k.name();
                let first = !self.friend[k.sp as usize];
                self.friend[k.sp as usize] = true;
                if first {
                    self.ev.push_back(Ev::Say(format!("{n}'s page was added to your journal!")));
                    self.leaf_news();
                }
                let lodge = self.party.len() >= 6;
                if lodge {
                    k.heal_full();
                    self.lodge.push(k);
                    self.ev.push_back(Ev::Say(format!("Your party is full, so {n} went ahead to the hearth lodge.")));
                } else {
                    self.party.push(k);
                }
                self.ev.push_back(Ev::Name((lodge, if lodge { self.lodge.len() } else { self.party.len() } - 1)));
            }
            Some(Outcome::Lost) if matches!(b.foe, Foe::Trial(_)) => {
                let Foe::Trial(r) = b.foe else { return };
                for k in &mut self.party {
                    k.heal_full();
                }
                self.say(&format!(
                    "The trial lamps dim. You held out for {} round{}!\n\
                    Nothing is lost, and your kin are already warming up.",
                    r - 1,
                    if r == 2 { "" } else { "s" }
                ));
            }
            Some(Outcome::Lost) if b.foe.flag().and_then(story::duel).is_some_and(|d| d.friendly.is_some()) => {
                let Some(d) = b.foe.flag().and_then(story::duel) else { return };
                for k in &mut self.party {
                    k.heal_full();
                }
                self.story.rested.push(d.flag);
                self.say(&format!("{}: {}", d.who.name, d.friendly.unwrap_or_default()));
            }
            Some(Outcome::Lost) => {
                let fee = self.coins / 10;
                self.coins -= fee;
                self.go_home();
                self.say(&format!(
                    "Your lantern guttered out...\n\
                    Kind hands carried you back to the hearth. You're {fee} coins lighter, but everyone is warm and \
                    well."
                ));
            }
            Some(Outcome::Won) => match b.foe {
                Foe::Keeper(k) if self.flags[k] => self.rematch_won(k),
                Foe::Keeper(k) => {
                    self.flags[k] = true;
                    self.embers.beaten(k, self.village.day());
                    let Some(kp) = keeper(k) else { return };
                    self.synth.play(Tune::Win);
                    self.ev.push_back(Ev::Say(format!("{}: {}", kp.name, kp.beaten)));
                    if kp.pay > 0 {
                        self.ev.push_back(Ev::Pay(kp.pay));
                    }
                    self.lesson_gift(&Ent::Keeper(k, 0));
                    if let Some(n) = kp.beacon {
                        self.ev.push_back(Ev::Light(n, 0));
                        self.warden_teaches(n);
                    }
                    if let Some(f) = story::duel(k).and_then(|d| d.then) {
                        f(self);
                    }
                }
                Foe::Boss => {
                    self.synth.play(Tune::Dawn);
                    self.friend[24] = true;
                    self.say(
                        "The fog falls away. Beneath it stands a stag, blinking at your lantern as if it had never \
                        seen anything so kind.\n\
                        It was never wicked. It was only left alone in the dark.\n\
                        You lift your light to the old lamp, and the Tallow Light wakes.",
                    );
                    self.ev.push_back(Ev::Light(3, 0));
                    self.ev.push_back(Ev::Flag(F_END));
                    self.ev.push_back(Ev::Join(25, 25));
                    self.ev.push_back(Ev::Ending);
                }
                Foe::Rare(_) => self.say(&format!(
                    "{} fades into the light, unhurt. It will be back. Perhaps a lantern would say more than a battle.",
                    b.theirs[0].name()
                )),
                Foe::Trial(r) => {
                    self.trial = self.trial.max(r);
                    self.coins += 30 + r as i32 * 10;
                    for k in &mut self.party {
                        if k.alive() {
                            k.hp = (k.hp + k.max_hp() * 3 / 10).min(k.max_hp());
                        }
                    }
                    if r % 5 == 0 {
                        for k in &mut self.party {
                            k.heal_full();
                        }
                        let c = 1 + self.rng.below(N_CHARMS as u32 - 1) as u8;
                        self.say(&format!("Round {r}! The lamps flare, and your whole party is made whole."));
                        self.ev.push_back(Ev::Charm(c));
                    }
                    let team = self.trial_team(r + 1);
                    self.ev.push_back(Ev::Ask(
                        format!("Round {r} is yours. The next lamp is lit. Go on?"),
                        vec![Ev::Fight(Foe::Trial(r + 1), team)],
                    ));
                }
                Foe::Wild => self.coins += 4 + b.theirs[0].lvl as i32 * 2,
            },
            _ => {}
        }
    }
}
