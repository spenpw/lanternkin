//! A was pressed: who or what is there, and what do they say?
use crate::battle::Foe;
use crate::data::{a, QUESTS, SPECIES};
use crate::features::{hooks, puzzle};
use crate::game::{Event, Game};
use crate::kin::Kin;
use crate::story::{self, keeper};
use crate::world::maps::{delta, item_flag, Entity, Lines, F_BEACON, F_START};

/// The kin that waits at the top of the tower.
const LAST_KIN: (u16, u8) = (24, 24);
/// How good the gifts of a kin met only once are, at the least.
const RARE_GIFT: u8 = 9;

impl Game {
    pub(super) fn interact(&mut self) {
        let (dx, dy) = delta(self.dir);
        let (x, y) = (self.x + dx, self.y + dy);
        if hooks::poke(self, x, y) || hooks::touch(self, x, y) {
            return;
        }
        let tile = self.tile(self.map, x, y);
        // A thing that lies flat can be looked at too.
        let near = self.here(self.map, x, y).filter(|ent| self.present(ent) || matches!(ent, Entity::Thing(_)));
        if let Some(ent) = near {
            self.meet(ent, (x, y));
        } else if let Some(ent) = self.here(self.map, x + dx, y + dy).filter(|_| tile == 'c') {
            // Talk across shop counters.
            self.meet(ent, (x + dx, y + dy));
        } else {
            self.look_at(tile);
        }
    }

    fn look_at(&mut self, tile: char) {
        match tile {
            'h' => {
                self.say("The hearth is warm. You and your kin rest a while.");
                self.events.push_back(Event::Heal);
            }
            'k' => self.say("Rows of well-loved books. One is titled 'Moths: A Defence'."),
            '~' => self.say("The water is cold and clear."),
            '*' => self.say("A rock, wet through and quite used to it."),
            'L' => self.say("A lamp post. It hums a little when you stand close."),
            _ => hooks::idle(self),
        }
    }

    /// Meets whoever or whatever stands at this spot.
    fn meet(&mut self, ent: &'static Entity, (x, y): (i32, i32)) {
        if hooks::greet(self, ent) {
            return;
        }
        // Someone from the old story may have something new to say.
        let news = story::line(self.map, self.this_map().raw(x, y), &self.flags);
        match *ent {
            Entity::Npc(..) | Entity::Later(..) | Entity::Sign(_) if news.is_some() => {
                self.say(news.unwrap_or_default())
            }
            Entity::Npc(_, _, words) | Entity::Later(_, _, _, words) => {
                self.say(self.latest(words));
                hooks::chat(self, x, y);
            }
            Entity::Sign(words) | Entity::Mist(_, words) => self.say(words),
            Entity::Actor(_, _, act) => act(self, (x, y)),
            Entity::Thing(thing) => (thing.act)(self, (x, y)),
            Entity::Fog(until) => self.meet_fog(until),
            Entity::Item(number, item, count) => {
                self.events.extend([Event::Flag(item_flag(number)), Event::Give(item, count)]);
            }
            Entity::Keeper(number, _) => self.meet_keeper(number, news),
            Entity::Beacon(n) => {
                self.say(if self.flags[F_BEACON + n] {
                    "The beacon burns steadily. Moths and small kin circle the glow."
                } else {
                    "The great brazier is cold and wet with fog."
                });
                self.say(puzzle::BEACON_STONES[n]);
            }
            Entity::Host(_) => self.meet_host(),
            Entity::Shop(_) => {
                self.say("Lamp oil, honey, lanterns! What'll it be?");
                self.events.push_back(Event::Shop);
            }
            Entity::Starter(kind) => self.meet_starter(kind),
            Entity::Boss => {
                self.say("The great lamp is dark. The fog in the room breathes in...\n...and turns to look at you.");
                let team = self.rivals(&[LAST_KIN]);
                self.events.push_back(Event::Fight(Foe::Boss, team));
            }
            Entity::Guardian(kind, level, flag) => self.meet_guardian(kind, level, flag),
            Entity::Asker(quest, ..) => self.meet_asker(quest),
            Entity::Trial => self.meet_trial(),
            Entity::Pastime(pastime, _, _, words) => self.pastime_meet(pastime, words),
            Entity::Stall(cart, ..) => self.market_meet(cart),
            Entity::Warp(..) | Entity::Piece(_) | Entity::If(..) | Entity::Nook(..) => {}
        }
    }

