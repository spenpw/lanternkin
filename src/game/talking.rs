//! A was pressed: who or what is there, and what do they say?

use crate::battle::Foe;
use crate::data::{a, keeper, QUESTS, SPECIES};
use crate::features::{lessons, puzzle, village};
use crate::game::{Ev, Game};
use crate::kin::Kin;
use crate::story;
use crate::world::maps::{delta, item_flag, Ent, F_BEACON, F_START};

impl Game {
    pub(super) fn interact(&mut self) {
        let (dx, dy) = delta(self.dir);
        let (x, y) = (self.x + dx, self.y + dy);
        // What the road needs comes before any scene: a skill still to learn, or a kin to lend.
        if self.offers(x, y) && self.field_skill(x, y) {
            return;
        }
        if story::poke(self, x, y) {
            return;
        }
        if self.puzzle.solid(x, y) {
            return self.poke(x, y);
        }
        if self.wood_meet(x, y) {
            return;
        }
        if let Some(s) = lessons::at(self.map, x, y, &self.lessons) {
            return self.lesson_meet(s);
        }
        if self.wheel_talk(x, y) {
            return;
        }
        if self.field_skill(x, y) {
            return;
        }
        let m = self.m();
        let tile = self.tile(self.map, x, y);
        // A thing that lies flat can be looked at too.
        let ent = self.here(self.map, x, y).filter(|e| self.present(e) || matches!(e, Ent::Thing(_)));
        // Talk across shop counters.
        let (x, y) = if ent.is_none() && tile == 'c' { (x + dx, y + dy) } else { (x, y) };
        let ent = ent.or_else(|| if tile == 'c' { self.here(self.map, x, y) } else { None });
        let Some(e) = ent else {
            match tile {
                'h' => {
                    self.say("The hearth is warm. You and your kin rest a while.");
                    self.ev.push_back(Ev::Heal);
                }
                'k' => self.say("Rows of well-loved books. One is titled 'Moths: A Defence'."),
                '~' => self.say("The water is cold and clear."),
                'L' => self.say("A lamp post. It hums a little when you stand close."),
                _ => self.ring(),
            }
            return;
        };
        if self.lesson_gift(e) {
            return;
        }
        // Someone from the old story with something new to say.
        if let (Some(s), Ent::Npc(..) | Ent::Later(..) | Ent::Sign(_)) =
            (story::line(self.map, m.raw(x, y), &self.flags), e)
        {
            return self.say(s);
        }
        match *e {
            Ent::Npc(_, _, talk) | Ent::Later(_, _, _, talk) => {
                let s = talk.iter().rev().find(|t| self.flags[t.0]).map_or("...", |t| t.1);
                self.say(s);
                if self.hears_gossip(x, y) {
                    if let Some(s) = self.gossip() {
                        self.say(&s);
                    }
                }
                self.folder();
            }
            Ent::Sign(s) => self.say(s),
            Ent::Fog(f) => self.say(if f == F_START {
                "The Hush lies thick on the road. You'd need a kin's light to get through."
            } else {
                match f {
                    f if keeper(f).is_some() => {
                        return self.say(&format!(
                            "A bank of fog hangs here, listening. It's waiting to hear that you've bested {}.",
                            keeper(f).map_or("someone", |k| k.name)
                        ))
                    }
                    F_BEACON => "A wall of cold fog. It won't part until the Moss Light burns again.",
                    82 => "A wall of cold fog. It won't part until the Kiln Light burns again.",
                    _ => "A wall of cold fog. It won't part until the Salt Light burns again.",
                }
            }),
            Ent::Item(i, it, n) => {
                self.ev.push_back(Ev::Flag(item_flag(i)));
                self.ev.push_back(Ev::Give(it, n));
            }
            Ent::Keeper(k, _) => {
                let Some(kp) = keeper(k) else { return };
                if self.rematch_ask(k) {
                } else if self.flags[k] {
                    self.say(&format!(
                        "{}: {}",
                        kp.name,
                        story::line(self.map, m.raw(x, y), &self.flags).unwrap_or(kp.after)
                    ))
                } else if let Some(s) = story::waits(k, &self.flags) {
                    self.say(&format!("{}: {s}", kp.name))
                } else if self.party.iter().any(|k| k.alive()) {
                    self.duel(k)
                }
            }
            Ent::Mist(_, s) => self.say(s),
            Ent::Actor(_, _, f) => f(self, (x, y)),
            Ent::Thing(t) => (t.act)(self, (x, y)),
            Ent::Beacon(n) => {
                self.say(if self.flags[F_BEACON + n] {
                    "The beacon burns steadily. Moths and small kin circle the glow."
                } else {
                    "The great brazier is cold and wet with fog."
                });
                self.say(puzzle::BEACON_STONES[n])
            }
            Ent::Host(_) => {
                self.say("Welcome to the hearth! Come in, sit down, get warm.");
                if let Some(s) = self.gossip() {
                    self.say(&s);
                }
                self.ev.push_back(Ev::Heal);
                if !self.lodge.is_empty() || self.party.len() > 1 {
                    self.ev
                        .push_back(Ev::Ask("Would you like to visit the kin lodge out back?".into(), vec![Ev::Lodge]));
                }
            }
            Ent::Shop(_) => {
                self.say("Lamp oil, honey, lanterns! What'll it be?");
                self.ev.push_back(Ev::Shop);
            }
            Ent::Starter(sp) => {
                let s = &SPECIES[sp as usize];
                self.ev.push_back(Ev::Ask(
                    format!(
                        "{}, {} kin. {}\nIt looks up at your lantern. Travel together?",
                        s.name,
                        a(s.ty.name()),
                        s.note
                    ),
                    vec![
                        Ev::Flag(F_START),
                        Ev::Join(sp, 5),
                        Ev::Say(
                            "The other two curl up by Nana's hearth, quite content.\n\
                            Nana Tallow: What a pair you make! Now, bouts. The dots by a kin's name are its Focus. \
                            Strong moves spend it, and every turn brings a little back. Brace to gather more.\n\
                            Go north through Fernway to Mossmere. Find Warden Brindle, and wake the Moss Light. I'll \
                            keep the fire in."
                                .into(),
                        ),
                    ],
                ));
            }
            Ent::Boss => {
                self.say("The great lamp is dark. The fog in the room breathes in...\n...and turns to look at you.");
                let team = self.rivals(&[(24, 24)]);
                self.ev.push_back(Ev::Fight(Foe::Boss, team));
            }
            Ent::Guardian(sp, l, f) => {
                if !self.party.iter().any(|k| k.alive()) {
                    return;
                }
                self.say(&format!("{} looks up. It doesn't seem afraid of you at all.", SPECIES[sp as usize].name));
                let mut k = Kin::wild(sp, l, &mut self.rng);
                for g in &mut k.gift {
                    *g = (*g).max(9);
                }
                k.hp = k.max_hp();
                self.ev.push_back(Ev::Fight(Foe::Rare(f), vec![k]));
            }
            Ent::Asker(q, ..) => {
                let (a, b) = self.progress(q);
                match self.quests[q].0 {
                    0 => self.ev.push_back(Ev::Ask(QUESTS[q].ask.into(), vec![Ev::Accept(q)])),
                    1 if a >= b => {
                        self.say(QUESTS[q].done);
                        self.ev.push_back(Ev::Reward(q));
                    }
                    1 => {
                        let s = format!("Any luck?\n{}.", self.goal_line(q));
                        self.say(&s)
                    }
                    _ => self.say("Hello again! I still tell everyone about the lamplighter who helped me."),
                }
            }
            Ent::Trial => {
                for k in &mut self.party {
                    k.heal_full();
                }
                let team = self.trial_team(1);
                self.say(&format!(
                    "I walk these stairs so you don't have to. Care for the Endless Trial? One round after another, \
                    as long as your light lasts.{}",
                    if self.trial > 0 {
                        format!("\nYour best is {} rounds.", self.trial)
                    } else {
                        String::new()
                    }
                ));
                self.ev.push_back(Ev::Ask(
                    "Your kin are rested and ready. Begin the trial?".into(),
                    vec![Ev::Fight(Foe::Trial(1), team)],
                ));
            }
            Ent::Pastime(n, _, _, talk) => {
                self.say(talk.iter().rev().find(|t| self.flags[t.0]).map_or("...", |t| t.1));
                if n == village::RECORDS {
                    let s = self.village.brag();
                    self.say(&s);
                    for (i, (done, charm, s)) in self.village.mastered().into_iter().enumerate() {
                        let f = village::F_KEEPSAKE + i;
                        if done && !self.flags[f] {
                            self.say(s);
                            self.ev.extend([Ev::Flag(f), Ev::Charm(charm)]);
                        }
                    }
                    return;
                }
                if n == village::RACE && !self.party.iter().any(|k| k.alive()) {
                    return self.say("Your kin are worn out, though. Come back when they've had a rest.");
                }
                if !self.flags[village::F_TOLD + n] {
                    self.say(village::TEACH[n]);
                    self.ev.push_back(Ev::Flag(village::F_TOLD + n));
                }
                self.ev.push_back(Ev::Ask(village::ASK[n].into(), vec![Ev::Play(n)]));
            }
            Ent::Stall(i, ..) => {
                if !self.flags[village::F_TOLD + village::MARKET] {
                    self.say(village::TEACH[village::MARKET]);
                    self.ev.push_back(Ev::Flag(village::F_TOLD + village::MARKET));
                }
                self.ev.push_back(Ev::Market(i));
            }
            Ent::Warp(..) | Ent::Piece(_) | Ent::If(..) | Ent::Nook(..) => {}
        }
    }

    /// A keeper's words and then their battle, wherever they are and whether or not they stand on the map.
    pub fn duel(&mut self, k: usize) {
        let Some(kp) = keeper(k) else { return };
        if !kp.intro.is_empty() {
            self.say(&format!("{}: {}", kp.name, kp.intro));
        }
        let team = match story::duel(k) {
            Some(d) => d.line_up(self),
            None => kp.team.to_vec(),
        };
        let team = self.rivals(&team);
        self.ev.push_back(Ev::Fight(Foe::Keeper(k), team));
    }
}
