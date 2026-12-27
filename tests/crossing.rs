//! The crossing to Solmark and back: played with the buttons, and searched for anywhere that somebody could be stuck.
mod common;

use common::{boot, mark, moved, run, tap};
use lanternkin::{
    battle::Kin,
    data::*,
    features::skills::{landing, SWIM},
    flags::{quay::QUAY_LIT, solmark::*},
    game::*,
    world::maps::*,
};
use std::collections::{HashSet, VecDeque};

type Spot = (usize, i32, i32);

/// The first story is over, and there's a light to steer by. More flags on top of that, if wanted.
fn ready(more: &[usize]) -> Game {
    let mut g = Game::new(3, None);
    g.party = [5, 19, 11].map(|kind| Kin::new(kind, 60)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END, QUAY_LIT].iter().chain(more) {
        g.flags[*flag] = true;
    }
    g
}

fn at(g: &Game, (map, x, y): Spot, dir: u8) -> Game {
    boot(&moved(&g.to_save(), map, x, y, dir), 5, 200)
}

/// Says yes to everything until there's nothing more to say.
fn agree(g: &mut Game) {
    let started = g.ticks;
    while !g.idle() {
        tap(g, Pad::A);
        assert!(g.ticks < started + 40_000, "stuck: {}", g.debug());
    }
}

/// Where a lost battle would take the player, as the save has it.
fn home(g: &Game) -> Spot {
    let save = g.to_save();
    let line = save.lines().find_map(|line| line.strip_prefix("home ")).expect("every save knows");
    let numbers: Vec<i32> = line.split(' ').map(|n| n.parse().unwrap()).collect();
    (numbers[0] as usize, numbers[1], numbers[2])
}

/// Walks up to whoever or whatever has this letter, and talks to it.
fn talk(g: &mut Game, letter: char) {
    let (x, y) = mark(g.map, letter);
    let from = (0..4).map(|d| (d, (x - delta(d).0, y - delta(d).1))).find(|(_, p)| !g.blocked(g.map, p.0, p.1));
    let (dir, (px, py)) = from.unwrap_or_else(|| panic!("nobody can stand by {letter}"));
    *g = at(g, (g.map, px, py), dir);
    tap(g, Pad::A);
    agree(g);
}

/// Everywhere that can be got to from here without anybody's leave, on foot, and swimming if wanted.
fn about(g: &Game, from: Spot, swims: bool) -> HashSet<Spot> {
    let (mut seen, mut queue) = (HashSet::from([from]), VecDeque::from([from]));
    while let Some((m, x, y)) = queue.pop_front() {
        let mut next = vec![];
        if let Some(&Entity::Warp(to, letter, d)) = g.here(m, x, y) {
            let (wx, wy) = mark(to, letter);
            next.push((to, wx + delta(d).0, wy + delta(d).1));
        }
        for (dx, dy) in (0..4).map(delta) {
            let on = (m, x + dx, y + dy);
            if !g.blocked(m, on.1, on.2) || swims && g.wet(m, on.1, on.2) {
                next.push(on);
            }
        }
        queue.extend(next.into_iter().filter(|on| seen.insert(*on)));
    }
    seen
}

fn maps_of(spots: &HashSet<Spot>) -> HashSet<usize> {
    spots.iter().map(|spot| spot.0).collect()
}

