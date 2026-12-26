//! The Warming House in Wickhollow: two kin may sit by its fire for as long as you like. If they get on, there is a
//! glowing egg after a while. It hatches as you carry it, and the baby takes after both of them.
//!
//! Whoever sits by the fire still rests in the lodge (`Game::lodge`), with `Kin::by_fire` set, so nothing here can lose
//! anybody. `egg` has the rules of who gets on and what a baby takes from whom, and `art` draws it all.
mod art;
mod egg;
use super::{Feature, Page};
use crate::data::look;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::pad::Pad;
use crate::game::{Event, Figure, Game};
use crate::kin::Kin;
use crate::menus::{choose, Menu, Turn};
use crate::world::maps::{Entity::*, *};
pub(crate) use art::{draw_list, HATCHING};
pub use egg::Egg;

pub static FEATURE: Feature = Feature {
    maps: &[WARMING_HOUSE],
    pages: &[Page {
        title: "Glowing egg",
        open: |g| g.nursery.egg.is_some(),
        draw: art::draw_page,
        keys: |_, _| {},
    }],
    save: |g| {
        let mut lines = String::new();
        let seats: Vec<String> = g.fireside().map(|(place, _)| format!(" {place}")).collect();
        if !seats.is_empty() {
            lines += &format!("fireside {}{}\n", g.nursery.waited, seats.concat());
        }
        if let Some(egg) = &g.nursery.egg {
            lines += &egg.to_save();
        }
        lines
    },
    load: |g, key, numbers| match (key, numbers) {
        ("fireside", [waited, seats @ ..]) => {
            g.nursery.waited = (*waited).clamp(0, egg::COMES);
            g.nursery.seats = seats.iter().take(SEATS).map(|seat| *seat as usize).collect();
        }
        ("egg", numbers) => g.nursery.egg = Egg::load(numbers),
        _ => {}
    },
    forget: |g| g.nursery = Nursery::default(),
    // By now everybody is back in the lodge.
    loaded: |g| {
        for seat in std::mem::take(&mut g.nursery.seats) {
            if let Some(kin) = g.lodge.get_mut(seat) {
                kin.by_fire = true;
            }
        }
    },
    time: Game::warm_up,
    strolled: Game::hatch,
    beckons: |g, x, y| g.egg_waits() && matches!(g.this_map().ent(x, y), Some(Actor(..))) && g.map == WARMHOUSE,
    blocks: |g, x, y| g.sitting_at((x, y)).is_some(),
    poke: |g, x, y| {
        let words = g.sitting_at((x, y)).map(|kin| format!("{} is dozing by the fire, warm through.", kin.name()));
        if let Some(words) = &words {
            g.say(words);
        }
        words.is_some()
    },
    stand: |g, figures| {
        for (spot, turned) in SPOTS.into_iter().zip([false, true]) {
            if let Some(kin) = g.sitting_at(spot) {
                let (kind, gild) = (kin.kind as usize, kin.gild);
                figures.push(Figure::own(spot.0, spot.1, move |g, t| {
                    art::draw_guest(&mut g.canvas, kind, gild, turned, t)
                }));
            }
        }
        if g.map == WARMHOUSE && g.egg_waits() {
            figures.push(Figure::own(BASKET.0, BASKET.1, |g, t| art::draw_basket(&mut g.canvas, t)));
        }
    },
    ..Feature::PLAIN
};

const SEATS: usize = 2;
/// Where the two of them sit, and where an egg is put to keep warm.
const SPOTS: [(i32, i32); SEATS] = [(5, 3), (8, 3)];
const BASKET: (i32, i32) = (6, 3);

const WARMING_HOUSE: Map = Map {
    name: "The Warming House",
    biome: Biome::Indoor,
    tune: Tune::Town,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "||||||||||||||",
        "|kk___hh___bb|",
        "|__________bb|",
        "|____rrrr____|",
        "|__2_rrrr____|",
        "|____rrrr__tt|",
        "|p_________tt|",
        "||||||1|||||||",
    ],
    entities: &[
        ('1', 'x', Warp(WICK, '9', DOWN)),
        ('2', '_', Actor(look::wear(look::BUN, [0xe8e4f0, 0xc8683f, 0xd8a078, 0x5a4a40]), RIGHT, dorrit)),
    ],
};

#[derive(Default)]
pub struct Nursery {
    /// Steps since these two sat down, or since their last egg.
    waited: i32,
    /// The egg the player carries.
    egg: Option<Egg>,
    /// Whoever has just hatched: at the lodge or in the party, and where. Not saved.
    hatchling: Option<(bool, usize)>,
    /// Places in the lodge, between reading a save and settling in. Not saved.
    seats: Vec<usize>,
}

impl Game {
    /// Whoever sits by the fire, with their places in the lodge.
    fn fireside(&self) -> impl Iterator<Item = (usize, &Kin)> {
        self.lodge.iter().enumerate().filter(|(_, kin)| kin.by_fire)
    }

