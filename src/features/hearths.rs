//! Kin looking for a new hearth. In each village somebody has a kin they can't keep, for a reason of their own, and knows
//! what sort would suit them better. They swap once. The kin they give is hard to find in the wild, has one great gift,
//! already has a name, and is of the same level as the one it is swapped for.
//!
//! What the player gave stays beside its new keeper, where it can be visited.
use crate::data::{a, look, Look, SPECIES};
use crate::features::{hooks, names, Feature};
use crate::flags::farwick::LIT as FARWICK_LIT;
use crate::game::{Event, Figure, Game};
use crate::kin::Kin;
use crate::story::grown;
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    patches: &[
        Patch::Add(WICK, &[(6, 12)], '{', '.', Actor(SWAPS[0].look, DOWN, |g, _| g.meet_swapper(0))),
        Patch::Add(WICK, &[(7, 12)], '}', '.', Thing(&COMPANY)),
        Patch::Add(MOSS, &[(17, 1)], '{', '.', Actor(SWAPS[1].look, DOWN, |g, _| g.meet_swapper(1))),
        Patch::Add(MOSS, &[(16, 1)], '}', '.', Thing(&COMPANY)),
        Patch::Add(KILN, &[(1, 9)], '{', '.', Actor(SWAPS[2].look, RIGHT, |g, _| g.meet_swapper(2))),
        Patch::Add(KILN, &[(1, 10)], '}', '.', Thing(&COMPANY)),
        Patch::Add(SALT, &[(2, 1)], '{', '.', Actor(SWAPS[3].look, DOWN, |g, _| g.meet_swapper(3))),
        Patch::Add(SALT, &[(3, 1)], '}', '.', Thing(&COMPANY)),
        Patch::Add(LOW, &[(18, 13)], '{', '.', Actor(SWAPS[4].look, DOWN, |g, _| g.meet_swapper(4))),
        Patch::Add(LOW, &[(19, 13)], '}', '.', Thing(&COMPANY)),
        Patch::Add(
            FARWICK,
            &[(7, 5)],
            '{',
            '.',
            If(HOME_AGAIN, 'T', &Actor(SWAPS[5].look, DOWN, |g, _| g.meet_swapper(5))),
        ),
        Patch::Add(FARWICK, &[(8, 5)], '}', '.', If(HOME_AGAIN, 'T', &Thing(&COMPANY))),
    ],
    save: |g| match g.hearths.given {
        given if given == [None; SWAPS.len()] => String::new(),
        given => {
            // 0 for nobody yet, or else one more than the kind, and below zero if it is gilded.
            let number = |given: Option<Given>| {
                given.map_or(0, |kin| (kin.kind as i32 + 1) * if kin.gild { -1 } else { 1 }).to_string()
            };
            format!("hearths {}\n", given.map(number).join(" "))
        }
    },
    load: |g, key, numbers| {
        if key == "hearths" {
            for (given, &number) in g.hearths.given.iter_mut().zip(numbers) {
                let kind = number.unsigned_abs().wrapping_sub(1) as usize;
                *given = (kind < SPECIES.len()).then_some(Given { kind: kind as u16, gild: number < 0 });
            }
        }
    },
    forget: |g| g.hearths = Hearths::default(),
    beckons: |g, x, y| {
        g.swapper_at(x, y).is_some_and(|swap| g.hearths.given[swap].is_none() && g.suits(swap, 0).is_some())
    },
    stand: |g, figures| {
        for (swap, about) in SWAPS.iter().enumerate().filter(|(_, about)| about.map == g.map) {
            let Some((x, y)) = g.this_map().find('}').filter(|&(x, y)| g.here(g.map, x, y).is_some()) else {
                continue;
            };
            // It hops now and then, so nobody takes it for a statue.
            let step = if (g.ticks / 20).is_multiple_of(2) { 0 } else { 12 };
            figures.push(Figure::kin(&g.company(swap), ((x, y), (x, y)), step, about.faces));
        }
    },
    ..Feature::PLAIN
};

