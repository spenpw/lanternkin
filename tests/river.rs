//! Solmark's river country: how the coast's light opens it, the town that moves, the river's own light, and old saves.
mod common;

use common::{boot, mark, resume, run, tap, voyage::*};
use lanternkin::{
    battle::Kin,
    data::*,
    features::{
        skills::{landing, taught_by, ROADS},
        solmark::raft::Mooring::{self, *},
    },
    flags::{river::*, solmark::*},
    game::*,
    story,
    world::maps::*,
};
use std::collections::HashSet;

const ALL_OF_THE_WALK: [usize; 5] = [WALK, WALK + 1, WALK + 2, WALK + 3, WALK + 4];

/// Landed, with the bill of sale read. More flags on top of that, if wanted.
fn landed(more: &[usize]) -> Game {
    ready(&[&[CAST_OFF, ACROSS, LANDED, BILL], more].concat())
}

/// The coast is lit, and the town lies here.
fn upriver(mooring: Mooring, more: &[usize]) -> Game {
    let mut g = landed(&[&ALL_OF_THE_WALK[..], &[TINE, COAST_LIT], more].concat());
    mooring.settle(&mut g.flags);
    g
}

/// What happens after this keeper has been beaten, talk and all.
fn beaten(g: &mut Game, keeper: usize) {
    g.flags[keeper] = true;
    g.debug_event(Event::Do(story::duel(keeper).unwrap().then.expect("something happens")));
    agree(g);
}

fn town_square() -> (usize, i32, i32) {
    let (x, y) = landing(RAFTERING).unwrap();
    (RAFTERING, x, y)
}

// ---------------------------------------------------------------- the coast's light

#[test]
fn the_coast_gets_its_light_back_and_the_river_opens() {
    let lockmouth = (LOCKMOUTH, 26, 10);
    let mut g = landed(&ALL_OF_THE_WALK);
    assert!(!maps_of(&about(&g, lockmouth, true)).contains(&SEDGEWAYS));
    g = at(&g, (LAMPWALK, 7, 6), UP);
    beaten(&mut g, TINE);
    assert!(g.flags[COAST_LIT], "{}", g.debug());
    for swims in [false, true] {
        let maps = maps_of(&about(&g, lockmouth, swims));
        assert!(maps.contains(&SEDGEWAYS) && maps.contains(&RAFTERING) && maps.contains(&MILL), "{maps:?}");
    }
    assert!(boot(&g.to_save(), 5, 200).flags[COAST_LIT]);
}

/// The game may be closed after a Warden is beaten and before the talking is over. Both lights burn all the same.
#[test]
fn a_scene_cut_short_still_ends_well() {
    let g = at(&landed(&[&ALL_OF_THE_WALK[..], &[TINE]].concat()), (LAMPWALK, 7, 6), UP);
    assert!(g.flags[COAST_LIT]);
    let g = at(&upriver(Top, &[LOG, LOCKE]), (SLUICES, 6, 5), UP);
    assert!(g.flags[RIVER_LIT]);
}

/// The lamps are lit by going under the town, and that is only thought of once the bill has been read.
#[test]
fn nobody_goes_under_the_town_before_reading_the_bill() {
    let mut g = landed(&[]);
    assert!(maps_of(&about(&g, (DIMHAVEN, 25, 30), false)).contains(&LAMPWALK));
    g.flags[BILL] = false;
    assert!(!maps_of(&about(&g, (DIMHAVEN, 25, 30), false)).contains(&LAMPWALK));
}

// ---------------------------------------------------------------- the town that moves

/// The doors out of town that are there just now.
fn gangways(g: &Game) -> Vec<char> {
    let there = |mark: &char| {
        let (x, y) = common::mark(RAFTERING, *mark);
        matches!(g.here(RAFTERING, x, y), Some(Entity::Warp(..)))
    };
    ['1', '6', '7'].into_iter().filter(there).collect()
}

