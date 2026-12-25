//! Holding out a lantern: how likely a wild kin is to come along, and what happens when it does.
use super::*;

impl Battle {
    /// In per cent. A tired kin, a bright lantern and a kin that is not itself all help.
    pub fn bond_chance(&self, item: usize) -> u32 {
        if self.warmth == 0 {
            return 0;
        }
        let kin = self.kin(FOE);
        let tired = 1.0 - 0.7 * kin.hp as f32 / kin.max_hp() as f32;
        let lamp = if item == BRIGHT { 1.8 } else { 1.0 };
        let mood = if kin.status != Status::Fine { 1.35 } else { 1.0 };
        let chance = ((kin.species().catch as f32 * 1.25 * tired * lamp * mood * self.warmth as f32 / 100.0) as u32)
            .clamp(3, 100);
        self.trick.map_or(chance, |trick| (trick.bond)(self, item, chance))
    }

    pub(super) fn offer(&mut self, item: usize, rng: &mut Rng) {
        self.say(format!("You hold out {}...", a(ITEMS[item].name)));
        if !self.foe.wild() {
            self.say("That kin already travels with someone!");
            return;
        }
        if self.warmth == 0 {
            self.say("It's only made of light. There's nothing here for a lantern to hold.");
            return;
        }
        let chance = self.bond_chance(item);
        let comes = rng.pct(chance);
        let flickers = if comes { 3 } else { rng.below(3) };
        self.steps.push(Step::Lantern(flickers, comes));
        let name = self.kin(FOE).name();
        if comes {
            self.say(format!("{name} stepped into the light. You've made a friend!"));
            self.over = Some(Outcome::Caught);
        } else {
            self.say(
                ["Not even a glance.", "It leaned in, then shied away.", "So close! It almost stayed."]
                    [flickers as usize],
            );
        }
    }
}