/// Farwick's people are back.
const HOME_AGAIN: When = When::after(&[FARWICK_LIT]);

/// Who the player has given to whom. The rest is only for while they talk.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hearths {
    given: [Option<Given>; SWAPS.len()],
    /// Which swap is being talked about, and the place in the party of the kin that would go.
    offer: (usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Given {
    kind: u16,
    gild: bool,
}

struct Swap {
    map: usize,
    who: &'static str,
    look: Look,
    /// Which way the kin beside them looks.
    faces: u8,
    /// The first form of what they would like, and of what they have. Any later form will do.
    wants: u16,
    gives: u16,
    /// The name on its lantern.
    called: &'static str,
    /// Its great gift: 0 to 3 for health, attack, guard and speed.
    great: usize,
    /// Why they can't keep it, and why the other would suit them.
    why: &'static [&'static str],
    /// As it goes.
    parting: &'static str,
    /// Ever after. {} is what the player gave.
    after: &'static str,
}

const SWAPS: [Swap; 6] = [
    Swap {
        map: WICK,
        who: "Odwin",
        look: look::wear(look::SHORT, [0xd8d4dc, 0x5a7a6a, 0xe8b890, 0x4a4038]),
        faces: DOWN,
        wants: 116,
        gives: 32,
        called: "Quarter",
        great: 3,
        why: &[
            "I mended clocks for fifty years, and I retired for the quiet. Then this one moved in. It chimes. Every \
            quarter of an hour. All night.",
            "What I'd like is a Nibbin. They only ever make crumbs, and crumbs don't chime.",
        ],
        parting: "Off you go, Quarter. Somebody out there needs waking up.",
        after: "I slept till noon! Then I missed the chimes, so I wound up a clock. {} sat and watched it with me.",
    },
    Swap {
        map: MOSS,
        who: "Fenna",
        look: look::wear(look::BUN, [0x8a4a2a, 0xe08a9a, 0xf4cda8, 0x5a4a6a]),
        faces: DOWN,
        wants: 77,
        gives: 120,
        called: "Cuddles",
        great: 2,
        why: &[
            "Cuddles loves hugs more than anything in the world. So do I! But look at my arms. That's a week of hugs.",
            "It needs somebody with a thick coat. And I need somebody soft. A Nubbear would be just right.",
        ],
        parting: "One last hug, Cuddles! Ow. Ow. Goodbye!",
        after: "{} hugs back, and I haven't needed one single bandage! Is Cuddles getting enough hugs?",
    },
    Swap {
        map: KILN,
        who: "Sudsy Marl",
        look: look::wear(look::CAP, [0x3a2a24, 0x8ac0e0, 0xa87048, 0xe8e0d0]),
        faces: RIGHT,
        wants: 59,
        gives: 133,
        called: "Smudge",
        great: 1,
        why: &[
            "I do the washing for all of Kilnrow. Smudge likes to sit on it. On the clean pile, always. Never the other.",
            "It's a dear thing, but I've washed the same sheet nine times. Now a Puddlet, that would be a help!",
        ],
        parting: "Be good, Smudge. And stay off people's pillows.",
        after: "{} rinses, I wring. We're done by noon! I left one sheet with a sooty print on it. That one's mine.",
    },
    Swap {
        map: SALT,
        who: "Captain Hale",
        look: look::wear(look::HOOD, [0x4a4f6a, 0xd0a040, 0xc08a60, 0x3a3450]),
        faces: DOWN,
        wants: 149,
        gives: 178,
        called: "Express",
        great: 3,
        why: &[
            "Express wants to run on rails, all day long, as far as they go. I live on a boat. It's nine steps from end \
            to end. I've counted, because it has.",
            "It should see the island. I'd be glad of an Otterly instead. They think nine steps is plenty.",
        ],
        parting: "All aboard, Express. The whole island this time, and no turning round at the mast.",
        after: "{} sleeps in the coil of rope and steals my breakfast. Best mate I've ever had. Where has Express been?",
    },
    Swap {
        map: LOW,
        who: "Bosun Teague",
        look: look::wear(look::LONG, [0xc86a3a, 0x3f6a8a, 0xf0c49c, 0x3f3a4a]),
        faces: DOWN,
        wants: 161,
        gives: 119,
        called: "Swabbie",
        great: 0,
        why: &[
            "Found this one asleep in a bucket, and took it for the mop. We'd done half the deck before it woke up.",
            "It never complained, but I can't look it in the eye. Wherever its eyes are. What we lack aboard is a bass \
            for the songs. A Bellowbat could do it!",
        ],
        parting: "Sorry again about the deck, Swabbie. You did a lovely job of it.",
        after: "You should hear {} on the low notes! The windows rattle over in Saltspire. Nobody's mopped since.",
    },
    Swap {
        map: FARWICK,
        who: "Isolde",
        look: look::wear(look::BUN, [0xe4dfe6, 0x6a4a7a, 0xe8c4a8, 0x3a3a4a]),
        faces: DOWN,
        wants: 16,
        gives: 188,
        called: "Footnote",
        great: 1,
        why: &[
            "Farwick's library had four hundred books. Footnote has read them all. I say read. There are eleven left.",
            "It's hungry for something new, and you go everywhere. Leave me a Glimble to read by, and I'll make those \
            eleven last.",
        ],
        parting: "Go and see how the other stories end, Footnote. Do try not to swallow them.",
        after: "{} holds perfectly still until I turn the page. We're on book three. Does Footnote like the wide world?",
    },
];