#[test]
fn there_and_back_and_there_again() {
    let mut g = at(&ready(&[]), (QUAY, 46, 30), DOWN);
    talk(&mut g, 'U');
    assert_eq!(g.map, CANDLE);
    talk(&mut g, 'C');
    assert!(g.flags[CAST_OFF] && g.flags[AT_SEA], "{}", g.debug());

    // At sea there's nowhere to get off, and a save made here comes back here.
    let spot = (g.map, g.x, g.y);
    let mut g = at(&g, spot, DOWN);
    assert!(g.flags[AT_SEA] && !g.flags[ACROSS]);
    assert_eq!(maps_of(&about(&g, spot, true)), HashSet::from([CANDLE, BELOWDECK]));

    // A night's sleep, and she has arrived.
    g = at(&g, (BELOWDECK, 9, 5), UP);
    talk(&mut g, 'z');
    assert!(!g.flags[AT_SEA] && g.flags[ACROSS]);
    let (x, y) = mark(CANDLE, '2');
    g = at(&g, (CANDLE, x, y + 1), UP);
    run(&mut g, Pad::UP, 30);
    run(&mut g, 0, 200);
    agree(&mut g);
    assert!(g.map == DIMHAVEN && g.flags[LANDED], "{}", g.debug());

    // From then on it takes one question, each way, from the pier or from the wheel.
    for (letter, home) in [('M', true), ('U', false), ('M', true), ('U', false)] {
        talk(&mut g, letter);
        assert_eq!((g.map, g.flags[ACROSS]), if home { (QUAY, false) } else { (DIMHAVEN, true) });
        let saved = boot(&g.to_save(), 5, 200);
        assert_eq!((saved.map, saved.flags[ACROSS]), (g.map, g.flags[ACROSS]));
    }
    g = at(&g, (CANDLE, 14, 8), DOWN);
    talk(&mut g, 'C');
    assert_eq!((g.map, g.flags[ACROSS]), (QUAY, false));
}

#[test]
fn staying_up_all_night_gets_there_too() {
    let mut g = at(&ready(&[CAST_OFF, AT_SEA]), (CANDLE, 14, 8), DOWN);
    talk(&mut g, 'C');
    assert!(!g.flags[AT_SEA] && g.flags[ACROSS]);
}

#[test]
fn she_waits_for_the_end_of_the_story_and_for_the_light() {
    for missing in [F_END, QUAY_LIT] {
        let mut g = ready(&[]);
        g.flags[missing] = false;
        assert!(!maps_of(&about(&g, (QUAY, 46, 30), true)).contains(&CANDLE));
    }
}

/// Wherever somebody gets to in Solmark, on foot or in the water, they can get back to the hearth and to the ship.
#[test]
fn nobody_is_ever_stranded() {
    for flags in [vec![], vec![BILL], (MERRIN..=PAIR).collect()] {
        let mut g = ready(&[&[CAST_OFF, ACROSS, LANDED], flags.as_slice()].concat());
        for swims in [false, true] {
            g.cleared.fill(swims);
            let (x, y) = mark(DIMHAVEN, 'M');
            let pier = (DIMHAVEN, x + 1, y);
            let far = about(&g, pier, swims);
            let maps = maps_of(&far);
            assert!((DIMHAVEN..=LARDER).chain([CANDLE, BELOWDECK]).all(|map| maps.contains(&map)), "{maps:?}");
            assert!(!maps.contains(&QUAY), "somebody walked home over the sea");
            let hearth = landing(DIMHAVEN).unwrap();
            assert!(far.contains(&(DIMHAVEN, hearth.0, hearth.1)));
            // One spot in seven is plenty, and leaves out none of the corners for long.
            for spot in far.iter().filter(|spot| (spot.1 + spot.2 * 3) % 7 == 0) {
                assert!(about(&g, *spot, swims).contains(&pier), "no way back from {spot:?}");
            }
        }
    }
}

/// The river country is shut until the harbour lamp burns, to swimmers and to everybody else.
#[test]
fn the_river_stays_shut() {
    let mut g = ready(&[CAST_OFF, ACROSS, LANDED, BILL]);
    g.flags[F_SKILL_SWIM] = true;
    g.cleared.fill(true);
    let far = about(&g, (LOCKMOUTH, 26, 10), true);
    let (_, gate) = mark(LOCKMOUTH, 'G');
    assert!(far.iter().all(|spot| spot.0 != LOCKMOUTH || spot.2 > gate));
}

const F_SKILL_SWIM: usize = lanternkin::flags::skills::F_SKILL + SWIM;

