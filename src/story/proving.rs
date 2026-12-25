//! A chunk for unit tests only, and one to copy from: a small map with one of everything that mod.rs offers, and the
//! tests that keep each of those working. It borrows the spare flags, 249 to 254.
use super::{Duel, Feature, Gate, Line, Page, Patch, Show, Trick};
use crate::battle::{Action, Outcome};
use crate::data::{look, Keeper, Weather, DEW};
use crate::engine::audio::Tune;
use crate::engine::gfx::AMBER;
use crate::game::{Ev, Pad};
use crate::world::maps::*;

const PROVING: usize = CANDLEWOOD + 1;
const GUARD: usize = 249;
const RIVAL: usize = 250;
const OATH: usize = 251; // what the guard waits for
const LEGEND: usize = 252;
const DAWN: usize = 253;
const LATE: usize = 254;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    pub taps: i32,
    pub steps: i32,
    pub arrivals: i32,
    pub used: i32,
    pub wards: bool,
}

static JAR: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| c.rect(4, 4 + t / 30 % 2, 8, 10, AMBER),
    act: |g, _| g.story.proving.taps += 1,
};

static CHALK: Thing = Thing {
    solid: false,
    draw: |_, c, _, _| c.rect(6, 6, 4, 4, AMBER),
    act: |g, _| g.say("A chalk mark."),
};

static SUNRISE: Show = Show {
    draw: |g, t| g.cv.clear(if t < 20 { 0x101030 } else { 0xffe0a0 }),
    len: 40,
    tune: Some(Tune::Dawn),
};

const GUARD_IS: Keeper = Keeper {
    name: "Guard Test",
    look: look::MINER,
    intro: "Halt!",
    beaten: "Oh well.",
    after: "Carry on.",
    pay: 70,
    skill: 40,
    team: &[(6, 12)],
    beacon: None,
};

const RIVAL_IS: Keeper = Keeper {
    name: "Rival Test",
    look: look::CORRIE,
    intro: "Ready?",
    beaten: "Nicely done.",
    after: "Hello again.",
    pay: 0,
    skill: 40,
    team: &[],
    beacon: None,
};