/// The kin beside each of them. `stand` draws it, as which one it is depends on the player.
static COMPANY: maps::Thing = maps::Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, (x, y)| {
        if let Some(swap) = g.swapper_at(x, y) {
            g.pat_company(swap);
        }
    },
};

/// How good a great gift is, and the least of the others.
const GREAT: u8 = 14;
const LEAST: u8 = 8;

/// Whether one kind can grow into the other, or is it already.
fn grows_into(from: u16, to: u16) -> bool {
    let species = &SPECIES[from as usize];
    from == to
        || species.evo.is_some_and(|(_, next)| grows_into(next, to))
        || species.alt.iter().any(|&(_, next)| grows_into(next, to))
}

impl Swap {
    /// What they give for a kin of this level.
    fn kin(&self, level: u8) -> Kin {
        let mut kin = Kin::new(grown(self.gives, level), level).gifted(LEAST);
        kin.gift[self.great] = GREAT;
        kin.nick = names::clean(self.called);
        kin.heal_full();
        kin
    }
}

impl Game {
    /// Which of them, or of the kin beside them, is on this spot of the current map.
    fn swapper_at(&self, x: i32, y: i32) -> Option<usize> {
        let mark = self.this_map().raw(x, y);
        SWAPS.iter().position(|about| about.map == self.map && matches!(mark, '{' | '}'))
    }

    /// The first kin that would suit them, from this place in the party on.
    fn suits(&self, swap: usize, from: usize) -> Option<usize> {
        (from..self.party.len()).find(|&place| grows_into(SWAPS[swap].wants, self.party[place].kind))
    }

    /// Who keeps them company: their own kin, or the one the player gave.
    fn company(&self, swap: usize) -> Kin {
        match self.hearths.given[swap] {
            Some(given) => Kin { gild: given.gild, ..Kin::new(given.kind, 5) },
            None => Kin::new(SWAPS[swap].gives, 5),
        }
    }

    fn pat_company(&mut self, swap: usize) {
        let (about, name) = (&SWAPS[swap], self.company(swap).name());
        self.say(&match self.hearths.given[swap] {
            Some(_) => format!("{name} knows you at once! It looks very much at home here."),
            None => format!("{}, says the name on its lantern. It's {}.", about.called, a(name)),
        });
    }

    fn meet_swapper(&mut self, swap: usize) {
        let about = &SWAPS[swap];
        if self.hearths.given[swap].is_some() {
            let name = self.company(swap).name();
            return self.say(&format!("{}: {}", about.who, about.after.replace("{}", name)));
        }
        for words in about.why {
            self.say(&format!("{}: {words}", about.who));
        }
        self.offer_swap(swap, 0);
    }