    /// The last of these words whose flag is up.
    pub(crate) fn latest(&self, words: Lines) -> &'static str {
        words.iter().rev().find(|(flag, _)| self.flags[*flag]).map_or("...", |(_, words)| words)
    }

    fn meet_fog(&mut self, until: usize) {
        if let Some(keeper) = keeper(until) {
            return self.say(&format!(
                "A bank of fog hangs here, listening. It's waiting to hear that you've bested {}.",
                keeper.name
            ));
        }
        const KILN_LIGHT: usize = F_BEACON + 1;
        self.say(match until {
            F_START => "The Hush lies thick on the road. You'd need a kin's light to get through.",
            F_BEACON => "A wall of cold fog. It won't part until the Moss Light burns again.",
            KILN_LIGHT => "A wall of cold fog. It won't part until the Kiln Light burns again.",
            _ => "A wall of cold fog. It won't part until the Salt Light burns again.",
        });
    }

    fn meet_keeper(&mut self, number: usize, news: Option<&str>) {
        let Some(keeper) = keeper(number) else { return };
        if self.flags[number] {
            self.say(&format!("{}: {}", keeper.name, news.unwrap_or(keeper.after)));
        } else if let Some(words) = story::waits(number, &self.flags) {
            self.say(&format!("{}: {words}", keeper.name));
        } else if self.can_fight() {
            self.duel(number);
        }
    }

    fn meet_host(&mut self) {
        self.say("Welcome to the hearth! Come in, sit down, get warm.");
        if let Some(gossip) = self.gossip() {
            self.say(&gossip);
        }
        self.events.push_back(Event::Heal);
        if !self.lodge.is_empty() || self.party.len() > 1 {
            self.events
                .push_back(Event::Ask("Would you like to visit the kin lodge out back?".into(), vec![Event::Lodge]));
        }
    }

    fn meet_starter(&mut self, kind: u16) {
        let species = &SPECIES[kind as usize];
        let question = format!(
            "{}, {} kin. {}\nIt looks up at your lantern. Travel together?",
            species.name,
            a(species.ty.name()),
            species.note
        );
        let words = "The other two curl up by Nana's hearth, quite content.\n\
            Nana Tallow: What a pair you make! Now, bouts. The dots by a kin's name are its Focus. \
            Strong moves spend it, and every turn brings a little back. Brace to gather more.\n\
            Go north through Fernway to Mossmere. Find Warden Brindle, and wake the Moss Light. I'll \
            keep the fire in.";
        let yes = vec![Event::Flag(F_START), Event::Join(kind, 5), Event::Say(words.into())];
        self.events.push_back(Event::Ask(question, yes));
    }

    fn meet_guardian(&mut self, kind: u16, level: u8, flag: usize) {
        if !self.can_fight() {
            return;
        }
        self.say(&format!("{} looks up. It doesn't seem afraid of you at all.", SPECIES[kind as usize].name));
        let kin = Kin::wild(kind, level, &mut self.rng).gifted(RARE_GIFT);
        self.events.push_back(Event::Fight(Foe::Rare(flag), vec![kin]));
    }

    fn meet_asker(&mut self, quest: usize) {
        let (have, need) = self.progress(quest);
        match self.quests[quest].0 {
            0 => self.events.push_back(Event::Ask(QUESTS[quest].ask.into(), vec![Event::Accept(quest)])),
            1 if have >= need => {
                self.say(QUESTS[quest].done);
                self.events.push_back(Event::Reward(quest));
            }
            1 => self.say(&format!("Any luck?\n{}.", self.goal_line(quest))),
            _ => self.say("Hello again! I still tell everyone about the lamplighter who helped me."),
        }
    }

    fn meet_trial(&mut self) {
        self.mend_all();
        let team = self.trial_team(1);
        let mut words = "I walk these stairs so you don't have to. Care for the Endless Trial? One round after \
            another, as long as your light lasts."
            .to_string();
        if self.trial > 0 {
            words += &format!("\nYour best is {} rounds.", self.trial);
        }
        self.say(&words);
        let question = "Your kin are rested and ready. Begin the trial?";
        self.events.push_back(Event::Ask(question.into(), vec![Event::Fight(Foe::Trial(1), team)]));
    }

    /// A keeper's words and then their battle, wherever they are and whether or not they stand on the map.
    pub fn duel(&mut self, number: usize) {
        let Some(keeper) = keeper(number) else { return };
        if !keeper.intro.is_empty() {
            self.say(&format!("{}: {}", keeper.name, keeper.intro));
        }
        let team = story::duel(number).map_or_else(|| keeper.team.to_vec(), |duel| duel.line_up(self));
        let team = self.rivals(&team);
        self.events.push_back(Event::Fight(Foe::Keeper(number), team));
    }
}
