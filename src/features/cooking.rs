//! Cooking for kin: two things from the bag go into the pot beside a hearth, and one of the party eats it hot. Every
//! temper has a taste it loves and one it can't stand, so the fun is in finding out.
use super::friendship;
use super::Feature;
use crate::data::{HONEY, ITEMS, MATS, TEMPERS};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::game::{Event, Game};
use crate::kin::Kin;
use crate::menus::{choose, Menu};
use crate::world::maps::{Entity, Thing, HKILN, HLOW, HMOSS, HSALT, LODGE};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    patches: &[
        Patch::Add(LODGE, &[(3, 1)], ')', '_', Entity::Thing(&POT)),
        Patch::Add(HMOSS, &[BESIDE_FIRE], ')', '_', Entity::Thing(&POT)),
        Patch::Add(HKILN, &[BESIDE_FIRE], ')', '_', Entity::Thing(&POT)),
        Patch::Add(HSALT, &[BESIDE_FIRE], ')', '_', Entity::Thing(&POT)),
        Patch::Add(HLOW, &[BESIDE_FIRE], ')', '_', Entity::Thing(&POT)),
    ],
    save: |g| {
        let c = &g.cooking;
        if *c == Cooking::default() {
            String::new()
        } else {
            format!("cooking {} {} {}\n", c.day, c.meals, c.known)
        }
    },
    load: |g, key, numbers| {
        if let ("cooking", [day, meals, known]) = (key, numbers) {
            g.cooking = Cooking {
                day: (*day).max(0),
                meals: (*meals).clamp(0, MEALS),
                known: known & ((1 << DISHES) - 1),
            };
        }
    },
    forget: |g| g.cooking = Cooking::default(),
    ..Feature::PLAIN
};

const BESIDE_FIRE: (i32, i32) = (7, 1);
/// How many meals one market day allows. After that the pot is being washed.
const MEALS: i32 = 3;
/// How much of a material one helping takes. Honey is dearer, and one jar will do.
const HELPING: i32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Taste {
    Sweet,
    Hot,
    Salty,
    Sharp,
}
use Taste::*;

/// The four materials in the order of `MATS`, and then honey.
const N_LARDER: usize = 5;
const TASTES: [Taste; N_LARDER] = [Sweet, Hot, Salty, Sharp, Sweet];

/// Every pair from the larder: the first with itself and all that follow, then the second...
pub const DISHES: usize = 15;
const NAMES: [&str; DISHES] = [
    "Petal Jam",
    "Firerose Toast",
    "Seaflower Broth",
    "Crackle Salad",
    "Blossom Cake",
    "Cinder Buns",
    "Smoked Clam Pie",
    "Popping Peppers",
    "Toffee Embers",
    "Harbour Chowder",
    "Salt Crisps",
    "Golden Dumplings",
    "Rock Candy",
    "Honeycomb Brittle",
    "Honey Pudding",
];

fn dish(a: usize, b: usize) -> usize {
    let (a, b) = (a.min(b), a.max(b));
    (0..a).map(|row| N_LARDER - row).sum::<usize>() + b - a
}