    /// Asks about each kin that would suit them, one after another, until the player says yes.
    fn offer_swap(&mut self, swap: usize, from: usize) {
        let about = &SWAPS[swap];
        let Some(place) = self.suits(swap, from) else {
            if from == 0 {
                let wanted = SPECIES[about.wants as usize].name;
                let resting = self.lodge.iter().any(|kin| !kin.by_fire && grows_into(about.wants, kin.kind));
                self.say(&if resting {
                    format!("{}: Haven't you got one at the lodge? Bring it along, and we'll see!", about.who)
                } else {
                    format!("{}: If you ever meet {} who'd like that, think of me.", about.who, a(wanted))
                });
            }
            return;
        };
        let (kin, theirs) = (&self.party[place], about.kin(self.party[place].level));
        let kind = kin.species().name;
        let yours = kin.nick.map_or(kind.to_string(), |nick| format!("{nick} the {kind}"));
        let question = format!(
            "Swap {yours}, Lv{}, for {} the {}? It's for good.",
            kin.level,
            about.called,
            theirs.species().name
        );
        self.hearths.offer = (swap, place);
        self.events.push_back(Event::Offer(question, vec![Event::Do(Game::swap_hearths)]));
        self.events.push_back(Event::Do(Game::offer_next));
    }

    fn offer_next(&mut self) {
        let (swap, place) = self.hearths.offer;
        if self.hearths.given[swap].is_none() {
            self.offer_swap(swap, place + 1);
        }
    }