    fn sitting_at(&self, spot: (i32, i32)) -> Option<&Kin> {
        let seat = SPOTS.iter().position(|s| *s == spot).filter(|_| self.map == WARMHOUSE)?;
        self.fireside().nth(seat).map(|(_, kin)| kin)
    }

    /// The two of them, if both seats are taken.
    fn couple(&self) -> Option<(&Kin, &Kin)> {
        let mut guests = self.fireside().map(|(_, kin)| kin);
        Some((guests.next()?, guests.next()?))
    }

    fn egg_waits(&self) -> bool {
        self.nursery.waited >= egg::COMES && self.couple().is_some_and(|(a, b)| egg::get_on(a, b))
    }

    /// Time goes by for the two at the fire, and for the egg in the player's coat.
    fn warm_up(&mut self, steps: i32) {
        if let Some(egg) = &mut self.nursery.egg {
            egg.left = (egg.left - steps).max(0);
        }
        let waiting = self.egg_waits();
        if self.couple().is_some_and(|(a, b)| egg::get_on(a, b)) {
            self.nursery.waited = (self.nursery.waited + steps).min(egg::COMES);
        }
        if !waiting && self.egg_waits() && self.toast.0 == 0 {
            self.toast = (200, "Something glows in the Warming House!".into());
        }
    }

    /// The egg opens on the road, wherever the player happens to be. True if it does.
    fn hatch(&mut self) -> bool {
        let Some(egg) = self.nursery.egg.take_if(|egg| egg.left == 0) else {
            return false;
        };
        let kin = egg.open();
        let kind = kin.kind as usize;
        let new = !self.friend[kind];
        (self.seen[kind], self.friend[kind]) = (true, true);
        self.nursery.hatchling = Some(self.take_in(kin));
        self.say("Something moves inside your coat. The egg is getting very bright...");
        self.events.push_back(Event::Show(&HATCHING));
        self.events.push_back(Event::Do(Game::meet_hatchling));
        if new {
            super::hooks::befriended(self);
        }
        self.autosave();
        true
    }

    /// Who has just hatched.
    fn hatchling(&self) -> Option<&Kin> {
        let (at_lodge, place) = self.nursery.hatchling?;
        if at_lodge { &self.lodge } else { &self.party }.get(place)
    }

    fn meet_hatchling(&mut self) {
        let Some(kin) = self.hatchling() else { return };
        let mut words = format!("{} hatched!", kin.name());
        if let Some(id) = kin.taught.first() {
            words += &format!(
                " It already knows {}. Somebody by the fire must have shown it.",
                crate::data::MOVES[*id as usize].name
            );
        }
        self.synth.sfx(Sfx::Catch);
        self.say(&words);
        if let Some(place) = self.nursery.hatchling.take() {
            if place.0 {
                self.say("Your party is full, so it has gone to rest at the kin lodge.");
            }
            self.events.push_back(Event::Name(place));
        }
    }

    // ------------------------------------------------------------------------ choosing who sits down
    /// Everybody who could sit down: the party, then the lodge.
    fn everyone(&self) -> impl Iterator<Item = &Kin> {
        self.party.iter().chain(&self.lodge)
    }

    fn open_fireside(&mut self) {
        self.menu.push(Menu::Fireside(0));
    }

    /// One frame of the list.
    pub(crate) fn choose_guests(&mut self, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
        turn.moved = choose(cursor, self.everyone().count(), pad);
        if pad.hit(Pad::A) {
            let done = self.seat(*cursor);
            self.synth.sfx(if done { Sfx::Ok } else { Sfx::Bump });
        }
        *cursor = (*cursor).min(self.everyone().count().max(1) - 1);
    }

    /// Sits somebody down, or lets them get up. False if that isn't possible.
    fn seat(&mut self, place: usize) -> bool {
        let taken = self.fireside().count();
        if let Some(resting) = place.checked_sub(self.party.len()) {
            let Some(kin) = self.lodge.get_mut(resting) else { return false };
            if !kin.by_fire && taken == SEATS {
                return false;
            }
            kin.by_fire = !kin.by_fire;
        } else {
            // Somebody who can still fight has to stay in the party.
            let others = self.party.iter().enumerate().any(|(i, kin)| i != place && kin.alive());
            if taken == SEATS || !others {
                return false;
            }
            let mut kin = self.party.remove(place);
            kin.by_fire = true;
            self.lodge.push(kin);
        }
        self.nursery.waited = 0;
        true
    }
}

