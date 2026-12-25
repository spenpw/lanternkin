//! What happens in a scene, one thing after another. Anything can queue an `Ev`, and `event` plays the one at the front.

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
pub enum Ev {
    Say(String),
    /// A question, and what follows a yes.
    Ask(String, Vec<Ev>),
    /// Somebody is surprised: where, and the frame.
    Emote(i32, i32, i32),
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
        self.ev.push_back(Ev::Say(words.to_string()));
    }

    /// Plays one event for a frame. Those that take longer put themselves back at the front of the queue.
    pub(super) fn event(&mut self, event: Ev, pad: &Pad) {
        match event {
            Ev::Say(words) => self.open(&words, None),
            Ev::Ask(question, yes) => self.open(&question, Some(yes)),
            Ev::Emote(x, y, frame) if frame < EMOTE => self.ev.push_front(Ev::Emote(x, y, frame + 1)),
            Ev::Wait(frames) if frames > 1 => self.ev.push_front(Ev::Wait(frames - 1)),
            Ev::Emote(..) | Ev::Wait(_) => {}
            Ev::Flag(flag) => self.flags[flag] = true,
            Ev::Do(act) => act(self),

            Ev::Give(item, count) => self.receive_item(item, count),
            Ev::Pay(coins) => {
                self.coins += coins;
                self.synth.sfx(Sfx::Coin);
                self.open(&format!("You received {coins} coins."), None);
            }
            Ev::Charm(charm) => self.receive_charm(charm as usize),
            Ev::Lesson(lesson) => self.lesson_get(lesson),
            Ev::Accept(quest) => {
                self.quests[quest] = (1, 0);
                self.synth.sfx(Sfx::Level);
                self.open(&format!("Favour noted: {}.", QUESTS[quest].name), None);
                self.autosave();
            }
            Ev::Reward(quest) => self.reward(quest),

            Ev::Join(kind, level) => self.join(kind, level),
            Ev::Heal => self.rest(),
            Ev::Light(beacon, frame) => self.light_beacon(beacon, frame),
            Ev::Evolve(kin, frame, form, heartstone) => self.evolve(kin, frame, form, heartstone, pad),
            Ev::Puzzle(act) => self.puzzle_act(act),
            Ev::Skill(act) => self.skill_act(act, pad.hit(Pad::A | Pad::B)),
            Ev::Wheels(act) => self.wheels_act(act),
            Ev::Wood(act) => self.wood_event(act),

            Ev::Fight(foe, team) => {
                self.synth.sfx(Sfx::Alert);
                self.fade_to(Go::Fight(foe, team));
            }
            Ev::Go(map, x, y, dir) => self.fade_to(Go::Warp(map, x, y, dir)),
            Ev::Show(show) => self.fade_to(Go::Show(show)),
            Ev::Play(pastime) => self.fade_to(Go::Play(pastime)),
            Ev::Ending => self.fade_to(Go::Ending),

            Ev::Shop => self.menu.push(Menu::Shop(0)),
            Ev::Lodge => self.menu.push(Menu::Lodge(0, 0)),
            Ev::Market(cart) => self.menu.push(Menu::Market(cart, 0)),
            Ev::Tutor(tutor) => self.menu.push(Menu::Lesson(lessons::Page::Tutor(tutor, 0))),
            Ev::Flame => self.menu.push(Menu::Flame(Reading::choose())),
            Ev::Name(who) => {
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
        self.ev.push_front(Ev::Pay(favour.coins));
        self.ev.push_front(match favour.prize {
            Prize::Item(item, count) => Ev::Give(item, count),
            Prize::Charm(charm) => Ev::Charm(charm),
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
        self.ev.push_front(Ev::Name(place));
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
            self.ev.push_front(Ev::Light(beacon, frame + 1));
        } else if !last {
            let name = ["Moss", "Kiln", "Salt"][beacon];
            let words =
                format!("The {name} Light burns again! Colour floods back, and somewhere nearby the fog lets go.");
            self.open(&words, None);
            if F_BEACON + beacon == flame::F_ABLE {
                self.ev.push_front(Ev::Say(flame::ABLE.into()));
            }
            self.autosave();
        }
    }
}