/// Whatever a save has in it, the town is in one place and has one way out, and the far side of it leads back.
#[test]
fn the_town_is_always_somewhere() {
    for (mid, high) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut g = upriver(Low, &[]);
        (g.flags[MID], g.flags[HIGH]) = (mid, high);
        let g = at(&g, town_square(), DOWN);
        let ways = gangways(&g);
        assert_eq!(ways.len(), 1, "{mid} {high}: {ways:?}");
        let (x, y) = mark(RAFTERING, ways[0]);
        let Some(Entity::Warp(to, letter, dir)) = g.here(RAFTERING, x, y) else {
            unreachable!()
        };
        let (bx, by) = mark(*to, *letter);
        assert!(matches!(g.here(*to, bx, by), Some(Entity::Warp(RAFTERING, back, _)) if *back == ways[0]));
        assert!(!g.blocked(*to, bx + delta(*dir).0, by + delta(*dir).1));
    }
}

/// Wherever somebody gets to, on foot or swimming, wherever the town lies, they can get back to the ship: on foot, or by
/// turning a wheel that they can walk to.
#[test]
fn nobody_is_stranded_on_the_river() {
    let (x, y) = mark(DIMHAVEN, 'M');
    let pier = (DIMHAVEN, x + 1, y);
    for more in [vec![], vec![LOG, DIMMERS], vec![LOG, DIMMERS, LOCKE, RIVER_LIT]] {
        for swims in [false, true] {
            // Everywhere that anybody could be, however the town has gone back and forth before.
            let towns = Mooring::ALL.map(|mooring| {
                let mut g = upriver(mooring, &more);
                g.cleared.fill(swims);
                g
            });
            let far: HashSet<_> = towns.iter().flat_map(|g| about(g, town_square(), swims)).collect();
            assert!((DIMHAVEN..=SLUICES).all(|map| maps_of(&far).contains(&map)));
            for g in &towns {
                let home = about(g, pier, swims);
                for spot in far.iter().filter(|p| (p.1 + p.2 * 3) % 7 == 0 && !g.blocked(p.0, p.1, p.2)) {
                    if home.contains(spot) {
                        continue;
                    }
                    // No way back from here just now, so there's a wheel to be walked to, and it brings the town.
                    let near = about(g, *spot, swims);
                    let sent_for = [(SEDGEWAYS, 'Z', Low), (SEDGEWAYS, 'y', Middle), (WATERSTAIR, 'Z', Top)]
                        .into_iter()
                        .filter(|&(map, wheel, _)| {
                            let (x, y) = mark(map, wheel);
                            (0..4).map(delta).any(|(dx, dy)| near.contains(&(map, x + dx, y + dy)))
                        })
                        .any(|(_, _, mooring)| {
                            let town = &towns[mooring as usize];
                            about(town, *spot, swims).contains(&town_square())
                        });
                    // In town itself there's always Bess.
                    assert!(sent_for || near.contains(&town_square()), "stuck at {spot:?}");
                }
            }
        }
    }
}

/// From every landing, by the wheels and by the tiller, with the buttons.
#[test]
fn the_town_comes_when_it_is_called() {
    for (map, wheel, here) in [(SEDGEWAYS, 'Z', Low), (SEDGEWAYS, 'y', Middle), (WATERSTAIR, 'Z', Top)] {
        for from in Mooring::ALL {
            let mut g = at(&upriver(from, &[]), (map, 0, 0), DOWN);
            talk(&mut g, wheel);
            assert_eq!(Mooring::now(&g.flags), here, "called from {from:?}");
            assert!(!g.blocked(g.map, g.x, g.y) && maps_of(&about(&g, (g.map, g.x, g.y), false)).contains(&RAFTERING));
            assert_eq!(Mooring::now(&boot(&g.to_save(), 5, 200).flags), here);
        }
    }
    // Yes to the first thing that she offers: up from the road, up from the Holm, down from the Stair.
    let mut g = at(&upriver(Low, &[]), town_square(), DOWN);
    for next in [Middle, Top, Middle, Top] {
        talk(&mut g, 'A');
        assert_eq!((g.map, Mooring::now(&g.flags)), (RAFTERING, next));
    }
}