/// Dorrit, who keeps the fire in.
fn dorrit(g: &mut Game, _: (i32, i32)) {
    if g.egg_waits() {
        return give_egg(g);
    }
    if let Some(egg) = &g.nursery.egg {
        let words = egg.feels();
        g.say(&format!("Dorrit: Let me see that egg of yours. {words}"));
    }
    let words = match (g.couple(), g.fireside().count()) {
        (Some((a, b)), _) if egg::get_on(a, b) => {
            format!("{} and {} get on beautifully. Take a walk, and see what's here when you're back.", a.name(), b.name())
        }
        (Some((a, b)), _) => format!(
            "{} and {} are very polite to each other, and that's all. I'd try two that have a type in common.",
            a.name(),
            b.name()
        ),
        (None, 1) => "Your friend is snug, but there's a seat free. It's nicer with two.".into(),
        _ => "I keep the fire in, so that kin can sit and get warm. When two of them get on, we sometimes find a glowing \
            egg in the ashes. Nobody knows how. We don't ask."
            .into(),
    };
    g.say(&format!("Dorrit: {words}"));
    if g.everyone().count() > 1 {
        g.events
            .push_back(Event::Ask("Choose who sits by the fire?".into(), vec![Event::Do(Game::open_fireside)]));
    }
}

fn give_egg(g: &mut Game) {
    if g.nursery.egg.is_some() {
        return g
            .say("Dorrit: There's another egg here! I'll keep it warm until yours has hatched. One coat, one egg.");
    }
    let mut rng = g.rng.clone();
    let Some((a, b)) = g.couple() else { return };
    let names = (a.name(), b.name());
    let egg = Egg::of(a, b, &mut rng);
    (g.rng, g.nursery.egg, g.nursery.waited) = (rng, Some(egg), 0);
    g.synth.sfx(Sfx::Level);
    g.say(&format!(
        "Dorrit: There you are! Look what was in the ashes this morning, right between {} and {}.",
        names.0, names.1
    ));
    g.say("You put the glowing egg inside your coat.");
    g.say("Dorrit: Keep it by your lantern and keep walking. They like the swaying. Your journal can tell you how it's doing.");
    g.autosave();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::gfx::has_glyph;

    fn hosting(guests: &[u16]) -> Game {
        let mut g = Game::new(5, None);
        g.flags[F_START] = true;
        g.map = WICK;
        g.party = [10].iter().chain(guests).map(|kind| Kin::new(*kind, 12)).collect();
        guests.iter().for_each(|_| assert!(g.seat(1)));
        g
    }

    fn again(g: &Game) -> Game {
        Game::new(2, Some(&g.to_save()))
    }

    #[test]
    fn an_egg_comes_is_carried_and_hatches() {
        let mut g = hosting(&[74, 38]);
        assert_eq!((g.party.len(), g.lodge.len(), g.fireside().count()), (1, 2, 2));
        g.warm_up(egg::COMES - 1);
        assert!(!g.egg_waits());
        g = again(&g);
        g.warm_up(1);
        assert!(g.egg_waits() && again(&g).egg_waits());
        dorrit(&mut g, (0, 0));
        let egg = g.nursery.egg.clone().expect("an egg");
        assert!([74, 38].contains(&egg.kind) && !g.egg_waits());
        g = again(&g);
        assert_eq!(g.nursery.egg.as_ref(), Some(&egg));
        assert!(!g.hatch());
        g.warm_up(1000);
        assert!(g.hatch() && !g.hatch());
        // Closing the game during the scene keeps the baby and doesn't bring the egg back.
        let h = again(&g);
        assert_eq!((h.party.len(), h.party[1].kind, h.nursery.egg.is_none()), (2, egg.kind, true));
        assert_eq!(h.party[1].taught, g.party[1].taught);
        assert_eq!(h.fireside().count(), 2);
    }

    #[test]
    fn nothing_comes_of_two_who_do_not_get_on() {
        for guests in [&[74, 10][..], &[74], &[]] {
            let mut g = hosting(guests);
            g.warm_up(5000);
            assert!(!g.egg_waits(), "{guests:?}");
        }
    }

    #[test]
    fn seats_are_few_and_somebody_always_travels() {
        let mut g = hosting(&[74, 38, 76][..2]);
        assert!(!g.seat(0), "the last of the party must stay");
        g.lodge.push(Kin::new(76, 12));
        assert!(!g.seat(3), "both seats are taken");
        g.warm_up(100);
        assert!(g.seat(1) && g.fireside().count() == 1 && g.nursery.waited == 0);
        assert!(g.seat(3) && g.fireside().count() == 2);
        assert_eq!((g.party.len(), g.lodge.len()), (1, 3));
    }

    #[test]
    fn a_full_party_sends_the_baby_to_the_lodge() {
        let mut g = hosting(&[74, 38]);
        (0..5).for_each(|_| g.party.push(Kin::new(10, 9)));
        g.warm_up(egg::COMES);
        give_egg(&mut g);
        g.warm_up(1000);
        assert!(g.hatch());
        assert_eq!((g.party.len(), g.lodge.len(), g.fireside().count()), (6, 3, 2));
        assert!(g.nursery.hatchling == Some((true, 2)) && WARMING_HOUSE.name.chars().all(has_glyph));
    }
}
