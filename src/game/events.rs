//! What happens in a scene, one thing after another. Anything can queue an `Event`, and `event` plays the one at the front.

use crate::battle::Foe;
use crate::data::FIRST_KIN;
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

/// One thing that happens. Whatever is decided by these but not yet shown still gets into the save: see `Game::to_save`.
pub enum Event {
    Say(String),
    /// A question, and what follows a yes.
    Ask(String, Vec<Event>),
    /// The same, for what nobody should agree to by accident: the cursor starts on no.
    Offer(String, Vec<Event>),
    /// Somebody is surprised: where, and the frame.
    Emote(i32, i32, i32),
    /// Whoever noticed the player walks over.
    Approach,
    Fight(Foe, Vec<Kin>),
    Flag(usize),
    /// An item, and how many.
    Give(usize, i32),
    Pay(i32),
    /// A kin of this species and level travels along from now on.
    Join(u16, u8),
    /// A rest at a hearth.
    Heal,
    /// A beacon catches: which one, and the frame.
    Light(usize, i32),
    Shop,
    Lodge,
    /// Party slot, frame, new form, and whether a heartstone did it.
    Evolve(usize, i32, u16, bool),
    /// A favour, by number: taken on, or done.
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

/// How good the gifts of a kin that joins as part of the story are, at the least.
const STORY_GIFT: u8 = 6;
/// Frames that somebody's surprise shows for.
const EMOTE: i32 = 36;
/// The frame on which a beacon's colour comes back, and the one on which it has finished lighting.
const LIT: i32 = 60;
const LIGHT: i32 = 130;

/// A kin that joins as part of the story, so none of its gifts is poor.
pub(super) fn newcomer(kind: u16, level: u8, rng: &mut Rng) -> Kin {
    Kin::wild(kind, level, rng).gifted(STORY_GIFT)
}

impl Game {
    pub fn say(&mut self, words: &str) {
        self.events.push_back(Event::Say(words.to_string()));
    }

    /// Plays one event for a frame. Those that take longer put themselves back at the front of the queue.
    pub(super) fn event(&mut self, event: Event, pad: &Pad) {
        match event {
            Event::Say(words) => self.open(&words, None),
            Event::Ask(question, yes) => self.open(&question, Some(yes)),
            Event::Offer(question, yes) => {
                self.open(&question, Some(yes));
                self.doubt();
            }
            Event::Emote(x, y, frame) if frame < EMOTE => self.events.push_front(Event::Emote(x, y, frame + 1)),
            Event::Wait(frames) if frames > 1 => self.events.push_front(Event::Wait(frames - 1)),
            Event::Emote(..) | Event::Wait(_) => {}
            Event::Approach => {
                if !self.approach() {
                    self.events.push_front(Event::Approach);
                }
            }
            Event::Flag(flag) => self.flags[flag] = true,
            Event::Do(act) => act(self),

            Event::Give(item, count) => self.receive_item(item, count),
            Event::Pay(coins) => {
                self.coins += coins;
                self.synth.sfx(Sfx::Coin);
                self.open(&format!("You received {coins} coins."), None);
            }
            Event::Charm(charm) => self.receive_charm(charm as usize),
            Event::Lesson(lesson) => self.lesson_get(lesson),
            Event::Accept(quest) => {
                self.quests[quest] = (1, 0);
                self.synth.sfx(Sfx::Level);
                self.open(&format!("Favour noted: {}.", QUESTS[quest].name), None);
                self.autosave();
            }
            Event::Reward(quest) => self.reward(quest),

            Event::Join(kind, level) => self.join(kind, level),
            Event::Heal => self.rest(),
            Event::Light(beacon, frame) => self.light_beacon(beacon, frame),
            Event::Evolve(kin, frame, form, heartstone) => self.evolve(kin, frame, form, heartstone, pad),
            Event::Puzzle(act) => self.puzzle_act(act),
            Event::Skill(act) => self.skill_act(act, pad.hit(Pad::A | Pad::B)),
            Event::Wheels(act) => self.wheels_act(act),
            Event::Wood(act) => self.wood_event(act),

            Event::Fight(foe, team) => {
                self.synth.sfx(Sfx::Alert);
                self.fade_to(Go::Fight(foe, team));
            }
            Event::Go(map, x, y, dir) => self.fade_to(Go::Warp(map, x, y, dir)),
            Event::Show(show) => self.fade_to(Go::Show(show)),
            Event::Play(pastime) => self.fade_to(Go::Play(pastime)),
            Event::Ending => self.fade_to(Go::Ending),

            Event::Shop => self.menu.push(Menu::Shop(0)),
            Event::Lodge => self.menu.push(Menu::Lodge(0, 0)),
            Event::Market(cart) => self.menu.push(Menu::Market(cart, 0)),
            Event::Tutor(tutor) => self.menu.push(Menu::Lesson(lessons::Page::Tutor(tutor, 0))),
            Event::Flame => self.menu.push(Menu::Flame(Reading::choose())),
            Event::Name(who) => {
                if let Some(kin) = self.whose(who) {
                    let naming = Naming::new(who, kin, true, self.reads_flames());
                    self.menu.push(Menu::Name(naming));
                }
            }
        }
    }