    fn swap_hearths(&mut self) {
        let (swap, place) = self.hearths.offer;
        if self.hearths.given[swap].is_some() || self.suits(swap, place) != Some(place) {
            return;
        }
        let about = &SWAPS[swap];
        let theirs = about.kin(self.party[place].level);
        let kind = theirs.kind as usize;
        let yours = std::mem::replace(&mut self.party[place], theirs);
        self.hearths.given[swap] = Some(Given { kind: yours.kind, gild: yours.gild });
        // A charm belongs to the player, so it goes back in the bag.
        if yours.charm > 0 {
            self.charms[yours.charm as usize] += 1;
        }
        self.say(&format!("{} trots over to {}, and looks back at you once.", yours.name(), about.who));
        self.say(&format!("{}: {}", about.who, about.parting));
        self.say(&format!("{} the {} travels with you now!", about.called, SPECIES[kind].name));
        self.seen[kind] = true;
        if !std::mem::replace(&mut self.friend[kind], true) {
            self.say(&format!("{}'s page was added to your journal!", SPECIES[kind].name));
            hooks::befriended(self);
        }
        self.synth.sfx(crate::engine::audio::Sfx::Catch);
        self.autosave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::gfx::has_glyph;
    use crate::game::Pad;

    /// In front of one of them, with this party.
    fn before(swap: usize, party: Vec<Kin>) -> Game {
        let mut g = Game::new(3, None);
        g.party = party;
        (g.flags[F_START], g.flags[FARWICK_LIT], g.drawing) = (true, true, false);
        let map = SWAPS[swap].map;
        let (x, y) = MAPS[map].find('{').unwrap();
        let (x, y, dir) = match SWAPS[swap].faces {
            DOWN => (x, y + 1, UP),
            _ => (x + 1, y, LEFT),
        };
        assert!(!solid(MAPS[map].tile_in(x, y, &g.flags)), "nobody can stand in front of {}", SWAPS[swap].who);
        (g.map, g.x, g.y, g.from, g.tail, g.dir) = (map, x, y, (x, y), (x, y, 0), dir);
        g.mode = crate::game::Mode::World;
        g
    }

    /// Talks to whoever is in front until they have nothing more to say, and answers their questions.
    fn talk(g: &mut Game, mut answers: &[bool]) {
        g.tick(Pad::A);
        for frame in 0..6000 {
            let asked = g.dialog.as_ref().is_some_and(|d| d.asks());
            let agrees = g.dialog.as_ref().is_some_and(|d| d.agrees());
            let button = match answers {
                // It starts on no.
                [true, ..] if asked && !agrees && frame % 12 == 0 => Pad::UP,
                [yes, rest @ ..] if asked && frame % 12 == 0 => {
                    answers = rest;
                    if *yes {
                        Pad::A
                    } else {
                        Pad::B
                    }
                }
                _ if !asked && frame % 12 == 0 && !g.idle() => Pad::A,
                _ => 0,
            };
            g.tick(button);
            if g.idle() {
                break;
            }
        }
        assert!(g.idle() && answers.is_empty());
    }

    #[test]
    fn every_one_of_them_swaps_once_and_the_save_remembers() {
        for (swap, about) in SWAPS.iter().enumerate() {
            let mut mine = Kin::new(grown(about.wants, 40), 40);
            (mine.charm, mine.gild) = (2, true);
            let mut g = before(swap, vec![Kin::new(0, 9), mine.clone(), Kin::new(2, 9)]);
            talk(&mut g, &[true]);
            assert_eq!(g.party.len(), 3);
            let new = &g.party[1];
            assert!(grows_into(about.gives, new.kind) && new.level == 40 && new.nick == Some(about.called));
            assert!(new.gift[about.great] == GREAT && new.gift.iter().all(|gift| *gift >= LEAST) && new.alive());
            assert!(g.friend[new.kind as usize] && g.charms[2] == 1);
            assert_eq!(g.hearths.given[swap], Some(Given { kind: mine.kind, gild: true }));
            let again = Game::new(3, Some(&g.to_save()));
            assert_eq!(again.hearths.given, g.hearths.given);
            // Another one is no use to them now.
            g.party[0] = mine;
            let save = g.to_save();
            talk(&mut g, &[]);
            assert_eq!(g.to_save(), save);
        }
    }

    #[test]
    fn they_ask_about_each_that_would_do_and_take_no_for_an_answer() {
        let nibbins = || [7, 8, 9].map(|level| Kin::new(116, level)).to_vec();
        let mut g = before(0, nibbins());
        talk(&mut g, &[false, false, false]);
        assert!(g.hearths.given[0].is_none() && g.party.iter().all(|kin| kin.kind == 116));
        let mut g = before(0, nibbins());
        talk(&mut g, &[false, true]);
        assert_eq!([0, 1, 2].map(|i| (g.party[i].kind, g.party[i].level)), [(116, 7), (32, 8), (116, 9)]);
    }

    #[test]
    fn nobody_who_would_suit_them_means_no_question() {
        let mut g = before(3, vec![Kin::new(0, 9)]);
        talk(&mut g, &[]);
        g.lodge.push(Kin::new(149, 9));
        talk(&mut g, &[]);
        assert!(g.hearths.given[3].is_none());
    }

    #[test]
    fn a_silly_line_in_the_save_does_no_harm() {
        let save = Game::new(3, None).to_save();
        for line in ["hearths", "hearths 99999 -2147483648 258", "hearths 1 2 3 4 5 6 7 8"] {
            let g = Game::new(3, Some(&format!("{save}{line}\n")));
            assert!(g.hearths.given.iter().flatten().all(|given| (given.kind as usize) < SPECIES.len()));
        }
    }

    /// What they ask for is easy to find, and what they give is not.
    #[test]
    fn it_is_worth_their_while_and_yours() {
        let share = |kind: u16| {
            let most = |map: &Map| map.wild.iter().filter(|wild| wild.0 == kind).map(|wild| wild.1).sum::<u32>();
            MAPS.iter().map(most).max().unwrap_or(0)
        };
        for about in &SWAPS {
            assert!(share(about.wants) >= 2 * share(about.gives), "{}", about.who);
            assert!(names::clean(about.called) == Some(about.called));
            let words = about.why.iter().chain([&about.parting, &about.after]);
            assert!(words.flat_map(|words| words.chars()).all(|c| "{}".contains(c) || has_glyph(c)), "{}", about.who);
        }
    }
}
