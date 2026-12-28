//! Solmark's jungle: the road that opens with the river's light, bridges let down from the far side, a contract with a
//! back, the town's one lamp, and old saves.
mod common;

use common::{boot, mark, resume, run, tap, voyage::*};
use lanternkin::{
    battle::Kin,
    data::*,
    features::skills::landing,
    flags::{jungle::*, river::*, solmark::*},
    game::*,
    story,
    world::maps::*,
};
use std::collections::HashSet;

const ROOTS_GONE: [usize; 14] = [
    CAST_OFF,
    ACROSS,
    LANDED,
    BILL,
    WALK,
    WALK + 1,
    WALK + 2,
    WALK + 3,
    WALK + 4,
    TINE,
    COAST_LIT,
    LOG,
    LOCKE,
    RIVER_LIT,
];
const ALL_READ: [usize; 5] = [TALLIERS, CONTRACT, KNOTS, KNOTS + 1, KNOTS + 2];
const PLACES: [usize; 8] = [TANGLE, SWALLOWED, BLOOMS, OVERLEAF, HLEAF, LEAFHOMES, ROPEOFFICE, ROPEWALK];

/// The river is lit, and the town that floats lies at the Water Stair. More flags on top of that, if wanted.
fn upcountry(more: &[usize]) -> Game {
    ready(&[&ROOTS_GONE[..], &[HIGH], more].concat())
}

fn beaten(g: &mut Game, keeper: usize) {
    g.flags[keeper] = true;
    g.debug_event(Event::Do(story::duel(keeper).unwrap().then.expect("something happens")));
    agree(g);
}

fn town_square() -> Spot {
    let (x, y) = landing(OVERLEAF).unwrap();
    (OVERLEAF, x, y)
}

fn way_in() -> Spot {
    let (x, y) = mark(TANGLE, '1');
    (TANGLE, x, y - 1)
}

// ---------------------------------------------------------------- getting about

/// Whatever has been let down, on foot or swimming, everywhere can be got to, and there's a way back to the ship from all
/// of it. Only the end of the road, behind the dune, is shut.
#[test]
fn everywhere_can_be_reached_and_left() {
    for rolls in [&[][..], &[ROLLS], &[ROLLS + 1], &[ROLLS, ROLLS + 1]] {
        for swims in [false, true] {
            let mut g = upcountry(rolls);
            g.cleared.fill(swims);
            let far = about(&g, way_in(), swims);
            assert!(far.contains(&town_square()));
            for map in PLACES.into_iter().chain([WATERSTAIR, RAFTERING]) {
                assert!(maps_of(&far).contains(&map), "{rolls:?}: no way to {}", MAPS[map].name);
            }
            for spot in far.iter().filter(|p| PLACES.contains(&p.0) && (p.1 + p.2 * 5) % 23 == 0) {
                assert!(about(&g, *spot, swims).contains(&way_in()), "{rolls:?}: stuck at {spot:?}");
            }
            let (x, y) = mark(BLOOMS, 'D');
            assert!(far.iter().all(|p| p.0 != BLOOMS || !(x - 1..x + 5).contains(&p.1) || p.2 > y));
        }
    }
}

/// People, posts, knots, signs and boxes: somebody can stand next to every one.
#[test]
fn everybody_can_be_talked_to() {
    let mut g = upcountry(&[]);
    g.cleared.fill(true);
    let far = about(&g, way_in(), true);
    for map in PLACES {
        for (letter, _, entity) in MAPS[map].entities {
            if matches!(entity, Entity::Warp(..) | Entity::If(..) | Entity::Piece(_)) {
                continue;
            }
            let (x, y) = mark(map, *letter);
            // Beyond the first room of the hall it's the puzzle tests that walk.
            if map == ROPEWALK && y < 51 {
                continue;
            }
            let near = (0..4).map(delta).any(|(dx, dy)| far.contains(&(map, x + dx, y + dy)));
            assert!(near, "nobody can get to {letter} in {}", MAPS[map].name);
        }
    }
}