pub static FEATURE: Feature = Feature {
    maps: &[Map {
        name: "Proving Ground",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|_P__________|",
            "||||||M|||||||",
            "|_K________F_|",
            "|____________|",
            "|__A__J__C___|",
            "|____________|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', '_', Ent::Warp(WICK, 'Z', RIGHT)),
            (
                'P',
                '_',
                Ent::If(
                    When::after(&[DAWN]).until(&[LATE]),
                    '_',
                    &Ent::Npc(look::TIBB, DOWN, &[(F_ALWAYS, "Morning.")]),
                ),
            ),
            ('M', '_', Ent::Mist(When::after(&[DAWN]), "It waits for dawn.")),
            ('K', '_', Ent::Keeper(GUARD, DOWN)),
            ('F', '_', Ent::Keeper(RIVAL, DOWN)),
            (
                'A',
                '_',
                Ent::Actor(look::ADA, DOWN, |g, _| {
                    g.flags[LATE] = true;
                    g.say("Done.");
                }),
            ),
            ('J', '_', Ent::Thing(&JAR)),
            ('C', '_', Ent::Thing(&CHALK)),
        ],
    }],
    patches: &[Patch::Add(
        WICK,
        &[(2, 15)],
        'Z',
        'o',
        Ent::If(When::after(&[DAWN]), 'T', &Ent::Warp(PROVING, '1', UP)),
    )],
    duels: &[
        Duel {
            then: Some(|g| g.say("And off they go.")),
            ..Duel::new(GUARD, GUARD_IS, (0, 100))
        },
        Duel {
            team: Some(|g| vec![(super::edge_kin(super::first_kin(g)), 12)]),
            friendly: Some("Have some tea."),
            late: true,
            sky: Some(Weather::Gale),
            ..Duel::new(RIVAL, RIVAL_IS, (0, 100))
        },
    ],
    gates: &[Gate { keeper: GUARD, when: When::after(&[OATH]), text: "Not without the oath." }],
    lines: &[Line { map: PROVING, mark: 'K', when: When::after(&[DAWN]), text: "What a morning." }],
    skies: &[(PROVING, Weather::Rain)],
    tricks: &[Trick {
        flag: LEGEND,
        start: |b| {
            b.set_sky(Weather::Fog);
            b.notes[0] = 3;
        },
        choose: |b, _| (b.turns == 1).then_some(Action::Brace),
        before: |b, act, _| {
            if matches!(act, Action::Brace) {
                b.notes[0] -= 1;
            }
            if b.notes[0] == 0 {
                b.over = Some(Outcome::Caught);
            }
            b.notes[0] > 0
        },
        speed: |_, s| if s == 1 { 10000.0 } else { 0.0 },
        allowed: |_, s, i| s == 1 || i == 0,
        after: |b, _| {
            if b.took[1] > 0 {
                b.mend(1, 5);
            }
        },
        bond: |_, _, _| 100,
        gauge: |b| Some(("Lid".into(), b.notes[0] as f32 / 3.0)),
    }],
    pages: &[Page {
        title: "Tests",
        open: |g| g.flags[DAWN],
        draw: |_, c, _| {
            c.text(20, 40, "All is well.", AMBER);
        },
        keys: |g, p| {
            if p.hit(Pad::A) {
                g.story.proving.taps += 10
            }
        },
    }],
    arrive: |g| {
        if g.map == PROVING {
            g.story.proving.arrivals += 1
        }
    },
    step: |g| {
        if g.map == PROVING {
            g.story.proving.steps += 1;
        }
        false
    },
    poke: |g, x, y| {
        g.map == PROVING && (x, y) == (0, 6) && {
            g.story.proving.taps += 100;
            true
        }
    },
    blocks: |g, x, y| g.map == PROVING && g.story.proving.wards && (x, y) == (5, 6),
    ready: |g, b| {
        if g.flags[LATE] && g.map == PROVING {
            b.ration = Some(1);
            b.reveal = true;
            b.warmth = 150;
        }
    },
    bars: |g, e| (g.story.proving.wards && e == "Craft").then_some("Not here."),
    used: |g, it| {
        if it == DEW {
            g.story.proving.used += 1
        }
    },
    quiet: |g| g.story.proving.wards,
    spare: |g| g.story.proving.wards as i32,
    save: |g| {
        if g.story.proving.taps > 0 {
            format!("proving {}\n", g.story.proving.taps)
        } else {
            String::new()
        }
    },
    load: |g, k, n| {
        if let ("proving", Some(v)) = (k, n.first()) {
            g.story.proving.taps = (*v).clamp(0, 999);
        }
    },
    ..Feature::PLAIN
};

mod tests {
    use super::*;
    use crate::battle::arena::Arena;
    use crate::battle::{Battle, Foe, Kin, Rng, Step};
    use crate::data::{BRIGHT, EMBERSEED, LANTERN, N_ITEMS, WICKERLORN};
    use crate::engine::audio::Synth;
    use crate::game::Game;

    /// A game that has just been continued on the proving ground.
    fn at(x: i32, y: i32, dir: u8, lvls: &[u8], flags: &[usize]) -> Game {
        let mut g = Game::new(9, None);
        g.party = lvls.iter().map(|l| Kin::new(1, *l)).collect();
        g.flags[F_START] = true;
        for f in flags {
            g.flags[*f] = true;
        }
        (g.map, g.x, g.y, g.dir, g.coins) = (PROVING, x, y, dir, 1000);
        resume(&g.to_save())
    }

    fn resume(s: &str) -> Game {
        let mut g = Game::new(9, Some(s));
        assert!(g.has_save(), "refused: {s}");
        g.drawing = false;
        press(&mut g, Pad::A);
        run(&mut g, 0, 40);
        g
    }

    fn run(g: &mut Game, b: u16, n: i32) {
        for _ in 0..n {
            g.tick(b);
        }
    }

    fn press(g: &mut Game, b: u16) {
        g.tick(b);
        g.tick(0);
    }

    /// Reads on until nothing is waiting, or a battle begins.
    fn read(g: &mut Game) -> bool {
        for _ in 0..4000 {
            if g.in_battle() {
                return true;
            }
            if g.idle() {
                return false;
            }
            press(g, Pad::A);
        }
        panic!("still busy: {}", g.debug())
    }

    fn walk(g: &mut Game, b: u16) {
        let from = (g.x, g.y);
        for _ in 0..40 {
            g.tick(b);
            if (g.x, g.y) != from {
                break;
            }
        }
        run(g, 0, 16);
    }

