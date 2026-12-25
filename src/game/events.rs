//! What happens in a scene, one thing after another. Anything can queue an `Ev`, and `event` plays the one at the front.

use crate::battle::Foe;
use crate::data::{a, Goal, Prize, CHARMS, ITEMS, QUESTS};
use crate::engine::audio::Sfx;
use crate::engine::pad::Pad;
use crate::engine::rng::Rng;
use crate::features::flame::Reading;
use crate::features::names::Naming;
use crate::features::{bicycle, candlewood, flame, lessons, names, puzzle, skills};
use crate::game::{Game, Go};
use crate::kin::Kin;
use crate::menus::Menu;
use crate::story::Show;
use crate::world::maps::F_BEACON;

pub enum Ev {
    Say(String),
    Ask(String, Vec<Ev>),
    Emote(i32, i32, i32),
    Fight(Foe, Vec<Kin>),
    Flag(usize),
    Give(usize, i32),
    Pay(i32),
    Join(u16, u8),
    Heal,
    Light(usize, i32),
    Shop,
    Lodge,
    /// Party slot, frame, new form, and whether a heartstone did it.
    Evolve(usize, i32, u16, bool),
    Accept(usize),
    Reward(usize),
    Charm(u8),
    Puzzle(puzzle::Act),
    Skill(skills::Act),
    Ending,
    /// Stand still for this many frames.
    Wait(i32),
    /// Fade out and wake up elsewhere: map, x, y, facing.
    Go(usize, i32, i32, u8),
    /// Anything else. Not for results: see `Game::to_save`.
    Do(fn(&mut Game)),
    /// A full-screen scene.
    Show(&'static Show),
    /// Start a pastime, or browse a market cart.
    Play(usize),
    Market(usize),
    /// Receive a lesson, or see what a tutor teaches.
    Lesson(usize),
    Tutor(usize),
    /// Offer to name a kin that has just joined.
    Name(names::Who),
    /// Choose a kin whose flame the lantern folder will read.
    Flame,
    Wheels(bicycle::Act),
    /// Something the keeper of Candlewood offers.
    Wood(candlewood::Act),
}

/// A kin that joins as part of the story, so none of its gifts is poor.
pub(super) fn newcomer(sp: u16, l: u8, rng: &mut Rng) -> Kin {
    let mut k = Kin::wild(sp, l, rng);
    for g in &mut k.gift {
        *g = (*g).max(6);
    }
    k.hp = k.max_hp();
    k
}

impl Game {
    pub fn say(&mut self, s: &str) {
        self.ev.push_back(Ev::Say(s.to_string()));
    }