/// A save can't disagree with itself about which side of the sea everything is on.
#[test]
fn the_ship_and_the_way_home_are_on_the_same_side_as_the_player() {
    for (map, x, y, across) in [(QUAY, 14, 27, false), (DIMHAVEN, 25, 30, true), (WICK, 6, 9, false)] {
        for bed in [HDIM, HQUAY, LODGE, BELOWDECK] {
            for wrong in [false, true] {
                let mut g = ready(&[CAST_OFF, LANDED]);
                (g.flags[ACROSS], g.flags[AT_SEA]) = (wrong, wrong);
                let save = moved(&g.to_save(), map, x, y, DOWN);
                let was = save.lines().find(|line| line.starts_with("home ")).unwrap();
                let g = boot(&save.replace(was, &format!("home {bed} 10 3")), 5, 200);
                assert_eq!((g.flags[ACROSS], g.flags[AT_SEA]), (across, false));
                let now = home(&g).0;
                assert!(now == BELOWDECK || in_solmark(now) == across, "{}", MAPS[now].name);
            }
        }
    }
}

/// A battle lost before the first rest ashore ends below deck, with the ship still at the pier.
#[test]
fn the_ship_is_home_until_there_is_a_better_one() {
    let mut g = at(&ready(&[CAST_OFF, LANDED]), (QUAY, 46, 30), DOWN);
    talk(&mut g, 'U');
    assert_eq!((g.map, home(&g).0), (DIMHAVEN, BELOWDECK));
    let bed = home(&g);
    assert!(!g.blocked(bed.0, bed.1, bed.2) && about(&g, bed, false).contains(&(DIMHAVEN, 25, 33)));
}

/// What lives in Solmark is met nowhere else, whoever might bring it along.
#[test]
fn the_new_kin_stay_across_the_sea() {
    let new = |kind: usize| kind >= FIRST_OF_SOLMARK;
    let mut g = ready(&[CAST_OFF, LANDED]);
    g.been.fill(true);
    g.party = vec![Kin::new(5, 80); 6];
    for keeper in 0..N_FLAGS {
        g.flags[keeper] |= keeper < KEEPERS.len();
    }
    for keeper in 0..KEEPERS.len() {
        assert!(g.rematch_team(keeper).iter().all(|kin| !new(kin.kind as usize)));
    }
    for duel in lanternkin::story::duels().filter(|duel| !(MERRIN..=PAIR).contains(&duel.flag)) {
        assert!(duel.line_up(&g).iter().all(|(kind, _)| !new(*kind as usize)), "{}", duel.who.name);
    }
    // A gathering now and then for four hundred market days.
    for day in 0..400 {
        g.village.pass(600);
        let save = moved(&g.to_save(), WICK, 6, 9, DOWN);
        if day % 8 == 0 {
            g = boot(&save, day as u64 + 1, 200);
            if let Some((map, kind)) = g.gathered() {
                assert!(!in_solmark(map) && !new(kind), "{} on {}", SPECIES[kind].name, MAPS[map].name);
            }
        }
    }
}

/// Wild kin keep up with whoever has come a long way, over there and nowhere else.
#[test]
fn the_wild_ones_over_there_keep_up() {
    for (map, stronger) in [(SHIVER, true), (FELL, false)] {
        let mut g = ready(&[CAST_OFF, LANDED]);
        g.party = vec![Kin::new(5, 70); 2];
        let grass = (0..MAPS[map].h())
            .flat_map(|y| (1..MAPS[map].w() - 1).map(move |x| (map, x, y)))
            .find(|&(_, x, y)| (0..2).all(|i| MAPS[map].tile(x + i, y) == '"' && MAPS[map].ent(x + i, y).is_none()));
        let mut g = at(&g, grass.unwrap(), LEFT);
        for step in 0.. {
            run(&mut g, if step % 2 == 0 { Pad::RIGHT } else { Pad::LEFT }, 12);
            run(&mut g, 0, 30);
            if g.arena().is_some() {
                break;
            }
            assert!(step < 2000, "nobody lives here");
        }
        run(&mut g, 0, 60);
        let level = g.arena().unwrap().battle.kin(FOE_SEAT).level;
        let (lo, hi) = MAPS[map].lvls;
        assert_eq!(level > hi + 10, stronger, "{level} on {}, {lo} to {hi}", MAPS[map].name);
    }
}

const FOE_SEAT: usize = lanternkin::battle::FOE;