/// The short bridges come down with the buttons, from the far side only, for good, and really are shorter.
#[test]
fn the_short_bridges_come_down_and_stay_down() {
    for (map, flag) in [(TANGLE, ROLLS), (BLOOMS, ROLLS + 1)] {
        let mut g = at(&upcountry(&[]), (map, 0, 0), DOWN);
        let (bx, by) = mark(map, 'j');
        assert!(g.blocked(map, bx, by));
        talk(&mut g, 'P');
        assert!(g.flags[flag] && !g.blocked(map, bx, by) && !g.blocked(g.map, g.x, g.y), "{}", g.debug());
        let again = boot(&g.to_save(), 5, 200);
        assert!(again.flags[flag] && !again.blocked(map, bx, by));
        // Talking to the post again takes nothing back.
        talk(&mut g, 'P');
        assert!(g.flags[flag]);
    }
}

/// Closing the game at any moment while a bridge comes down leaves the player on firm ground.
#[test]
fn a_save_made_while_a_bridge_falls_is_a_good_one() {
    let (x, y) = mark(TANGLE, 'P');
    let mut g = at(&upcountry(&[]), (TANGLE, x, y - 1), DOWN);
    for frame in 0..500 {
        run(&mut g, if frame % 8 < 2 { Pad::A } else { 0 }, 1);
        if frame % 5 == 0 {
            let back = Game::new(5, Some(&g.to_save()));
            assert!(back.has_save() && (back.map, back.x, back.y) == (TANGLE, x, y - 1));
        }
    }
    assert!(g.flags[ROLLS]);
}

/// Losing in the jungle means waking at the Hammock Hearth, with a way out.
#[test]
fn a_lost_battle_ends_in_a_hammock() {
    let mut g = at(&upcountry(&[]), (HLEAF, 9, 7), UP);
    g.party = vec![Kin::new(4, 3)];
    talk(&mut g, '2');
    assert_eq!(home(&g).0, HLEAF);
    let mut g = at(&g, (ROPEWALK, 7, 55), UP);
    g.debug_event(Event::Do(|g| g.duel(TWINE)));
    agree(&mut g);
    assert!(!g.flags[TWINE] && g.map == HLEAF, "{}", g.debug());
    assert!(maps_of(&about(&g, (g.map, g.x, g.y), false)).contains(&WATERSTAIR));
}

/// Buttons at random by the posts, on the bridges and up in the town never end in a wall or over the edge.
#[test]
fn a_restless_player_never_falls_off() {
    let mut dice = lanternkin::battle::Rng(43);
    for start in [(TANGLE, 41, 17), (TANGLE, 10, 22), (BLOOMS, 32, 12), (OVERLEAF, 23, 15), (OVERLEAF, 36, 26)] {
        let mut g = at(&upcountry(&[]), start, DOWN);
        for _ in 0..1500 {
            let buttons = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::A][dice.below(5) as usize];
            let long = 1 + dice.below(24) as usize;
            run(&mut g, buttons, long);
            run(&mut g, 0, 2);
            if g.idle() {
                assert!(!g.blocked(g.map, g.x, g.y) || g.wet(g.map, g.x, g.y), "{} {} {}", g.map, g.x, g.y);
            }
        }
    }
}

// ---------------------------------------------------------------- the bargain

/// The contract is nobody's business until the two in front of it are beaten. The knots may be read before or after.
#[test]
fn the_contract_and_the_knots_can_be_read_in_any_order() {
    let knots = [(TANGLE, KNOTS), (OVERLEAF, KNOTS + 1), (BLOOMS, KNOTS + 2)];
    for before in 0..=3 {
        let mut g = upcountry(&[]);
        let read = |g: &mut Game, (map, flag): (usize, usize)| {
            *g = at(g, (map, 0, 0), DOWN);
            talk(g, 'k');
            assert!(g.flags[flag]);
        };
        for knot in &knots[..before] {
            read(&mut g, *knot);
        }
        g = at(&g, (ROPEOFFICE, 9, 6), UP);
        talk(&mut g, 'C');
        assert!(!g.flags[CONTRACT]);
        beaten(&mut g, TALLIERS);
        talk(&mut g, 'C');
        assert!(g.flags[CONTRACT]);
        for knot in &knots[before..] {
            read(&mut g, *knot);
        }
        assert!(ALL_READ.iter().all(|flag| g.flags[*flag]));
    }
}

