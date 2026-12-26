//! The Lantern Garden behind Mossmere, where glow berries grow. They ripen as the player walks, and twice as fast by
//! lamplight. A berry can be planted, for more of its kind, or fed to a kin.
//!
//! `berries` has the five kinds and how they look, `pages` the list to plant from and the basket in the journal.
mod berries;
mod pages;
use super::evening::Part;
use super::{Feature, Page};
use crate::data::look;
use crate::engine::audio::{Sfx, Tune};
use crate::game::{Event, Game};
use crate::menus::Menu;
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;
use berries::{draw_bed, draw_plant, stage, Stage, BERRIES, N};
pub(crate) use pages::{draw_seeds, seed_keys};

pub static FEATURE: Feature = Feature {
    maps: &[GARDEN_MAP],
    patches: &[
        Patch::Add(MOSS, &[(21, 18), (22, 18)], '%', ':', Warp(GARDEN, '1', DOWN)),
        Patch::Add(MOSS, &[(20, 17)], 'y', '.', Sign("The Lantern Garden. Please don't blow out the plants.")),
    ],
    pages: &[Page {
        title: "Berry basket",
        open: |g| g.garden.visited != 0,
        draw: pages::draw_basket,
        keys: pages::basket_keys,
    }],
    save: |g| {
        let garden = &g.garden;
        if garden.visited == 0 {
            return String::new();
        }
        let basket: String = garden.basket.iter().map(|count| format!(" {count}")).collect();
        let beds: String = garden.beds.iter().map(|b| format!(" {} {} {}", b.kind, b.grown, b.shone)).collect();
        format!("garden {}{basket}\nbeds{beds}\n", garden.visited)
    },
    load: |g, key, numbers| match (key, numbers) {
        ("garden", [visited, basket @ ..]) => {
            g.garden.visited = (*visited).max(0);
            for (count, saved) in g.garden.basket.iter_mut().zip(basket) {
                *count = (*saved).clamp(0, MOST);
            }
        }
        ("beds", numbers) => {
            for (bed, saved) in g.garden.beds.iter_mut().zip(numbers.chunks_exact(3)) {
                *bed = Bed {
                    kind: saved[0].clamp(-1, N as i32 - 1),
                    grown: saved[1].clamp(0, 9999),
                    shone: saved[2].max(0),
                };
            }
        }
        _ => {}
    },
    forget: |g| g.garden = Garden::default(),
    time: Game::grow,
    light: |g, c, t| {
        if g.map != GARDEN {
            return;
        }
        for (bed, (x, y)) in g.garden.beds.iter().zip(BEDS) {
            if let Some(kind) = bed.planted().filter(|kind| stage(*kind, bed.grown) == Stage::Ripe) {
                let pulse = 0.14 + 0.05 * (t as f32 * 0.05 + x as f32).sin();
                c.ellipse(x * 16 + 8, y * 16 + 3, 13, 12, BERRIES[kind].tint, pulse);
            }
        }
    },
    ..Feature::PLAIN
};

/// The most of one berry that fits in the basket.
const MOST: i32 = 99;
const LINNET: crate::data::Look = look::wear(look::LONG, [0x5a3a2a, 0x6a9a4a, 0xb87a50, 0x4a3a34]);
/// How many steps' worth a plant gains from a lantern held close, once a day.
const SHINE: i32 = 80;

const GARDEN_MAP: Map = Map {
    name: "The Lantern Garden",
    biome: Biome::Meadow,
    tune: Tune::Mossmere,
    roof: 0,
    lit_by: F_BEACON,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "TTTTTTTTTT1TTTTTTTTT",
        "TTT..,....:....,.TTT",
        "TT....L...:...L...TT",
        "T.........:........T",
        "T...B.B.B.:.B.B.B..T",
        "T.........:........T",
        "T.,:::::::::::::...T",
        "T.........:......,.T",
        "T...B.B.B.:.B.B.B..T",
        "T.........:........T",
        "T..,......2...~~~..T",
        "TT...........~~~~~TT",
        "TTT...,.......~~~TTT",
        "TTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTT",
    ],
    entities: &[('1', ':', Warp(MOSS, '%', UP)), ('2', ':', Actor(LINNET, UP, linnet)), ('B', '.', Thing(&BED))],
};