    #[test]
    fn people_doors_and_fog_follow_conditions() {
        let mut g = at(6, 3, UP, &[20], &[]);
        assert!(
            g.blocked(PROVING, 6, 2) && g.here(PROVING, 2, 1).is_none() && !g.blocked(PROVING, 2, 1),
            "fog up, nobody there yet"
        );
        assert!(
            g.blocked(WICK, 2, 15) && g.tile(WICK, 2, 15) == 'T' && g.here(WICK, 2, 15).is_none(),
            "the door is still a tree"
        );
        press(&mut g, Pad::A);
        assert!(g.debug().contains("events 1") || g.debug().contains("dialog true"), "the fog explains itself");
        read(&mut g);
        g.flags[DAWN] = true;
        assert!(
            !g.blocked(PROVING, 6, 2)
                && g.blocked(PROVING, 2, 1)
                && !g.blocked(WICK, 2, 15)
                && g.tile(WICK, 2, 15) == 'o'
        );
        g.flags[LATE] = true;
        assert!(!g.blocked(PROVING, 2, 1), "and gone again");
        // Out through the door, and back in.
        (g.x, g.y) = (6, 6);
        walk(&mut g, Pad::DOWN);
        run(&mut g, 0, 60);
        assert_eq!((g.map, g.x, g.y), (WICK, 3, 15));
        walk(&mut g, Pad::LEFT);
        run(&mut g, 0, 60);
        assert_eq!((g.map, g.x, g.y), (PROVING, 6, 6));
    }

    #[test]
    fn a_keeper_waits_at_the_gate_then_fights_and_stays_beaten() {
        let mut g = at(3, 6, LEFT, &[20], &[]);
        walk(&mut g, Pad::LEFT);
        assert!(g.idle() && (g.x, g.y) == (2, 6), "a waiting keeper doesn't stop anyone");
        (g.x, g.y, g.dir) = (2, 4, UP);
        press(&mut g, Pad::A);
        assert!(!read(&mut g) && !g.flags[GUARD]);
        g.flags[OATH] = true;
        (g.x, g.y) = (3, 6);
        walk(&mut g, Pad::LEFT);
        assert!(read(&mut g), "now they do");
        assert_eq!(g.arena().unwrap().b.foe, Foe::Keeper(GUARD));
        assert_eq!(g.arena().unwrap().b.sky, Weather::Rain, "the weather of the place");
        g.finish(Outcome::Won);
        // The win and the coins are in the save before a word has been read, and only once.
        let s = g.save_out.clone().unwrap();
        assert!(!g.idle() && s.contains("coins 1070\n"), "{s}");
        let h = resume(&s);
        assert!(h.flags[GUARD] && h.coins == 1070);
        read(&mut g);
        assert_eq!((g.coins, g.flags[GUARD], g.map), (1070, true, PROVING));
        assert_eq!(super::super::line(PROVING, 'K', &g.flags), None);
        g.flags[DAWN] = true;
        assert_eq!(super::super::line(PROVING, 'K', &g.flags), Some("What a morning."));
        walk(&mut g, Pad::RIGHT);
        walk(&mut g, Pad::LEFT);
        assert!(g.idle());
    }

    #[test]
    fn a_friendly_bout_costs_nothing() {
        let mut g = at(10, 6, RIGHT, &[31, 30, 8], &[]);
        g.story.first = Some(4);
        g.level = 1;
        walk(&mut g, Pad::RIGHT);
        assert!(read(&mut g));
        let b = &g.arena().unwrap().b;
        assert_eq!(
            (b.sky, b.theirs[0].sp, b.theirs[0].lvl),
            (Weather::Gale, 3, 28),
            "their own sky, the kin with the edge, grown for a late arrival"
        );
        g.finish(Outcome::Lost);
        assert!(!read(&mut g), "no second bout straight away");
        assert_eq!((g.map, g.x, g.y, g.coins, g.flags[RIVAL]), (PROVING, 11, 6, 1000, false));
        assert!(g.party.iter().all(|k| k.hp == k.max_hp()));
        // Walking up and down in front of them changes nothing, but speaking to them does.
        walk(&mut g, Pad::UP);
        assert!(g.idle());
        walk(&mut g, Pad::UP);
        press(&mut g, Pad::A);
        assert!(read(&mut g));
        g.finish(Outcome::Won);
        read(&mut g);
        assert!(g.flags[RIVAL] && g.coins == 1000, "a friendly bout pays nothing either");
        // Anyone else still sends you home.
        let mut g = at(3, 6, LEFT, &[20], &[OATH]);
        walk(&mut g, Pad::LEFT);
        assert!(read(&mut g));
        g.finish(Outcome::Lost);
        assert_eq!((g.map, g.coins), (LODGE, 900));
    }