/// Hitch has no battle for anybody until every one of the things he ought to know has been found out.
#[test]
fn hitch_waits_until_there_is_nothing_left() {
    let solved: Vec<usize> = (ROPES..ROPES + 4).chain([TWINE]).collect();
    for missing in ALL_READ.iter().skip(1).copied().map(Some).chain([None]) {
        let known: Vec<usize> =
            ALL_READ.into_iter().filter(|flag| Some(*flag) != missing).chain(solved.clone()).collect();
        let (x, y) = mark(ROPEWALK, 'H');
        let mut g = at(&upcountry(&known), (ROPEWALK, x, y + 1), UP);
        for _ in 0..200 {
            if g.arena().is_some() {
                break;
            }
            tap(&mut g, Pad::A);
            run(&mut g, 0, 10);
        }
        assert_eq!(g.arena().is_some(), missing.is_none(), "without {missing:?}: {}", g.debug());
    }
}

/// One lamp, where all the bridges meet, and the player is there to see it.
#[test]
fn the_town_gets_one_lamp() {
    let mut g = at(&upcountry(&ALL_READ), (ROPEWALK, 6, 5), UP);
    beaten(&mut g, HITCH);
    assert!(g.flags[JUNGLE_LIT] && g.map == OVERLEAF && !g.blocked(g.map, g.x, g.y), "{}", g.debug());
    let after = resume(&g.to_save(), 5, 200);
    assert!(after.flags[JUNGLE_LIT] && after.idle());
}

#[test]
fn a_scene_cut_short_still_ends_well() {
    let g = at(&upcountry(&[&ALL_READ[..], &[HITCH]].concat()), (ROPEWALK, 6, 5), UP);
    assert!(g.flags[JUNGLE_LIT]);
}

// ---------------------------------------------------------------- favours

/// Each is asked for, and done, by talking to whoever asks.
#[test]
fn the_favours_in_the_jungle_can_be_done() {
    for (favour, map, friend) in [(13, TANGLE, Some(291)), (14, OVERLEAF, None), (15, BLOOMS, Some(299))] {
        assert_eq!(QUESTS[favour].place, MAPS[map].name);
        let mut g = at(&upcountry(&[]), (map, 0, 0), DOWN);
        talk(&mut g, 'Q');
        assert_eq!(g.quests[favour].0, 1, "{}", QUESTS[favour].name);
        talk(&mut g, 'Q');
        assert_eq!(g.quests[favour].0, 1, "done for nothing");
        match friend {
            Some(kind) => {
                g.party.push(Kin::new(kind, 40));
                g.friend[kind as usize] = true;
            }
            None => g.mats.fill(20),
        }
        talk(&mut g, 'Q');
        assert_eq!(g.quests[favour].0, 2, "{}", QUESTS[favour].name);
    }
}

// ---------------------------------------------------------------- old saves

fn row<'a>(save: &'a str, name: &str) -> &'a str {
    save.lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// A save made up the river, in the last version without a jungle. Every line comes back as it was, and the ones that have
/// grown only have noughts at the end.
#[test]
fn a_save_from_before_the_jungle_keeps_everything() {
    let old = include_str!("old_save_river.txt");
    let g = Game::new(1, Some(old));
    assert!(g.has_save());
    let new = g.to_save();
    for name in ["flags", "seen", "friend", "been", "quests", "cleared"] {
        let (was, is) = (row(old, name), row(&new, name));
        assert!(is.starts_with(was), "{name}\n{was}\n{is}");
        assert!(is[was.len()..].chars().all(|c| c == '0' || c == ' '), "{name}: {is}");
    }
    for name in ["pos", "coins", "bag"] {
        assert_eq!(row(old, name), row(&new, name));
    }
    let kin = |save: &str| -> Vec<String> {
        let ours = |line: &&str| line.starts_with("party") || line.starts_with("lodge");
        save.lines().filter(ours).map(String::from).collect()
    };
    assert_eq!(kin(old), kin(&new));
    assert!(g.cleared[139..].iter().all(|open| !open));
    assert!((JUNGLE_LIT..ROLLS + 2).all(|flag| !g.flags[flag]));
    let g = resume(old, 5, 200);
    let far: HashSet<usize> = maps_of(&about(&g, (g.map, g.x, g.y), false));
    assert!(far.contains(&RAFTERING), "{}", g.debug());
}