const N_BEDS: usize = 12;
/// Where the beds are, in the order in which they are saved.
const BEDS: [(i32, i32); N_BEDS] =
    [(4, 4), (6, 4), (8, 4), (12, 4), (14, 4), (16, 4), (4, 8), (6, 8), (8, 8), (12, 8), (14, 8), (16, 8)];

static BED: maps::Thing = maps::Thing {
    solid: true,
    draw: |g, c, spot, t| {
        draw_bed(c);
        let Some(bed) = bed_at(spot).map(|i| &g.garden.beds[i]) else { return };
        if let Some(kind) = bed.planted() {
            draw_plant(c, kind, stage(kind, bed.grown), t);
        }
    },
    act: |g, spot| {
        if let Some(i) = bed_at(spot) {
            g.tend(i);
        }
    },
};

fn bed_at(spot: (i32, i32)) -> Option<usize> {
    BEDS.iter().position(|bed| *bed == spot)
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Bed {
    /// A row of `BERRIES`, or -1 for bare soil.
    kind: i32,
    /// Steps' worth of growing so far.
    grown: i32,
    /// The market day, from 1, on which the player last held a lantern to it.
    shone: i32,
}

const BARE: Bed = Bed { kind: -1, grown: 0, shone: 0 };

impl Bed {
    fn planted(&self) -> Option<usize> {
        usize::try_from(self.kind).ok()
    }
}

pub struct Garden {
    /// The market day, from 1, on which Linnet last gave something away. 0 if the player has never met her.
    visited: i32,
    basket: [i32; N],
    beds: [Bed; N_BEDS],
    /// The basket's page: the cursor, and the berry that a kin is being chosen for. Not saved.
    cursor: usize,
    feeding: Option<usize>,
    /// What the last one to eat made of it. Not saved.
    said: String,
}

impl Default for Garden {
    fn default() -> Self {
        Garden {
            visited: 0,
            basket: [0; N],
            beds: [BARE; N_BEDS],
            cursor: 0,
            feeding: None,
            said: String::new(),
        }
    }
}

impl Game {
    fn grow(&mut self, steps: i32) {
        let pace = if self.part_of_day() == Part::Night { 2 } else { 1 };
        for bed in &mut self.garden.beds {
            if let Some(kind) = bed.planted() {
                bed.grown = (bed.grown + steps * pace).min(BERRIES[kind].takes);
            }
        }
    }

    /// A was pressed at a bed.
    fn tend(&mut self, i: usize) {
        let bed = self.garden.beds[i];
        let Some(kind) = bed.planted() else {
            if self.garden.basket.iter().all(|count| *count == 0) {
                return self.say("Good dark soil, with nothing in it yet.");
            }
            self.synth.sfx(Sfx::Ok);
            return self.menu.push(Menu::Seeds(i, 0));
        };
        let berry = &BERRIES[kind];
        let words = match stage(kind, bed.grown) {
            Stage::Ripe => return self.harvest(i, kind),
            Stage::Sprout => format!("A {} has just put its head out.", berry.name),
            Stage::Leaves => format!("The {} has a good many leaves now.", berry.name),
            Stage::Flower => format!("The {} is in flower. It won't be long.", berry.name),
        };
        self.say(&words);
        if bed.shone != self.village.day() + 1 {
            // Whoever answers still faces the same bed.
            let shine = Event::Do(|g| {
                let (dx, dy) = delta(g.dir);
                if let Some(i) = bed_at((g.x + dx, g.y + dy)) {
                    g.shine_on(i);
                }
            });
            self.events.push_back(Event::Ask("Hold your lantern close to it for a while?".into(), vec![shine]));
        }
    }

    fn shine_on(&mut self, i: usize) {
        let today = self.village.day() + 1;
        let bed = &mut self.garden.beds[i];
        let Some(kind) = bed.planted().filter(|_| bed.shone != today) else { return };
        bed.shone = today;
        bed.grown = (bed.grown + SHINE).min(BERRIES[kind].takes);
        self.synth.sfx(Sfx::Flicker);
        self.say("It leans towards the light, and you can almost see it grow. That will do for today.");
        self.autosave();
    }

    fn harvest(&mut self, i: usize, kind: usize) {
        self.garden.beds[i] = BARE;
        let count = 2 + self.rng.below(3) as i32;
        self.garden.basket[kind] = (self.garden.basket[kind] + count).min(MOST);
        self.synth.sfx(Sfx::Level);
        self.say(&format!("You picked {count} {}!", BERRIES[kind].many));
        self.autosave();
    }

    pub(super) fn plant(&mut self, i: usize, kind: usize) -> bool {
        let can = self.garden.basket[kind] > 0 && self.garden.beds[i] == BARE;
        if can {
            self.garden.basket[kind] -= 1;
            self.garden.beds[i] = Bed { kind: kind as i32, ..BARE };
            self.autosave();
        }
        can
    }

    /// Feeds a berry to one of the party. False if it would do nothing.
    fn feed(&mut self, kind: usize, kin: usize) -> bool {
        let Some(kin) = self.party.get_mut(kin).filter(|_| self.garden.basket[kind] > 0) else {
            return false;
        };
        let Some(words) = (BERRIES[kind].feed)(kin) else { return false };
        self.garden.said = format!("{} {words}", kin.name());
        self.garden.basket[kind] -= 1;
        self.autosave();
        true
    }

    /// Kinds that Linnet has, and of which the player has none, in the basket or in the ground.
    fn missing_berries(&self) -> Vec<usize> {
        let garden = &self.garden;
        (0..N)
            .filter(|&kind| self.flags[BERRIES[kind].from] && garden.basket[kind] == 0)
            .filter(|&kind| garden.beds.iter().all(|bed| bed.planted() != Some(kind)))
            .collect()
    }
}

/// Linnet, who looks after the garden. She sees to it that nobody ever runs out for good.
fn linnet(g: &mut Game, _: (i32, i32)) {
    if !g.flags[F_BEACON] {
        return g.say("Linnet: Nothing will grow in this murk. They don't want sun, you see. They want lamplight. Is somebody going to light that beacon?");
    }
    let (today, first) = (g.village.day() + 1, g.garden.visited == 0);
    if first {
        g.say(
            "Linnet: Glow berries! You plant one, you walk about for a while, and when you come back there are three. \
            They grow by day, and twice as fast by night. Hold a lantern to them once a day, and they'll love you for it.",
        );
    }
    let missing = g.missing_berries();
    if missing.is_empty() || g.garden.visited == today {
        let ripe = g
            .garden
            .beds
            .iter()
            .filter(|b| b.planted().is_some_and(|k| stage(k, b.grown) == Stage::Ripe))
            .count();
        return g.say(&match ripe {
            0 => "Linnet: Eat one, plant one. That's the whole secret. Your journal has a page for the basket.".into(),
            1 => "Linnet: One of them is ripe! I can see it glowing from here.".to_string(),
            n => format!("Linnet: {n} of them are ripe! It's like a party over there."),
        });
    }
    g.garden.visited = today;
    let count = if first { 2 } else { 1 };
    let mut names = vec![];
    for kind in missing {
        g.garden.basket[kind] = count;
        names.push(if count == 1 {
            format!("a {}", BERRIES[kind].name)
        } else {
            format!("{count} {}", BERRIES[kind].many)
        });
    }
    let last = names.pop().unwrap_or_default();
    let list = if names.is_empty() { last } else { format!("{} and {last}", names.join(", ")) };
    g.synth.sfx(Sfx::Level);
    g.say(&format!(
        "Linnet: Here, these are for you: {}. The soil is all yours.",
        list.replace("a Emberberry", "an Emberberry")
    ));
    g.autosave();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Status;
    use crate::engine::gfx::has_glyph;
    use crate::kin::Kin;

    fn in_garden() -> Game {
        let mut g = Game::new(5, None);
        (g.flags[F_START], g.flags[F_BEACON]) = (true, true);
        g.party = vec![Kin::new(10, 12), Kin::new(74, 9)];
        (g.map, g.x, g.y) = (GARDEN, 10, 9);
        g
    }

    fn again(g: &Game) -> Game {
        Game::new(2, Some(&g.to_save()))
    }

    #[test]
    fn beds_are_where_the_map_has_them() {
        let m = &MAPS[GARDEN];
        let drawn: Vec<_> = (0..m.h())
            .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
            .filter(|(x, y)| matches!(m.ent(*x, *y), Some(Entity::Thing(_))))
            .collect();
        assert_eq!(drawn, BEDS);
    }

    #[test]
    fn a_berry_is_planted_ripens_and_makes_more() {
        let mut g = in_garden();
        assert!(!g.to_save().contains("garden"));
        linnet(&mut g, (0, 0));
        assert_eq!(g.garden.basket, [2, 2, 0, 0, 0]);
        assert!(g.plant(3, 0) && !g.plant(3, 1) && !g.plant(4, 2));
        g.grow(BERRIES[0].takes - SHINE - 1);
        g.shine_on(3);
        g.shine_on(3);
        assert_eq!(stage(0, g.garden.beds[3].grown), Stage::Flower, "one lantern a day");
        g = again(&g);
        g.grow(1);
        assert_eq!(stage(0, g.garden.beds[3].grown), Stage::Ripe);
        g.tend(3);
        assert!((3..=5).contains(&g.garden.basket[0]) && g.garden.beds[3] == BARE);
        assert_eq!(again(&g).garden.basket, g.garden.basket);
    }

    #[test]
    fn plants_grow_twice_as_fast_at_night() {
        let mut g = in_garden();
        g.garden.basket = [1; N];
        g.plant(0, 4);
        g.grow(10);
        while g.part_of_day() != Part::Night {
            g.village.pass(1);
        }
        g.grow(10);
        assert_eq!(g.garden.beds[0].grown, 30);
    }

    #[test]
    fn linnet_helps_out_once_a_day() {
        let mut g = in_garden();
        linnet(&mut g, (0, 0));
        g.garden.basket = [0, 1, 0, 0, 0];
        linnet(&mut g, (0, 0));
        assert_eq!(g.garden.basket[0], 0, "not twice on one day");
        g.village.pass(super::super::village::DAY);
        g.flags[F_BEACON + 1] = true;
        linnet(&mut g, (0, 0));
        assert_eq!(g.garden.basket, [1, 1, 1, 0, 0]);
    }

    #[test]
    fn every_berry_does_what_it_says_and_none_is_wasted() {
        let mut g = in_garden();
        g.garden.basket = [2; N];
        assert!((0..3).all(|kind| !g.feed(kind, 0)), "nothing is wrong with it");
        g.party[0].hp = 1;
        assert!(g.feed(0, 0) && g.party[0].hp == g.party[0].max_hp());
        g.party[0].status = Status::Daze;
        assert!(g.feed(1, 0) && g.party[0].status == Status::Fine);
        g.party[0].hp = 0;
        assert!(!g.feed(0, 0) && g.feed(2, 0) && g.party[0].alive());
        let (bond, temper) = (g.party[0].bond, g.party[0].temper);
        assert!(g.feed(3, 0) && g.party[0].bond > bond);
        assert!(g.feed(4, 0) && g.party[0].temper != temper);
        assert_eq!(g.garden.basket, [1; N]);
        assert!(!g.feed(4, 5));
        for berry in &BERRIES {
            assert!(berry.about.chars().chain(berry.many.chars()).all(has_glyph));
        }
    }
}