    #[test]
    fn hooks_run_and_saves_keep_what_a_chunk_asks_for() {
        let mut g = at(1, 6, LEFT, &[20], &[]);
        assert_eq!(g.story.proving.arrivals, 1);
        press(&mut g, Pad::A);
        assert_eq!(g.story.proving.taps, 100, "poke comes first");
        walk(&mut g, Pad::RIGHT);
        assert_eq!(g.story.proving.steps, 1);
        g.story.proving.wards = true;
        assert!(g.blocked(PROVING, 5, 6) && !g.blocked(WICK, 5, 6));
        (g.x, g.y, g.dir) = (6, 6, UP);
        press(&mut g, Pad::A);
        assert_eq!(g.story.proving.taps, 101);
        assert!(g.blocked(PROVING, 6, 5) && !g.blocked(PROVING, 9, 5), "a jar blocks the way, chalk doesn't");
        (g.x, g.y, g.dir) = (9, 6, UP);
        press(&mut g, Pad::A);
        assert!(!g.idle(), "but chalk can be looked at");
        read(&mut g);
        // Someone whose deeds are code.
        (g.x, g.y, g.dir) = (3, 6, UP);
        press(&mut g, Pad::A);
        assert!(g.flags[LATE]);
        read(&mut g);
        let h = resume(&g.to_save());
        assert_eq!((h.story.proving.taps, h.story.proving.steps), (101, 0));
        assert_eq!(resume(&g.to_save().replace("proving 101", "proving oops")).story.proving.taps, 0);
    }

    #[test]
    fn scenes_wait_travel_and_play() {
        let mut g = at(6, 6, UP, &[20], &[]);
        g.ev.extend([
            Ev::Wait(10),
            Ev::Do(|g| g.story.proving.taps = 7),
            Ev::Show(&SUNRISE),
            Ev::Go(PROVING, 9, 6, LEFT),
        ]);
        run(&mut g, 0, 9);
        assert_eq!(g.story.proving.taps, 0);
        run(&mut g, 0, 25);
        assert_eq!(g.story.proving.taps, 7);
        assert!(!g.in_world(), "the scene fills the screen");
        run(&mut g, 0, 150);
        assert!(g.idle() && (g.x, g.y, g.dir) == (9, 6, LEFT), "{}", g.debug());
    }

    #[test]
    fn menus_ask_the_chunks() {
        let mut g = at(6, 6, UP, &[20], &[]);
        g.drawing = true;
        let open = |g: &mut Game, row: i32| {
            press(g, Pad::START);
            for _ in 0..row {
                press(g, Pad::DOWN);
            }
            press(g, Pad::A);
        };
        g.story.proving.wards = true;
        open(&mut g, 2);
        assert!(g.idle() && g.toast.1 == "Not here.");
        // The journal's back pages only exist once there is something on them.
        open(&mut g, 5);
        press(&mut g, Pad::A);
        assert!(g.debug().contains("menus 3"), "the gold leaf is always there: {}", g.debug());
        press(&mut g, Pad::RIGHT);
        assert!(g.debug().contains("menus 3"), "and the only page so far: {}", g.debug());
        g.flags[DAWN] = true;
        press(&mut g, Pad::RIGHT);
        assert!(g.debug().contains("menus 3"));
        press(&mut g, Pad::A);
        press(&mut g, Pad::RIGHT);
        assert_eq!(g.story.proving.taps, 10);
        for _ in 0..3 {
            press(&mut g, Pad::B);
        }
        assert!(g.idle());
        // Things used from the bag are noticed.
        g.party[0].hp = 1;
        open(&mut g, 1);
        assert!(DEW == 0);
        press(&mut g, Pad::A);
        press(&mut g, Pad::A);
        assert_eq!(g.story.proving.used, 1);
    }