    pub(super) fn event(&mut self, e: Ev, p: &Pad) {
        match e {
            Ev::Say(s) => self.open(&s, None),
            Ev::Ask(s, v) => self.open(&s, Some(v)),
            Ev::Emote(x, y, t) => {
                if t < 36 {
                    self.ev.push_front(Ev::Emote(x, y, t + 1))
                }
            }
            Ev::Fight(f, k) => {
                self.synth.sfx(Sfx::Alert);
                self.fade_to(Go::Fight(f, k))
            }
            Ev::Flag(f) => self.flags[f] = true,
            Ev::Give(it, n) => {
                self.bag[it] = (self.bag[it] + n).min(99);
                self.synth.sfx(Sfx::Level);
                self.open(
                    &if n == 1 {
                        format!("You found {}!", a(ITEMS[it].name))
                    } else {
                        format!("You found {n} {}s!", ITEMS[it].name)
                    },
                    None,
                );
            }
            Ev::Pay(n) => {
                self.coins += n;
                self.synth.sfx(Sfx::Coin);
                self.open(&format!("You received {n} coins."), None);
            }
            Ev::Join(sp, l) => {
                let k = newcomer(sp, l, &mut self.rng);
                (self.seen[sp as usize], self.friend[sp as usize]) = (true, true);
                self.synth.sfx(Sfx::Catch);
                if self.party.is_empty() && self.lodge.is_empty() && matches!(sp, 0 | 2 | 4) {
                    self.story.first = Some(sp);
                }
                let n = k.name();
                let lodge = self.party.len() >= 6;
                if lodge {
                    self.lodge.push(k)
                } else {
                    self.party.push(k)
                }
                self.ev.push_front(Ev::Name((lodge, if lodge { self.lodge.len() } else { self.party.len() } - 1)));
                self.open(&format!("{n} joined you!"), None);
                self.autosave();
            }
            Ev::Heal => {
                for k in &mut self.party {
                    k.heal_full();
                }
                self.home = (self.map, self.x, self.y);
                self.synth.sfx(Sfx::Heal);
                if !self.party.is_empty() {
                    self.open("Everyone is rested and glowing.", None);
                    self.autosave();
                }
            }
            Ev::Light(n, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Beacon);
                }
                if t == 60 && n < 3 {
                    self.flags[F_BEACON + n] = true;
                }
                if t < 130 {
                    self.ev.push_front(Ev::Light(n, t + 1));
                } else if n < 3 {
                    self.open(
                        &format!(
                            "The {} Light burns again! Colour floods back, and somewhere nearby the fog lets go.",
                            ["Moss", "Kiln", "Salt"][n]
                        ),
                        None,
                    );
                    if F_BEACON + n == flame::F_ABLE {
                        self.ev.push_front(Ev::Say(flame::ABLE.into()));
                    }
                    self.autosave();
                }
            }
            Ev::Shop => self.menu.push(Menu::Shop(0)),
            Ev::Lodge => self.menu.push(Menu::Lodge(0, 0)),
            Ev::Accept(q) => {
                self.quests[q] = (1, 0);
                self.synth.sfx(Sfx::Level);
                self.open(&format!("Favour noted: {}.", QUESTS[q].name), None);
                self.autosave();
            }
            Ev::Reward(q) => {
                self.quests[q].0 = 2;
                if let Goal::Bring(m, n) = QUESTS[q].goal {
                    self.mats[m] = (self.mats[m] - n).max(0);
                }
                self.ev.push_front(Ev::Pay(QUESTS[q].coins));
                self.ev.push_front(match QUESTS[q].prize {
                    Prize::Item(i, n) => Ev::Give(i, n),
                    Prize::Charm(c) => Ev::Charm(c),
                });
                self.autosave();
            }
            Ev::Charm(c) => {
                self.charms[c as usize] = (self.charms[c as usize] + 1).min(99);
                self.synth.sfx(Sfx::Level);
                self.open(
                    &format!(
                        "You received {}! {}\nGive it to a kin from the Kin menu.",
                        a(CHARMS[c as usize].name),
                        CHARMS[c as usize].desc
                    ),
                    None,
                );
            }
            Ev::Evolve(i, t, to, stone) => {
                if i >= self.party.len() {
                    return;
                }
                if !stone && (30..150).contains(&t) && p.hit(Pad::B) {
                    self.synth.sfx(Sfx::Back);
                    return self.open(
                        &format!(
                            "{} settled back down. It can always try again after its next level.",
                            self.party[i].name()
                        ),
                        None,
                    );
                }
                if t == 0 {
                    self.synth.sfx(Sfx::Flicker);
                }
                if t == 150 {
                    let k = &mut self.party[i];
                    {
                        let (old, hp) = (k.name(), k.max_hp());
                        let knew = k.known();
                        k.sp = to;
                        k.keep(&knew);
                        k.hp += k.max_hp() - hp;
                        let new = k.species().name;
                        (self.seen[to as usize], self.friend[to as usize]) = (true, true);
                        self.synth.sfx(Sfx::Catch);
                        self.toast = (0, format!("{old} blazed up into {new}!"));
                        for (q, s) in QUESTS.iter().zip(&mut self.quests) {
                            if matches!(q.goal, Goal::Blaze(_)) && s.0 == 1 {
                                s.1 += 1;
                            }
                        }
                    }
                }
                if t > 200 && (p.hit(Pad::A) || t > 420) {
                    self.autosave();
                    return;
                }
                self.ev.push_front(Ev::Evolve(i, t + 1, to, stone));
            }
            Ev::Puzzle(a) => self.puzzle_act(a),
            Ev::Skill(a) => self.skill_act(a, p.hit(Pad::A | Pad::B)),
            Ev::Wheels(a) => self.wheels_act(a),
            Ev::Ending => self.fade_to(Go::Ending),
            Ev::Wait(n) => {
                if n > 1 {
                    self.ev.push_front(Ev::Wait(n - 1))
                }
            }
            Ev::Go(m, x, y, d) => self.fade_to(Go::Warp(m, x, y, d)),
            Ev::Do(f) => f(self),
            Ev::Show(s) => self.fade_to(Go::Show(s)),
            Ev::Play(n) => self.fade_to(Go::Play(n)),
            Ev::Wood(a) => self.wood_event(a),
            Ev::Market(i) => self.menu.push(Menu::Market(i, 0)),
            Ev::Lesson(i) => self.lesson_get(i),
            Ev::Tutor(i) => self.menu.push(Menu::Lesson(lessons::Page::Tutor(i, 0))),
            Ev::Flame => self.menu.push(Menu::Flame(Reading::choose())),
            Ev::Name(w) => {
                if let Some(k) = self.whose(w) {
                    let n = Naming::new(w, k, true, self.reads_flames());
                    self.menu.push(Menu::Name(n));
                }
            }
        }
    }
}