/// What each temper loves and what it can't stand, in the order of `TEMPERS`. An even temper likes everything.
const LIKES: [Option<(Taste, Taste)>; TEMPERS.len()] = [
    None,
    Some((Hot, Sweet)),
    Some((Hot, Salty)),
    Some((Salty, Sharp)),
    Some((Sharp, Sweet)),
    Some((Sweet, Salty)),
    Some((Sweet, Hot)),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Verdict {
    Loves,
    Likes,
    Endures,
}

fn verdict(kin: &Kin, (a, b): (usize, usize)) -> Verdict {
    let tastes = [TASTES[a], TASTES[b]];
    match LIKES[kin.temper as usize % LIKES.len()] {
        Some((love, hate)) => match (tastes.contains(&love), tastes.contains(&hate)) {
            (true, false) => Verdict::Loves,
            (false, true) => Verdict::Endures,
            _ => Verdict::Likes,
        },
        None => Verdict::Likes,
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Cooking {
    /// The market day of the last meal, and how many there were on it.
    day: i32,
    meals: i32,
    /// Dishes that have been made, a bit for each.
    known: i32,
}

impl Cooking {
    /// How many dishes are in the cookbook.
    pub fn dishes(&self) -> usize {
        self.known.count_ones() as usize
    }
}

/// The page: picking two things, then who it is for.
pub(crate) struct Pot {
    first: Option<usize>,
    second: Option<usize>,
    cursor: usize,
}

impl Game {
    fn larder(&self, i: usize) -> i32 {
        self.mats.get(i).copied().unwrap_or(self.bag[HONEY])
    }

    /// Whether there is enough for this, on top of what is already in the pot.
    fn has_helping(&self, i: usize, first: Option<usize>) -> bool {
        self.larder(i) >= helping(i) * if first == Some(i) { 2 } else { 1 }
    }

    fn take(&mut self, i: usize) {
        if i < MATS.len() {
            self.mats[i] -= helping(i);
        } else {
            self.bag[HONEY] -= helping(i);
        }
    }

    /// One of the party eats it. What comes of it is said once the page has closed.
    fn serve(&mut self, (a, b): (usize, usize), kin: usize) {
        self.take(a);
        self.take(b);
        let today = self.village.day();
        if self.cooking.day != today {
            (self.cooking.day, self.cooking.meals) = (today, 0);
        }
        self.cooking.meals += 1;
        let dish = dish(a, b);
        let new = self.cooking.known >> dish & 1 == 0;
        self.cooking.known |= 1 << dish;
        let (verdict, name) = (verdict(&self.party[kin], (a, b)), self.party[kin].name());
        let (warmth, words) = match verdict {
            Verdict::Loves => {
                (14, "eats it in three bites, licks the bowl, and then tries to eat the bowl. It LOVES this!")
            }
            Verdict::Likes => (7, "eats every bit of it, and gives you a very contented look."),
            Verdict::Endures => (2, "takes one bite and stops. It finishes the rest anyway, because you made it."),
        };
        let eater = &mut self.party[kin];
        let hearts = friendship::hearts(eater);
        friendship::warm(eater, warmth);
        if eater.alive() {
            eater.hp = (eater.hp + eater.max_hp() / 2).min(eater.max_hp());
        }
        let grown = friendship::hearts(eater) > hearts;
        self.synth.sfx(if verdict == Verdict::Endures { Sfx::Puff } else { Sfx::Heal });
        if new {
            self.say(&format!("{}! That's a new one for the cookbook.", NAMES[dish]));
        }
        self.say(&format!("{name} {words}"));
        if grown {
            self.say(&format!("{name} has grown fonder of you."));
        }
        self.autosave();
    }

    /// One frame of buttons on the page. True once it closes.
    pub(crate) fn cook(&mut self, pot: &mut Pot, pad: &Pad) -> bool {
        let rows = if pot.second.is_some() { self.party.len() } else { N_LARDER };
        if choose(&mut pot.cursor, rows, pad) {
            self.synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::B) {
            // Takes the last thing out again, or closes the page.
            let last = pot.second.take().or_else(|| pot.first.take());
            pot.cursor = last.unwrap_or(0);
            return last.is_none();
        }
        if !pad.hit(Pad::A) {
            return false;
        }
        match (pot.first, pot.second) {
            (Some(a), Some(b)) => {
                self.serve((a, b), pot.cursor);
                return true;
            }
            (first, _) if self.has_helping(pot.cursor, first) => {
                self.synth.sfx(Sfx::Splash);
                if first.is_none() {
                    pot.first = Some(pot.cursor);
                } else {
                    pot.second = Some(pot.cursor);
                    pot.cursor = 0;
                }
            }
            _ => self.synth.sfx(Sfx::Bump),
        }
        false
    }

    pub(crate) fn draw_pot(&self, c: &mut Canvas, pot: &Pot) {
        c.clear(0x352c63);
        for i in 0..15 {
            c.rect(0, i * 16, W, 8, 0x3a3069);
        }
        c.text(12, 8, "The cooking pot", AMBER);
        c.text_right(308, 8, &format!("Cookbook {}/{DISHES}", self.cooking.dishes()), CREAM);
        c.panel(8, 24, 150, 122);
        if pot.second.is_none() {
            c.text(18, 32, "What goes in?", DIM);
            for i in 0..N_LARDER {
                let y = 50 + i as i32 * 18;
                if i == pot.cursor {
                    c.select(12, y - 4, 142, 17);
                }
                let enough = self.has_helping(i, pot.first);
                c.chip(18, y, COLOURS[i]);
                c.text(32, y, larder_name(i), if enough { CREAM } else { FAINT });
                let used = if pot.first == Some(i) { helping(i) } else { 0 };
                c.text_right(148, y, &format!("x{}", self.larder(i) - used), if enough { AMBER } else { FAINT });
            }
        } else {
            c.text(18, 32, "Who is hungry?", DIM);
            for (i, kin) in self.party.iter().enumerate() {
                let y = 48 + i as i32 * 16;
                if i == pot.cursor {
                    c.select(12, y - 3, 142, 16);
                }
                c.text(20, y, kin.name(), CREAM);
                for heart in 0..friendship::HEARTS {
                    friendship::heart(c, 212 + heart as i32 * 17, y * RES, heart < friendship::hearts(kin));
                }
            }
        }
        c.panel(162, 24, 150, 122);
        let t = self.ticks as i32;
        c.org = (229 * RES, 88 * RES);
        c.ellipse(8, 14, 34, 8, INK, 0.35);
        draw_kettle(c, [pot.first, pot.second], t, 3);
        c.org = (0, 0);
        c.panel(8, 150, 304, 66);
        let name = match (pot.first, pot.second) {
            (Some(a), Some(b)) if self.cooking.known >> dish(a, b) & 1 == 1 => NAMES[dish(a, b)].into(),
            (Some(_), Some(_)) => "Something nobody has cooked before...".into(),
            (Some(a), None) => format!("{}, and what else?", larder_name(a)),
            _ => "Two things make a dish.".to_string(),
        };
        c.text(18, 158, &name, AMBER);
        let about = match pot.second {
            Some(_) => {
                let temper = TEMPERS[self.party[pot.cursor].temper as usize].0;
                format!(
                    "{} has {} temper. Each temper has a taste it loves, and one it can't stand.",
                    self.party[pot.cursor].name(),
                    crate::data::a(temper).to_lowercase()
                )
            }
            None => ABOUT[pot.cursor].into(),
        };
        for (i, line) in wrap(&about, 284).iter().take(3).enumerate() {
            c.text(18, 173 + i as i32 * 13, line, CREAM);
        }
        c.text(
            12,
            224,
            if pot.second.is_some() {
                "A: serve   B: take it out"
            } else {
                "A: put in   B: back"
            },
            DIM,
        );
    }
}

const FAINT: Rgb = 0x7a6f98;
const COLOURS: [Rgb; N_LARDER] = [0xf08aa8, 0xf07a3c, 0xf4d8c0, 0x8fd0f0, 0xffc14d];
const ABOUT: [&str; N_LARDER] = [
    "Two petals. Sweet, and a little like spring.",
    "Two cinders. Hot! Stir from a distance.",
    "Two shells. Salty, like a good day by the sea.",
    "Two shards. Sharp enough to make your ears wiggle.",
    "A jar of honeyglow. Sweet all the way down.",
];

fn helping(i: usize) -> i32 {
    if i < MATS.len() {
        HELPING
    } else {
        1
    }
}

fn larder_name(i: usize) -> &'static str {
    MATS.get(i).copied().unwrap_or(ITEMS[HONEY].name)
}

static POT: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| {
        c.ellipse(8, 14, 8, 2, INK, 0.3);
        draw_kettle(c, [Some(0), None], t, 1);
    },
    act: |g, _| {
        if g.party.is_empty() {
            return g.say("A big copper pot. It smells of last night's soup.");
        }
        if g.cooking.day == g.village.day() && g.cooking.meals >= MEALS {
            return g.say("The pot is soaking. Everybody has eaten very well today.");
        }
        g.events
            .push_back(Event::Do(|g| g.menu.push(Menu::Cook(Pot { first: None, second: None, cursor: 0 }))));
    },
};

/// The pot on its feet, `k` times as large as on the map, with what is in it, and steam.
fn draw_kettle(c: &mut Canvas, inside: [Option<usize>; 2], t: i32, k: i32) {
    let soup = match inside {
        [Some(a), Some(b)] => mix(COLOURS[a], COLOURS[b], 0.5),
        [Some(a), None] => COLOURS[a],
        _ => 0x6a90a8,
    };
    let e = |c: &mut Canvas, x: i32, y: i32, rx: i32, ry: i32, colour: Rgb, a: f32| {
        c.ellipse(8 + x * k, 8 + y * k, rx * k, ry * k, colour, a)
    };
    for x in [-5, 4] {
        c.rect(8 + x * k, 8 + 4 * k, k + 1, 3 * k, INK);
    }
    e(c, 0, 1, 8, 6, INK, 1.0);
    e(c, 0, 1, 7, 5, 0xb0603a, 1.0);
    e(c, -3, 1, 2, 3, 0xe09868, 1.0);
    e(c, 0, -3, 8, 3, INK, 1.0);
    e(c, 0, -3, 7, 2, 0xd88858, 1.0);
    e(c, 0, -3, 6, 1, soup, 1.0);
    for i in 0..3 {
        let rise = (t / 3 + i * 13) % 39;
        let drift = ((t as f32 * 0.05 + i as f32 * 2.0).sin() * 2.0) as i32;
        c.ellipse(8 + (i * 4 - 4 + drift) * k, 8 - (5 + rise / 4) * k, 2 * k, 2 * k, CREAM, 0.3 - rise as f32 / 140.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_is_a_dish_of_its_own_and_every_temper_loves_something() {
        let mut made = vec![];
        for a in 0..N_LARDER {
            for b in a..N_LARDER {
                assert_eq!(dish(a, b), dish(b, a));
                made.push(dish(a, b));
            }
        }
        assert_eq!(made, (0..DISHES).collect::<Vec<_>>());
        for temper in 1..TEMPERS.len() {
            let mut kin = Kin::new(10, 10);
            kin.temper = temper as u8;
            let all: Vec<Verdict> = (0..N_LARDER)
                .flat_map(|a| (a..N_LARDER).map(move |b| (a, b)))
                .map(|pair| verdict(&kin, pair))
                .collect();
            assert!(all.contains(&Verdict::Loves) && all.contains(&Verdict::Endures), "{temper}");
        }
        for words in NAMES.iter().chain(&ABOUT) {
            assert!(words.chars().all(has_glyph), "{words}");
        }
    }

    #[test]
    fn a_meal_uses_the_larder_warms_the_eater_and_is_saved() {
        let mut g = Game::new(1, None);
        g.party = vec![Kin::new(10, 12)];
        g.mats = [4, 2, 0, 0];
        g.party[0].hp = 1;
        assert!(g.has_helping(0, Some(0)) && !g.has_helping(1, Some(1)) && !g.has_helping(2, None));
        g.serve((0, 1), 0);
        assert_eq!((g.mats, g.cooking.meals, g.cooking.dishes()), ([2, 0, 0, 0], 1, 1));
        assert!(g.party[0].bond > friendship::NEW && g.party[0].hp > 1);
        let h = Game::new(2, Some(&g.to_save()));
        assert_eq!(h.cooking, g.cooking);
        let h = Game::new(2, Some(&(Game::new(1, None).to_save() + "cooking -4 99 -1\n")));
        assert_eq!((h.cooking.meals, h.cooking.dishes()), (MEALS, DISHES));
    }
}