    #[test]
    fn a_trick_can_change_every_part_of_a_turn() {
        let new = || Battle::under(Weather::Rain, Foe::Rare(LEGEND), vec![Kin::new(3, 40)], vec![Kin::new(3, 30)]);
        let mut rng = Rng(5);
        let mut b = new();
        assert_eq!((b.sky, b.notes[0]), (Weather::Fog, 3));
        assert!(b.affordable(0, 0) && !b.affordable(0, 1), "only the first move is allowed");
        assert_eq!(b.bond_chance(LANTERN), 100);
        for k in b.mine.iter_mut().chain(&mut b.theirs) {
            k.hp = k.max_hp() - 20;
        }
        b.steps.clear();
        b.turn(Action::Move(0), &mut rng);
        let first = b.steps.iter().find_map(|s| if let Step::Say(s) = s { Some(s.clone()) } else { None }).unwrap();
        assert!(first.contains(b.kin(1).name()), "the foe went first: {first}");
        assert!(b.turns == 1 && b.used[0].is_some());
        // The second turn it braces, whatever it would rather do.
        b.turn(Action::Move(0), &mut rng);
        assert!(matches!(b.acts[1], Some(Action::Brace)));
        for left in [2, 1] {
            b.turn(Action::Brace, &mut rng);
            assert_eq!((b.notes[0], b.over), (left, None));
        }
        b.turn(Action::Brace, &mut rng);
        assert_eq!(b.over, Some(Outcome::Caught));
        // Every other battle is left alone.
        let b = Battle::under(Weather::Rain, Foe::Wild, vec![Kin::new(3, 20)], vec![Kin::new(6, 20)]);
        assert!(b.trick.is_none() && b.sky == Weather::Rain && b.bond_chance(BRIGHT) < 100);
    }

    /// Where the bag is counted, the count goes down with every use, and at nought nothing more comes out.
    #[test]
    fn a_ration_limits_the_bag() {
        let mut b = Battle::new(Foe::Keeper(GUARD), vec![Kin::new(3, 40), Kin::new(1, 40)], vec![Kin::new(6, 5)]);
        b.ration = Some(1);
        b.mine[1].hp = 0;
        let (mut a, mut bag, mut rng, mut syn) =
            (Arena::new(b, Biome::Indoor, true), [3; N_ITEMS], Rng(4), Synth::new());
        let mut p = Pad::default();
        let mut tap = |a: &mut Arena, b: u16| {
            for x in [b, 0] {
                p.feed(x);
                a.tick(&p, &mut bag, &mut rng, &mut syn);
            }
        };
        let ready = |a: &mut Arena, tap: &mut dyn FnMut(&mut Arena, u16)| {
            for _ in 0..900 {
                if a.screen().0 == 1 {
                    return;
                }
                tap(a, Pad::A);
            }
        };
        ready(&mut a, &mut tap);
        let before = a.b.ration;
        // Bag, Emberseed, the second kin.
        let mut c = crate::engine::gfx::Canvas::new();
        for _ in 0..2 {
            for _ in 0..2 {
                if a.screen() != (1, 2) {
                    tap(&mut a, Pad::RIGHT);
                }
            }
            tap(&mut a, Pad::A);
            for _ in 0..EMBERSEED {
                tap(&mut a, Pad::DOWN);
            }
            a.draw(&mut c, &[3; N_ITEMS], 1);
            tap(&mut a, Pad::A);
            tap(&mut a, Pad::DOWN);
            tap(&mut a, Pad::A);
            for _ in 0..3 {
                if a.screen().0 == 4 {
                    tap(&mut a, Pad::B);
                }
            }
            if a.b.over.is_some() {
                break;
            }
            ready(&mut a, &mut tap);
            a.b.mine[1].hp = 0;
        }
        assert_eq!((before, a.b.ration), (Some(1), Some(0)));
        assert_eq!(bag.iter().sum::<i32>(), 3 * N_ITEMS as i32 - 1);
    }

    #[test]
    fn a_legend_beyond_the_old_256_saves_and_shows() {
        let mut g = at(6, 6, UP, &[20], &[]);
        let rows = |g: &Game| g.debug_kinds();
        assert_eq!(rows(&g), 256);
        g.ev.push_back(Ev::Join(WICKERLORN, 44));
        // Already kept, even if the game closes now.
        let h = resume(&g.to_save());
        assert_eq!((h.party.len(), h.party[1].sp, h.party[1].lvl), (2, WICKERLORN, 44));
        assert!(h.friend[256] && h.seen[256] && !h.seen[257]);
        assert_eq!(rows(&h), 257);
        read(&mut g);
        assert_eq!(g.party[1], h.party[1], "the kin in the save is the very one that joins");
    }
}