/// Turning a wheel may be cut short at any moment, by closing the game.
#[test]
fn a_save_made_while_the_town_moves_is_a_good_one() {
    let mut g = at(&upriver(Top, &[]), (SEDGEWAYS, 0, 0), DOWN);
    let (x, y) = mark(SEDGEWAYS, 'Z');
    g = at(&g, (SEDGEWAYS, x, y + 1), UP);
    assert!(!g.blocked(SEDGEWAYS, g.x, g.y));
    for frame in 0..600 {
        run(&mut g, if frame % 8 < 2 { Pad::A } else { 0 }, 1);
        if frame % 5 == 0 {
            let back = Game::new(5, Some(&g.to_save()));
            assert!(back.has_save() && !back.blocked(back.map, back.x, back.y));
            assert_eq!(gangways(&back).len(), 1);
            assert_eq!((back.map, back.x, back.y), (SEDGEWAYS, x, y + 1));
        }
    }
    assert_eq!(Mooring::now(&g.flags), Low);
}

/// Losing up here means waking at the Floating Hearth, wherever that is by then, with a way out.
#[test]
fn a_lost_battle_ends_in_a_bed_with_a_way_out() {
    for mooring in Mooring::ALL {
        let mut g = at(&upriver(mooring, &[]), (HRAFT, 10, 7), UP);
        g.party = vec![Kin::new(4, 3)];
        talk(&mut g, '2');
        assert_eq!(home(&g).0, HRAFT);
        let mut g = at(&g, (SLUICES, 7, 58), UP);
        g.debug_event(Event::Do(|g| g.duel(BRISA)));
        agree(&mut g);
        assert!(!g.flags[BRISA]);
        assert_eq!(g.map, HRAFT, "{}", g.debug());
        let far = maps_of(&about(&g, (g.map, g.x, g.y), false));
        assert!(far.contains(&RAFTERING) && (far.contains(&SEDGEWAYS) || far.contains(&WATERSTAIR)));
    }
}

/// Buttons at random, all over the moving town and its landings, never end up in a wall or in a town with no way out.
#[test]
fn a_restless_player_never_gets_lost_in_it() {
    let mut dice = lanternkin::battle::Rng(41);
    for (map, letter) in [(RAFTERING, 'A'), (SEDGEWAYS, 'Z'), (SEDGEWAYS, 'y'), (WATERSTAIR, 'Z')] {
        let (x, y) = mark(map, letter);
        let mut g = upriver(Low, &[]);
        let spot = (0..4).map(delta).map(|(dx, dy)| (map, x + dx, y + dy)).find(|p| !g.blocked(p.0, p.1, p.2));
        g = at(&g, spot.unwrap(), DOWN);
        for _ in 0..1500 {
            let buttons = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::A, Pad::A][dice.below(6) as usize];
            let long = 1 + dice.below(24) as usize;
            run(&mut g, buttons, long);
            run(&mut g, 0, 2);
            if g.idle() {
                assert!(!g.blocked(g.map, g.x, g.y) || g.wet(g.map, g.x, g.y), "{} {} {}", g.map, g.x, g.y);
                assert_eq!(gangways(&g).len(), 1);
            }
        }
    }
}

// ---------------------------------------------------------------- the river's light

#[test]
fn hester_waits_until_the_log_is_read() {
    let mut g = at(
        &upriver(Top, &[&[BRISA][..], &(SLUICE..SLUICE + 4).collect::<Vec<_>>()].concat()),
        (SLUICES, 6, 5),
        UP,
    );
    tap(&mut g, Pad::A);
    agree(&mut g);
    assert!(!g.flags[LOCKE] && g.arena().is_none());

    // The log is nobody's business until the two in front of it have been beaten.
    let mut g = at(&g, (EVENING, 22, 4), UP);
    talk(&mut g, 'L');
    assert!(!g.flags[LOG]);
    beaten(&mut g, DIMMERS);
    talk(&mut g, 'L');
    assert!(g.flags[LOG]);

    let mut g = at(&g, (SLUICES, 6, 5), UP);
    tap(&mut g, Pad::A);
    for _ in 0..200 {
        if g.arena().is_some() {
            break;
        }
        tap(&mut g, Pad::A);
        run(&mut g, 0, 10);
    }
    assert!(g.arena().is_some(), "she won't have a battle: {}", g.debug());
}