    fn receive_item(&mut self, item: usize, count: i32) {
        self.bag[item] = (self.bag[item] + count).min(99);
        self.synth.sfx(Sfx::Level);
        let name = ITEMS[item].name;
        let words = if count == 1 {
            format!("You found {}!", a(name))
        } else {
            format!("You found {count} {name}s!")
        };
        self.open(&words, None);
    }

    fn receive_charm(&mut self, charm: usize) {
        self.charms[charm] = (self.charms[charm] + 1).min(99);
        self.synth.sfx(Sfx::Level);
        let about = &CHARMS[charm];
        let words = format!("You received {}! {}\nGive it to a kin from the Kin menu.", a(about.name), about.desc);
        self.open(&words, None);
    }

    /// A favour is handed in: materials go, and coins and a prize come.
    fn reward(&mut self, quest: usize) {
        let favour = &QUESTS[quest];
        self.quests[quest].0 = 2;
        if let Goal::Bring(mat, count) = favour.goal {
            self.mats[mat] = (self.mats[mat] - count).max(0);
        }
        self.events.push_front(Event::Pay(favour.coins));
        self.events.push_front(match favour.prize {
            Prize::Item(item, count) => Event::Give(item, count),
            Prize::Charm(charm) => Event::Charm(charm),
        });
        self.autosave();
    }

    fn join(&mut self, kind: u16, level: u8) {
        let kin = newcomer(kind, level, &mut self.rng);
        (self.seen[kind as usize], self.friend[kind as usize]) = (true, true);
        self.synth.sfx(Sfx::Catch);
        if self.party.is_empty() && self.lodge.is_empty() && FIRST_KIN.contains(&kind) {
            self.story.first = Some(kind);
        }
        let name = kin.name();
        let place = self.take_in(kin);
        self.events.push_front(Event::Name(place));
        self.open(&format!("{name} joined you!"), None);
        self.autosave();
    }

    /// A rest at a hearth, which is home from now on.
    fn rest(&mut self) {
        self.mend_all();
        self.home = (self.map, self.x, self.y);
        self.synth.sfx(Sfx::Heal);
        if !self.party.is_empty() {
            self.open("Everyone is rested and glowing.", None);
            self.autosave();
        }
    }

    /// One frame of a beacon catching. The last light, at the top of the tower, has words of its own.
    fn light_beacon(&mut self, beacon: usize, frame: i32) {
        let last = beacon == 3;
        match frame {
            0 => self.synth.sfx(Sfx::Beacon),
            LIT if !last => self.flags[F_BEACON + beacon] = true,
            _ => {}
        }
        if frame < LIGHT {
            self.events.push_front(Event::Light(beacon, frame + 1));
        } else if !last {
            let name = ["Moss", "Kiln", "Salt"][beacon];
            let words =
                format!("The {name} Light burns again! Colour floods back, and somewhere nearby the fog lets go.");
            self.open(&words, None);
            if F_BEACON + beacon == flame::F_ABLE {
                self.events.push_front(Event::Say(flame::ABLE.into()));
            }
            self.autosave();
        }
    }
}
