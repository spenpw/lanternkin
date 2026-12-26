//! Talking to the people of village life: those who run a pastime, and the market's carts.
use super::*;
use crate::game::{Event, Game};
use crate::world::maps::Lines;

impl Game {
    /// Somebody who runs a pastime, or keeps the book of records.
    pub(crate) fn pastime_meet(&mut self, pastime: usize, words: Lines) {
        self.say(self.latest(words));
        if pastime == RECORDS {
            return self.show_records();
        }
        if pastime == FISH && !self.flags[F_POLE] {
            return pole::send_to_withy(self);
        }
        if pastime == FISH && pole::better(self) {
            return;
        }
        if pastime == RACE && !self.party.iter().any(|kin| kin.alive()) {
            return self.say("Your kin are worn out, though. Come back when they've had a rest.");
        }
        self.explain(pastime);
        self.events.push_back(Event::Ask(ASK[pastime].into(), vec![Event::Play(pastime)]));
    }

    fn show_records(&mut self) {
        let records = self.village.brag();
        self.say(&records);
        for (i, (done, charm, words)) in self.village.mastered().into_iter().enumerate() {
            let flag = F_KEEPSAKE + i;
            if done && !self.flags[flag] {
                self.say(words);
                self.events.extend([Event::Flag(flag), Event::Charm(charm)]);
            }
        }
    }

    pub(crate) fn market_meet(&mut self, cart: usize) {
        self.explain(MARKET);
        self.events.push_back(Event::Market(cart));
    }

    /// How it works, but only the first time.
    fn explain(&mut self, pastime: usize) {
        if !self.flags[F_TOLD + pastime] {
            self.say(TEACH[pastime]);
            self.events.push_back(Event::Flag(F_TOLD + pastime));
        }
    }
}