/// It goes up on the town's own mast, and the player is there to see it, whichever landing that is at.
#[test]
fn the_river_light_goes_up_the_mast() {
    for mooring in Mooring::ALL {
        let mut g = at(&upriver(mooring, &[LOG, DIMMERS]), (SLUICES, 6, 5), UP);
        beaten(&mut g, LOCKE);
        assert!(g.flags[RIVER_LIT] && g.map == RAFTERING, "{}", g.debug());
        assert!(!g.blocked(g.map, g.x, g.y));
        assert_eq!(Mooring::now(&g.flags), mooring);
        let after = resume(&g.to_save(), 5, 200);
        assert!(after.flags[RIVER_LIT] && after.idle());
    }
}

/// The jungle's roots lie on the road until there's a light to cut by, by land and by water, whatever else has been done.
#[test]
fn the_jungle_stays_shut_until_the_river_is_lit() {
    let mut g = upriver(Top, &[LOG, DIMMERS]);
    g.cleared.fill(true);
    let (_, roots) = mark(WATERSTAIR, 'J');
    let past = |far: &HashSet<(usize, i32, i32)>| {
        far.iter().any(|p| p.0 == WATERSTAIR && (41..46).contains(&p.1) && p.2 <= roots)
    };
    let far = about(&g, town_square(), true);
    assert!(!past(&far) && !maps_of(&far).contains(&TANGLE));
    for flag in [LOCKE, RIVER_LIT] {
        g.flags[flag] = true;
    }
    let far = about(&g, town_square(), false);
    assert!(past(&far) && maps_of(&far).contains(&TANGLE));
}

// ---------------------------------------------------------------- favours

/// Each is asked for, and done, by talking to whoever asks.
#[test]
fn the_favours_over_there_can_be_done() {
    for (favour, map, friend) in [(10, DIMHAVEN, Some(278)), (11, SEDGEWAYS, Some(285)), (12, RAFTERING, None)] {
        assert_eq!(QUESTS[favour].place, MAPS[map].name);
        let asker = MAPS[map].entities.iter().find(|e| matches!(e.2, Entity::Asker(q, ..) if q == favour));
        let letter = asker.expect("somebody asks").0;
        let mut g = at(&upriver(Low, &[]), (map, 0, 0), DOWN);
        talk(&mut g, letter);
        assert_eq!(g.quests[favour].0, 1, "{}", QUESTS[favour].name);
        talk(&mut g, letter);
        assert_eq!(g.quests[favour].0, 1, "done for nothing");
        match friend {
            Some(kind) => {
                g.party.push(Kin::new(kind, 40));
                g.friend[kind as usize] = true;
            }
            None => g.mats.fill(20),
        }
        talk(&mut g, letter);
        assert_eq!(g.quests[favour].0, 2, "{}", QUESTS[favour].name);
    }
}

// ---------------------------------------------------------------- old saves

/// The rest of the line that starts with this word.
fn row<'a>(save: &'a str, name: &str) -> &'a str {
    save.lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Saves from before the river, one of them made on the coast with a third of all nooks open. Every line comes back as it
/// was, and the ones that have grown only have noughts at the end: nobody finds a box open that they never opened.
#[test]
fn saves_from_before_the_river_keep_everything() {
    for old in [include_str!("old_save.txt"), include_str!("old_save_coast.txt")] {
        let g = Game::new(1, Some(old));
        assert!(g.has_save());
        let new = g.to_save();
        for name in ["flags", "seen", "friend", "been", "quests", "cleared"] {
            if !old.lines().any(|line| line.starts_with(name)) {
                continue;
            }
            let mut was = row(old, name).to_string();
            let is = row(&new, name);
            if name == "cleared" {
                // The roads that somebody with these beacons must have been taught, as ever: nothing to do with the river.
                for road in ROADS.iter().filter(|road| g.flags[F_BEACON + taught_by(road.skill)]) {
                    was.replace_range(road.nook..road.nook + 1, "1");
                }
            }
            assert!(is.starts_with(&was), "{name}\n{was}\n{is}");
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
        assert!(g.cleared[125..].iter().all(|open| !open));
    }
    let g = resume(include_str!("old_save_coast.txt"), 5, 200);
    assert!(g.map == LOCKMOUTH && !g.flags[COAST_LIT] && Mooring::now(&g.flags) == Low);
    assert!(g.cleared[124] && g.cleared[1] && !g.cleared[0]);
    assert!(maps_of(&about(&g, (g.map, g.x, g.y), false)).contains(&LAMPWALK));
}
