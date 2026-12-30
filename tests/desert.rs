//! Solmark's great desert: the road that the dune was on, hot days and cold nights, a caravan that is somewhere else every
//! morning, the doors and buckets and yards of its halls, two bargains, and old saves.
mod common;

use common::{boot, fight, mark, moved, resume, run, tap, voyage::*, BUTTONS};
use lanternkin::{
    battle::Kin,
    data::*,
    features::skills::landing,
    flags::{desert::*, jungle::*, river::*, solmark::*},
    game::*,
    story,
    world::maps::*,
};
use std::collections::{HashMap, HashSet, VecDeque};

const DUNE_GONE: [usize; 21] = [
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
    TALLIERS,
    CONTRACT,
    KNOTS,
    KNOTS + 1,
    KNOTS + 2,
    HITCH,
    JUNGLE_LIT,
];
/// Everything up to supper with Mabel Tarry.
const ALL_DONE: [usize; 7] = [CISTERN, IDA, WELL_LIT, INVITED, ASKED, TARRY, SANDS_LIT];
const OUTSIDE: [usize; 4] = [SANDS, RIVERBED, NOONING, REDSTAIRS];
const PLACES: [usize; 9] = [SANDS, RIVERBED, EVERNOON, NOONING, HNOON, NOONHOMES, WELLHOUSE, REDSTAIRS, HALFWAY];
const NOON: i32 = 100;
const MIDNIGHT: i32 = 450;

/// The jungle is lit, and the dune has gone home. More flags on top of that, if wanted.
fn beyond(more: &[usize]) -> Game {
    ready(&[&DUNE_GONE[..], more].concat())
}

/// The same game at this time of the day, after so many mornings, with whoever ought to be about.
fn when(g: &Game, time: i32, mornings: i32) -> String {
    let gone = |line: &&str| !line.starts_with("evening ") && !line.starts_with("desert ");
    let kept: String = g.to_save().lines().filter(gone).map(|line| format!("{line}\n")).collect();
    format!("{kept}evening {time}\ndesert {mornings} -1\n")
}

fn at_hour(g: &Game, time: i32, mornings: i32, (map, x, y): Spot, dir: u8) -> Game {
    boot(&moved(&when(g, time, mornings), map, x, y, dir), 5, 200)
}

fn way_in() -> Spot {
    let (x, y) = mark(SANDS, '1');
    (SANDS, x, y - 1)
}

fn beaten(g: &mut Game, keeper: usize) {
    g.flags[keeper] = true;
    g.debug_event(Event::Do(story::duel(keeper).unwrap().then.expect("something happens")));
    agree(g);
}

fn letter(map: usize, x: i32, y: i32) -> char {
    MAPS[map].raw(x, y)
}

// ---------------------------------------------------------------- everywhere, by day and by night

/// Where the player may be, and whether it's night.
type Hour = (Spot, bool);

/// The desert as a walk through it finds it, with the hour as a part of where one is.
struct Walk {
    /// The same game by day and by night, moved about to ask it what is in the way.
    games: [Game; 2],
    swims: bool,
}

impl Walk {
    fn new(g: &Game, camp: i32, swims: bool) -> Walk {
        let mut g = at(g, way_in(), DOWN);
        g.cleared.fill(swims);
        Walk {
            games: [NOON, MIDNIGHT].map(|time| at_hour(&g, time, camp, way_in(), DOWN)),
            swims,
        }
    }

    /// Steps, doors, and lying down in the shade. Not waiting: nobody should have to.
    fn onward(&mut self, ((m, x, y), night): Hour) -> Vec<Hour> {
        let g = &mut self.games[night as usize];
        (g.map, g.x, g.y) = (m, x, y);
        let mut next = vec![];
        if let Some(&Entity::Warp(to, letter, d)) = g.here(m, x, y) {
            let (wx, wy) = mark(to, letter);
            next.push(((to, wx + delta(d).0, wy + delta(d).1), night));
        }
        for (dx, dy) in (0..4).map(delta) {
            let on = (m, x + dx, y + dy);
            if !g.blocked(m, on.1, on.2) || self.swims && g.wet(m, on.1, on.2) {
                next.push((on, night));
            }
            if can_rest_at(g, on) {
                next.push(((m, x, y), !night));
            }
        }
        next
    }

    /// Everywhere from here. If time goes by too, then everywhere that somebody could be who stopped to look at a flower.
    fn all(&mut self, from: Spot, time_goes_by: bool) -> HashMap<Hour, Vec<Hour>> {
        let mut seen: HashMap<Hour, Vec<Hour>> = HashMap::new();
        let mut queue = VecDeque::from([(from, false), (from, true)]);
        while let Some(on) = queue.pop_front() {
            if seen.contains_key(&on) {
                continue;
            }
            let next = self.onward(on);
            queue.extend(&next);
            if time_goes_by {
                queue.push_back((on.0, !on.1));
            }
            seen.insert(on, next);
        }
        seen
    }
}

/// An awning, a fire, a bench or a stone bed.
fn can_rest_at(g: &Game, (m, x, y): Spot) -> bool {
    match letter(m, x, y) {
        'Y' => OUTSIDE.contains(&m),
        'o' => m == REDSTAIRS,
        '!' => OUTSIDE.contains(&m) && g.blocked(m, x, y),
        'B' => m == EVERNOON,
        _ => false,
    }
}

/// Whoever can get to one of these, without waiting for the sun.
fn can_reach(all: &HashMap<Hour, Vec<Hour>>, goal: Spot) -> HashSet<Hour> {
    let mut back: HashMap<Hour, Vec<Hour>> = HashMap::new();
    for (from, next) in all {
        for to in next {
            back.entry(*to).or_default().push(*from);
        }
    }
    let mut good: HashSet<Hour> = [(goal, false), (goal, true)].into();
    let mut queue: VecDeque<Hour> = good.iter().copied().collect();
    while let Some(on) = queue.pop_front() {
        for from in back.get(&on).into_iter().flatten() {
            if good.insert(*from) {
                queue.push_back(*from);
            }
        }
    }
    good
}

/// Wherever the caravan is, on foot or swimming, early or late in the story: every place can be got to, and from every single
/// tile, at any hour, there's a way back to the jungle that nobody has to wait for.
#[test]
fn nobody_is_ever_shut_in_by_day_or_by_night() {
    for (camp, swims, flags) in [
        (0, false, &[][..]),
        (1, false, &[]),
        (2, true, &[CISTERN]),
        (3, false, &ALL_DONE[..4]),
        (4, true, &ALL_DONE),
        (5, false, &ALL_DONE),
        (6, false, &ALL_DONE[..5]),
        (7, true, &[]),
    ] {
        let mut walk = Walk::new(&beyond(flags), camp, swims);
        let all = walk.all(way_in(), true);
        let maps: HashSet<usize> = all.keys().map(|on| on.0 .0).collect();
        for map in PLACES.into_iter().chain([BLOOMS, OVERLEAF]) {
            assert!(maps.contains(&map), "camp {camp}: no way to {}", MAPS[map].name);
        }
        let good = can_reach(&all, way_in());
        let stuck: Vec<_> = all.keys().filter(|on| PLACES.contains(&on.0 .0) && !good.contains(on)).collect();
        assert!(stuck.is_empty(), "camp {camp}: stuck at {:?}", &stuck[..stuck.len().min(5)]);
    }
}

/// The road through the story is open by day and by night, with nobody lying down once.
#[test]
fn the_road_is_never_shut_by_the_hour() {
    for time in [NOON, MIDNIGHT] {
        let g = at_hour(&beyond(&[]), time, 0, way_in(), UP);
        for (from, to) in [(SANDS, NOONING), (SANDS, RIVERBED), (RIVERBED, NOONING), (NOONING, REDSTAIRS)] {
            let door =
                MAPS[from].entities.iter().find(|e| matches!(e.2, Entity::Warp(map, ..) if map == to)).unwrap().0;
            let (x, y) = mark(from, door);
            let Some(Entity::Warp(_, _, d)) = MAPS[from].ent(x, y) else { panic!() };
            let start = [(SANDS, '1', UP), (RIVERBED, '1', RIGHT), (NOONING, '1', UP)]
                .into_iter()
                .find(|s| s.0 == from)
                .map(|(map, c, d)| (mark(map, c), d))
                .unwrap();
            let (dx, dy) = delta(start.1);
            let mut here = at_hour(&g, time, 0, (from, start.0 .0 + dx, start.0 .1 + dy), UP);
            here.cleared.fill(false);
            let goal = (from, x - delta(*d).0, y - delta(*d).1);
            assert!(about(&here, (from, here.x, here.y), false).contains(&goal), "{time}: {from} to {to}");
        }
    }
}

/// People, posts, signs, boxes and beds: somebody can stand next to every one that is there, at the hour when it is.
#[test]
fn everybody_can_be_talked_to() {
    for camp in 0..4 {
        let mut walk = Walk::new(&beyond(&[]), camp, true);
        let all = walk.all(way_in(), false);
        for map in PLACES {
            let m = &MAPS[map];
            for (mark, _, entity) in m.entities {
                let hidden = matches!(entity, Entity::Warp(..) | Entity::Piece(_));
                // The halls have tests of their own, and so has whoever only comes later.
                if hidden
                    || [WELLHOUSE, HALFWAY].contains(&map)
                    || map == HNOON && *mark == '5'
                    || *mark == 'd' && map == EVERNOON
                {
                    continue;
                }
                let (w, h) = (m.rows[0].len() as i32, m.rows.len() as i32);
                let mut spots =
                    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|(x, y)| m.raw(*x, *y) == *mark);
                let of_a_camp = "([/{!}$?".contains(*mark) && OUTSIDE.contains(&map);
                if of_a_camp && !walk.games[0].flags[CAMPS + camp as usize] {
                    continue;
                }
                let near = |(x, y): (i32, i32)| {
                    (0..4)
                        .map(delta)
                        .any(|(dx, dy)| [false, true].iter().any(|n| all.contains_key(&((map, x + dx, y + dy), *n))))
                };
                assert!(spots.any(near), "nobody can get to {mark} in {}", m.name);
            }
        }
    }
}

/// The Griddle is only stepped onto once it's cool, and the old steps only climbed once they've thawed. Whoever is on them
/// when that changes walks on, whichever way they like.
#[test]
fn hot_stone_and_ice_refuse_nobody_who_is_on_them() {
    let (hot, ice) = (mark(SANDS, 'g'), mark(REDSTAIRS, 'i'));
    for (map, (x, y), letter_of, open, shut) in
        [(SANDS, hot, 'g', MIDNIGHT, NOON), (REDSTAIRS, ice, 'i', NOON, MIDNIGHT)]
    {
        for time in [open, shut] {
            let on = at_hour(&beyond(&[]), time, 1, (map, x, y), DOWN);
            for (dx, dy) in (0..4).map(delta) {
                let next = letter(map, x + dx, y + dy);
                assert!(next != letter_of || !on.blocked(map, x + dx, y + dy), "stuck on {letter_of}");
            }
        }
        // From outside.
        let (px, py) = (0..MAPS[map].rows.len() as i32)
            .flat_map(|y| (0..MAPS[map].rows[0].len() as i32).map(move |x| (x, y)))
            .find(|&(x, y)| {
                let edge = letter(map, x, y) == letter_of && letter(map, x, y + 1) != letter_of;
                edge && !on_foot_blocked(map, x, y + 1)
            })
            .expect("a way on");
        let mut g = at_hour(&beyond(&[]), open, 1, (map, px, py + 1), UP);
        run(&mut g, Pad::UP, 12);
        run(&mut g, 0, 40);
        assert!(g.y <= py, "{} is shut when it should be open: {}", MAPS[map].name, g.debug());
        let mut g = at_hour(&beyond(&[]), shut, 1, (map, px, py + 1), UP);
        run(&mut g, Pad::UP, 40);
        agree(&mut g);
        assert_eq!((g.x, g.y), (px, py + 1), "{} lets people on when it shouldn't", MAPS[map].name);
    }
}

fn on_foot_blocked(map: usize, x: i32, y: i32) -> bool {
    at_hour(&beyond(&[]), NOON, 1, way_in(), UP).blocked(map, x, y)
}

/// Lying down turns the day round and mends everybody, only after a yes, and nobody wakes up in a wall.
#[test]
fn a_rest_turns_the_day_round() {
    for (map, letter) in [(SANDS, 'Y'), (RIVERBED, 'Y'), (NOONING, 'Y'), (REDSTAIRS, 'o'), (EVERNOON, 'B')] {
        for (time, night_after) in [(NOON, true), (MIDNIGHT, false)] {
            let mut g = at_hour(&beyond(&[]), time, 1, (map, 0, 0), UP);
            g.party[0].hp = 1;
            let (x, y) = mark(map, letter);
            let (dir, (px, py)) = (0..4)
                .map(|d| (d, (x - delta(d).0, y - delta(d).1)))
                .find(|(_, p)| !g.blocked(map, p.0, p.1))
                .unwrap();
            // The first answer is no.
            let mut no = at_hour(&g, time, 1, (map, px, py), dir);
            tap(&mut no, Pad::A);
            agree(&mut no);
            assert_eq!(no.party[0].hp, 1, "somebody was put to bed without being asked");
            let mut yes = at_hour(&g, time, 1, (map, px, py), dir);
            tap(&mut yes, Pad::A);
            let started = yes.ticks;
            while !yes.idle() && yes.ticks < started + 4000 {
                tap(&mut yes, Pad::UP);
                tap(&mut yes, Pad::A);
            }
            // The arrow that said yes may have walked a step since.
            assert_eq!(yes.party[0].hp, yes.party[0].max_hp(), "{} {}", MAPS[map].name, yes.debug());
            assert!(yes.map == map && !yes.blocked(map, yes.x, yes.y));
            assert_eq!(yes.flags[BY_NIGHT], night_after);
        }
    }
}

// ---------------------------------------------------------------- the caravan

fn camps_up(g: &Game) -> Vec<usize> {
    (0..4).filter(|stop| g.flags[CAMPS + stop]).collect()
}

fn camp_is_there(g: &Game, map: usize) -> bool {
    let (x, y) = mark(map, '[');
    g.blocked(map, x, y)
}

/// Round and round, one stop on with every morning.
#[test]
fn the_caravan_keeps_to_its_timetable() {
    for mornings in 0..9 {
        let g = at_hour(&beyond(&[]), NOON, mornings, way_in(), UP);
        let stop = mornings as usize % 4;
        assert_eq!(camps_up(&g), [stop]);
        for (i, map) in OUTSIDE.into_iter().enumerate() {
            assert_eq!(camp_is_there(&g, map), i == stop, "after {mornings} mornings");
        }
    }
}

/// A morning that comes while somebody is looking at the camp changes nothing. It has gone once they have been out of sight.
#[test]
fn the_caravan_never_leaves_in_full_view() {
    let (x, y) = mark(SANDS, '!');
    let mut g = at_hour(&beyond(&[]), 590, 0, (SANDS, x, y - 2), UP);
    // To and fro by the fire, until the sun comes up and a day begins.
    for step in 1..30 {
        step_to(&mut g, (x - step % 2, y - 2));
    }
    assert!(camp_is_there(&g, SANDS), "it left while somebody was watching");
    let mut far = at(&g, (SANDS, 48, 9), UP);
    step_to(&mut far, (49, 9));
    assert!(!camp_is_there(&far, SANDS) && camps_up(&far) == [1], "{:?}", camps_up(&far));
}

/// Wherever people and wagons come and go, somebody may be standing with the game closed when they come back.
#[test]
fn nobody_is_sat_on_when_the_camp_comes_back() {
    for map in OUTSIDE {
        let m = &MAPS[map];
        for y in 0..m.rows.len() as i32 {
            for x in 0..m.rows[0].len() as i32 {
                if !matches!(m.ent(x, y), Some(Entity::If(..))) {
                    continue;
                }
                for (time, mornings) in [(NOON, 0), (NOON, 1), (NOON, 2), (NOON, 3), (MIDNIGHT, 1)] {
                    let mut g = boot(&moved(&when(&beyond(&[]), time, mornings), map, x, y, DOWN), 5, 60);
                    let free = (0..4).map(delta).any(|(dx, dy)| !g.blocked(map, g.x + dx, g.y + dy));
                    assert!(free, "{} {x} {y}", m.name);
                    let start = (g.x, g.y);
                    for button in BUTTONS {
                        run(&mut g, button, 20);
                        run(&mut g, 0, 20);
                    }
                    assert!((g.x, g.y) != start || g.blocked(map, x, y + 1) || !g.blocked(map, g.x, g.y));
                }
            }
        }
    }
}

/// Buttons at random, over a morning and a nightfall, by the camps, on the Griddle, on the steps and in the city.
#[test]
fn a_restless_player_is_never_in_anybodys_way() {
    let mut dice = lanternkin::battle::Rng(47);
    let starts = [
        (SANDS, 28, 41),
        (RIVERBED, 8, 38),
        (NOONING, 16, 38),
        (REDSTAIRS, 28, 40),
        (SANDS, 14, 26),
        (EVERNOON, 16, 20),
    ];
    for start in starts {
        for time in [330, 545] {
            let mut g = at_hour(
                &beyond(&[]),
                time,
                OUTSIDE.iter().position(|m| *m == start.0).unwrap_or(0) as i32,
                start,
                DOWN,
            );
            g.party = vec![Kin::new(5, 80); 3];
            for _ in 0..900 {
                let buttons = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::A][dice.below(5) as usize];
                let long = 1 + dice.below(24) as usize;
                run(&mut g, buttons, long);
                run(&mut g, 0, 2);
                if g.idle() {
                    assert!(!g.blocked(g.map, g.x, g.y) || g.wet(g.map, g.x, g.y), "{}", g.debug());
                    let again = Game::new(5, Some(&g.to_save()));
                    assert!(again.has_save());
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the road in

/// The dune is there until the jungle has its light, and never after.
#[test]
fn the_dune_goes_with_the_jungles_light() {
    let (x, y) = mark(BLOOMS, 'D');
    for lit in [false, true] {
        let mut g = beyond(&[]);
        g.flags[JUNGLE_LIT] = lit;
        // Beating Hitch lights the jungle as soon as a save is loaded.
        g.flags[HITCH] = lit;
        let g = at(&g, (BLOOMS, x, y + 1), UP);
        assert_eq!(g.blocked(BLOOMS, x, y), !lit);
        assert_eq!(maps_of(&about(&g, (BLOOMS, x, y + 1), false)).contains(&NOONING), lit);
    }
}

/// Where somebody ought to be met, nobody can walk round them. The old steps are meant to lead past Murk, but they're only
/// open by day, so this is at night.
#[test]
fn nobody_slips_past_them() {
    for (keeper, map, from, to) in [
        (TAM, WELLHOUSE, (8, 57), (8, 53)),
        (JUNO, HALFWAY, (6, 34), (6, 30)),
        (MURK, REDSTAIRS, (40, 14), (31, 8)),
        (PLATELAYERS, REDSTAIRS, (20, 28), (42, 15)),
    ] {
        let g = at_hour(&beyond(&[]), MIDNIGHT, 0, (map, from.0, from.1), UP);
        let looks = |e: &&(char, char, Entity)| matches!(e.2, Entity::Keeper(who, _) if who == keeper);
        let &(letter, _, Entity::Keeper(_, dir)) = MAPS[map].entities.iter().find(looks).unwrap() else {
            panic!()
        };
        let (kx, ky) = mark(map, letter);
        let seen: HashSet<(i32, i32)> = (1..=4)
            .map(|far| (kx + delta(dir).0 * far, ky + delta(dir).1 * far))
            .take_while(|(x, y)| !g.blocked(map, *x, *y))
            .collect();
        let (mut been, mut queue) = (HashSet::from([from]), VecDeque::from([from]));
        while let Some((x, y)) = queue.pop_front() {
            for on in (0..4).map(delta).map(|(dx, dy)| (x + dx, y + dy)) {
                if !g.blocked(map, on.0, on.1) && !seen.contains(&on) && been.insert(on) {
                    queue.push_back(on);
                }
            }
        }
        assert!(!been.contains(&to), "{} can be walked round", story::duel(keeper).unwrap().who.name);
    }
}

// ---------------------------------------------------------------- buckets

fn buckets(g: &Game) -> u32 {
    g.to_save().lines().find_map(|line| line.strip_prefix("buckets ")?.parse().ok()).unwrap_or(0)
}

/// Every ride from here: where it goes, and how the ropes hang after it.
fn rides(g: &Game) -> Vec<Game> {
    let mut rides = vec![];
    let here = about(g, (g.map, g.x, g.y), false);
    for &(m, x, y) in here.iter().filter(|p| p.0 == WELLHOUSE && letter(WELLHOUSE, p.1, p.2 - 1) == 'k') {
        let mut after = at(g, (m, x, y), UP);
        tap(&mut after, Pad::A);
        agree(&mut after);
        if (after.x, after.y) != (x, y) {
            rides.push(after);
        }
    }
    rides
}

/// Every way that the ropes of every shaft can hang while somebody is in it: from each there's a way up, and a way out.
#[test]
fn no_bucket_ever_leaves_anybody_behind() {
    let (x, y) = mark(WELLHOUSE, '0');
    let start = at(&beyond(&[]), (WELLHOUSE, x, y - 1), UP);
    let mut names: HashMap<(i32, i32, u32, Vec<bool>), usize> = HashMap::new();
    let (mut games, mut next) = (vec![start], vec![]);
    let mut i = 0;
    // A place is known by the lowest tile of its floor.
    let name = |g: &Game| {
        let floor = about(g, (g.map, g.x, g.y), false)
            .into_iter()
            .filter(|p| p.0 == WELLHOUSE)
            .map(|p| (p.2, p.1))
            .max()
            .unwrap();
        (floor.0, floor.1, buckets(g), g.flags[WELLS..WELLS + 3].to_vec())
    };
    names.insert(name(&games[0]), 0);
    while i < games.len() {
        let mut to = vec![];
        for ride in rides(&games[i]) {
            assert!(!ride.blocked(WELLHOUSE, ride.x, ride.y), "{}", ride.debug());
            let count = names.len();
            let number = *names.entry(name(&ride)).or_insert(count);
            if number == count {
                games.push(ride);
            }
            to.push(number);
        }
        next.push(to);
        i += 1;
        assert!(i < 3000, "this never ends");
    }
    let reach = |goal: &dyn Fn(&Game) -> bool| {
        let mut good: Vec<bool> = games.iter().map(goal).collect();
        while let Some(i) = (0..games.len()).find(|i| !good[*i] && next[*i].iter().any(|to| good[*to])) {
            good[i] = true;
        }
        good.iter().all(|good| *good)
    };
    assert!(reach(&|g| g.y < 9), "no way up from somewhere");
    assert!(reach(&|g| g.y > 50), "no way out from somewhere");
    assert!(games.len() > 30, "that was hardly a puzzle: {}", games.len());
}

// ---------------------------------------------------------------- raked sand

const YARDS: [(i32, i32); 3] = [(30, 24), (21, 14), (11, 4)];

/// One walk over all of the sand in a yard, if there is one. It may end anywhere: the sand has been done by then.
fn whole_walk(sand: &HashSet<(i32, i32)>, way: &mut Vec<(i32, i32)>) -> bool {
    let (x, y) = *way.last().unwrap();
    if way.len() == sand.len() {
        return true;
    }
    for (dx, dy) in (0..4).map(delta) {
        let on = (x + dx, y + dy);
        if sand.contains(&on) && !way.contains(&on) {
            way.push(on);
            if whole_walk(sand, way) {
                return true;
            }
            way.pop();
        }
    }
    false
}

/// Walks from one tile to the next, the way a player does.
fn step_to(g: &mut Game, (x, y): (i32, i32)) {
    let dir = (0..4).find(|d| (g.x + delta(*d).0, g.y + delta(*d).1) == (x, y)).expect("next to it");
    for _ in 0..60 {
        run(g, BUTTONS[dir as usize], 1);
        if (g.x, g.y) == (x, y) {
            break;
        }
    }
    run(g, 0, 20);
    assert_eq!((g.x, g.y), (x, y), "{}", g.debug());
}

/// All three yards can be walked, and a wrong step only ever smooths the sand.
#[test]
fn the_yards_can_be_walked() {
    let mut g = beyond(&ALL_DONE[..5]);
    for (yard, (door, gate)) in YARDS.into_iter().enumerate() {
        let rows = gate + 1..door;
        let sand: HashSet<(i32, i32)> = rows
            .flat_map(|y| (0..13).map(move |x| (x, y)))
            .filter(|(x, y)| letter(HALFWAY, *x, *y) == 'y')
            .collect();
        g = at(&g, (HALFWAY, 6, door), UP);
        assert!(!g.flags[RAKED + yard]);
        // In, along, and back over one's own feet. Nothing gives way, and everything can still be done.
        step_to(&mut g, (6, door - 1));
        step_to(&mut g, (5, door - 1));
        step_to(&mut g, (6, door - 1));
        step_to(&mut g, (6, door));
        assert!(!g.flags[RAKED + yard]);
        let mut way = vec![(6, door - 1)];
        assert!(whole_walk(&sand, &mut way), "yard {yard} can't be done");
        for on in way {
            step_to(&mut g, on);
        }
        assert!(g.flags[RAKED + yard], "yard {yard}: {}", g.debug());
        assert!(about(&g, (HALFWAY, g.x, g.y), false).contains(&(HALFWAY, 6, gate)));
    }
}

// ---------------------------------------------------------------- two bargains

/// Nobody can fight Ida until she has been told what is under her well.
#[test]
fn ida_waits_until_somebody_has_seen_the_bottom() {
    let (x, y) = mark(WELLHOUSE, 'H');
    for seen in [false, true] {
        let flags = if seen { &[CISTERN][..] } else { &[] };
        let mut g = at(&beyond(flags), (WELLHOUSE, x, y + 1), UP);
        for _ in 0..200 {
            if g.arena().is_some() {
                break;
            }
            tap(&mut g, Pad::A);
            run(&mut g, 0, 10);
        }
        assert_eq!(g.arena().is_some(), seen, "{}", g.debug());
    }
}

/// The bucket says nothing until the two in front of it have been beaten.
#[test]
fn the_bucket_is_seen_last() {
    let mut g = at(&beyond(&[]), (EVERNOON, 16, 3), UP);
    talk(&mut g, 'K');
    assert!(!g.flags[CISTERN]);
    g.flags[LULLABY] = true;
    talk(&mut g, 'K');
    assert!(g.flags[CISTERN] && g.map == EVERNOON);
    // And the plain door is open, for a short way out.
    for time in [NOON, MIDNIGHT] {
        let g = at_hour(&g, time, 1, (EVERNOON, g.x, g.y), UP);
        assert!(maps_of(&about(&g, (EVERNOON, g.x, g.y), false)).contains(&RIVERBED), "no way out at {time}");
    }
}

/// From the town's light to Mabel's supper, by talking to people, at every stop of the caravan.
#[test]
fn the_invitation_is_carried_to_the_caravan() {
    for stop in 0..4 {
        let mut g = beyond(&[CISTERN]);
        g = at_hour(&g, NOON, stop, (WELLHOUSE, 8, 4), UP);
        beaten(&mut g, IDA);
        assert!(g.flags[WELL_LIT] && g.map == NOONING && !g.blocked(g.map, g.x, g.y), "{}", g.debug());
        // Mabel has nothing to say about it yet.
        let camp = (OUTSIDE[stop as usize], 0, 0);
        let mut early = at_hour(&g, NOON, stop, camp, UP);
        talk(&mut early, '{');
        assert!(!early.flags[ASKED]);
        g = at(&g, (HNOON, 9, 8), UP);
        talk(&mut g, '4');
        assert!(g.flags[INVITED]);
        g = at_hour(&g, NOON, stop, camp, UP);
        talk(&mut g, '{');
        let (x, y) = mark(camp.0, '{');
        assert!(g.flags[ASKED] && !g.blocked(camp.0, x, y), "she's still there");
        let g = at(&g, (HALFWAY, 6, 4), UP);
        let (x, y) = mark(HALFWAY, 'H');
        assert!(g.blocked(HALFWAY, x, y), "she isn't at home");
    }
}

/// Mabel is late, the lamps stand along the road, and the player is there to see it.
#[test]
fn the_road_gets_its_lamps() {
    let mut g = at(&beyond(&ALL_DONE[..5]), (HALFWAY, 6, 4), UP);
    beaten(&mut g, TARRY);
    assert!(g.flags[SANDS_LIT] && g.map == SANDS && !g.blocked(g.map, g.x, g.y), "{}", g.debug());
    let after = resume(&g.to_save(), 5, 200);
    assert!(after.flags[SANDS_LIT] && after.idle());
    let (x, y) = mark(HNOON, '5');
    assert!(after.blocked(HNOON, x, y), "she ought to be at supper");
}

#[test]
fn a_scene_cut_short_still_ends_well() {
    assert!(at(&beyond(&[CISTERN, IDA]), (WELLHOUSE, 8, 4), UP).flags[WELL_LIT]);
    let all = [&ALL_DONE[..5], &[TARRY]].concat();
    assert!(at(&beyond(&all), (HALFWAY, 6, 4), UP).flags[SANDS_LIT]);
}

/// Losing in the desert means waking at the Long Nap, with a way out.
#[test]
fn a_lost_battle_ends_with_a_long_nap() {
    let mut g = at(&beyond(&[]), (HNOON, 9, 8), UP);
    g.party = vec![Kin::new(4, 3)];
    talk(&mut g, '2');
    assert_eq!(home(&g).0, HNOON);
    for (keeper, spot) in [(LULLABY, (EVERNOON, 16, 5)), (TAM, (WELLHOUSE, 8, 56)), (COLM, (REDSTAIRS, 24, 32))] {
        let mut g = at(&g, spot, UP);
        g.flags[BY_NIGHT] = false;
        let time = g.to_save().lines().find(|line| line.starts_with("evening ")).map(String::from);
        g.debug_event(Event::Do(match keeper {
            LULLABY => |g| g.duel(LULLABY),
            TAM => |g| g.duel(TAM),
            _ => |g| g.duel(COLM),
        }));
        agree(&mut g);
        assert!(!g.flags[keeper] && g.map == HNOON, "{} {time:?}", g.debug());
        assert!(maps_of(&about(&g, (g.map, g.x, g.y), false)).contains(&BLOOMS));
    }
}

/// Kin that fly set people down in the middle of the town, where they can walk.
#[test]
fn nooning_can_be_flown_to() {
    let (x, y) = landing(NOONING).unwrap();
    let g = at(&beyond(&[]), (NOONING, x, y), UP);
    assert!(maps_of(&about(&g, (g.map, g.x, g.y), false)).contains(&SANDS));
}

// ---------------------------------------------------------------- favours

/// Each is asked for, and done, by talking to whoever asks.
#[test]
fn the_favours_in_the_desert_can_be_done() {
    for (favour, map, friend) in [(16, SANDS, Some(303)), (17, NOONING, None), (18, REDSTAIRS, Some(316))] {
        assert_eq!(QUESTS[favour].place, MAPS[map].name);
        let mut g = at(&beyond(&[]), (map, 0, 0), DOWN);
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

/// A mooncup is shut by day, and gives what it has once.
#[test]
fn mooncups_open_after_dark() {
    for (i, map) in OUTSIDE.into_iter().enumerate() {
        let bud = lanternkin::flags::nooks::desert::HOLLOW + [1, 4, 8, 9][i];
        let mut g = at_hour(&beyond(&[]), NOON, i as i32 + 1, (map, 0, 0), UP);
        talk(&mut g, 'b');
        assert!(!g.cleared[bud]);
        let mut g = at_hour(&g, MIDNIGHT, i as i32 + 1, (map, 0, 0), UP);
        let before = g.bag;
        talk(&mut g, 'b');
        assert!(g.cleared[bud] && g.bag != before, "{}", MAPS[map].name);
        let after = g.bag;
        talk(&mut g, 'b');
        assert_eq!(g.bag, after);
    }
}

// ---------------------------------------------------------------- old saves

fn row<'a>(save: &'a str, name: &str) -> &'a str {
    save.lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// A save made in the Blooms, in the last version without a desert, right by the dune. Every line comes back as it was, and
/// the ones that have grown only have noughts at the end.
#[test]
fn a_save_from_before_the_desert_keeps_everything() {
    let old = include_str!("old_save_jungle.txt");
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
    assert!(g.cleared[155..].iter().all(|open| !open));
    assert!((SANDS_LIT..=JUNO).all(|flag| !g.flags[flag]));
    let g = resume(old, 5, 200);
    let far: HashSet<usize> = maps_of(&about(&g, (g.map, g.x, g.y), false));
    assert!(far.contains(&NOONING) && far.contains(&OVERLEAF), "{}", g.debug());
}

// ---------------------------------------------------------------- all of it, by button

/// Plays with nothing but the buttons: finds its own way, talks, fights, and gets up again after a lost battle.
struct Player(Game);

impl Player {
    /// Presses A until there's nothing left to say, or to fight.
    fn carry_on(&mut self) {
        let started = self.0.ticks;
        while !self.0.idle() {
            let button = match self.0.arena() {
                Some(arena) => fight(arena, 0),
                // Out of any list that somebody has opened, without buying it.
                None if !self.0.debug().contains("menus 0") => Pad::B,
                None => Pad::A,
            };
            tap(&mut self.0, button);
            assert!(self.0.ticks < started + 400_000, "stuck: {}", self.0.debug());
        }
    }

    /// The way over this map to the nearest of these tiles.
    fn way(&self, goals: &[(i32, i32)]) -> Option<Vec<(i32, i32)>> {
        let (g, start) = (&self.0, (self.0.x, self.0.y));
        let (mut from, mut queue) = (HashMap::from([(start, start)]), VecDeque::from([start]));
        while let Some(on) = queue.pop_front() {
            if goals.contains(&on) {
                let mut way = vec![on];
                while from[way.last().unwrap()] != *way.last().unwrap() {
                    way.push(from[way.last().unwrap()]);
                }
                way.pop();
                way.reverse();
                return Some(way);
            }
            for next in (0..4).map(delta).map(|d| (on.0 + d.0, on.1 + d.1)) {
                // Doors that aren't wanted lead away.
                let away = !goals.contains(&next) && matches!(g.here(g.map, next.0, next.1), Some(Entity::Warp(..)));
                if !away && !g.blocked(g.map, next.0, next.1) && !from.contains_key(&next) {
                    from.insert(next, on);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// Walks there, whoever turns up on the way. False if there's no way, or if it ended somewhere else.
    fn walk(&mut self, goals: &[(i32, i32)]) -> bool {
        let map = self.0.map;
        for _ in 0..2000 {
            self.carry_on();
            if self.0.map != map {
                return false;
            }
            let Some(way) = self.way(goals) else { return false };
            let Some(next) = way.first() else { return true };
            let here = (self.0.x, self.0.y);
            let dir = (0..4).find(|d| (here.0 + delta(*d).0, here.1 + delta(*d).1) == *next).unwrap();
            for _ in 0..60 {
                run(&mut self.0, BUTTONS[dir as usize], 1);
                if (self.0.x, self.0.y) != here || self.0.map != map || !self.0.idle() {
                    break;
                }
            }
            run(&mut self.0, 0, 16);
        }
        panic!("walking for ever: {}", self.0.debug());
    }

    fn tiles(&self, wanted: char) -> Vec<(i32, i32)> {
        let m = &MAPS[self.0.map];
        (0..m.h())
            .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
            .filter(|(x, y)| m.raw(*x, *y) == wanted)
            .collect()
    }

    /// Goes up to the nearest of these, turns to it and presses A.
    fn face(&mut self, wanted: (i32, i32)) -> bool {
        let beside: Vec<_> = (0..4).map(delta).map(|d| (wanted.0 - d.0, wanted.1 - d.1)).collect();
        if !self.walk(&beside) {
            return false;
        }
        let dir = (0..4).find(|d| (self.0.x + delta(*d).0, self.0.y + delta(*d).1) == wanted).unwrap();
        run(&mut self.0, BUTTONS[dir as usize], 2);
        run(&mut self.0, 0, 20);
        assert_eq!(self.0.dir, dir, "{}", self.0.debug());
        tap(&mut self.0, Pad::A);
        true
    }

    /// From map to map. After a lost battle it starts again from wherever that left it.
    fn travel(&mut self, to: usize) {
        for _ in 0..60 {
            self.carry_on();
            if self.0.map == to {
                return;
            }
            let door = next_door(self.0.map, to);
            self.walk(&self.tiles(door));
        }
        panic!("never got to {}: {}", MAPS[to].name, self.0.debug());
    }

    /// Sleeps at the Long Nap, if more than half of everybody's health is gone.
    fn mend(&mut self) {
        let (hp, most) = self.0.party.iter().fold((0, 0), |(hp, most), kin| (hp + kin.hp, most + kin.max_hp()));
        // The stone beds in Evernoon do as well, and the doors down there may be shut.
        if hp * 2 < most && self.0.map != EVERNOON {
            self.travel(HNOON);
            self.face(mark(HNOON, '2'));
            self.carry_on();
        }
    }

    /// Talks to whoever has this letter until it has come of it what should, resting wherever a door is shut by the hour.
    fn until(&mut self, map: usize, wanted: char, done: usize) {
        let mut slept: HashMap<(i32, i32), i32> = HashMap::new();
        for _ in 0..80 {
            self.mend();
            self.travel(map);
            if self.0.flags[done] {
                return;
            }
            let at = self.tiles(wanted)[0];
            if self.face(at) {
                self.carry_on();
            } else if self.0.map == map {
                self.rest(&mut slept);
            }
        }
        panic!("nothing came of {wanted}: {}", self.0.debug());
    }

    fn rest(&mut self, slept: &mut HashMap<(i32, i32), i32>) {
        let mut beds = self.tiles('B');
        beds.sort_by_key(|bed| slept.get(bed).copied().unwrap_or(0));
        let near = |bed: &(i32, i32)| {
            self.way(&(0..4).map(delta).map(|d| (bed.0 - d.0, bed.1 - d.1)).collect::<Vec<_>>()).is_some()
        };
        let bed = beds.into_iter().find(near).unwrap_or_else(|| panic!("no bed in reach: {}", self.0.debug()));
        *slept.entry(bed).or_default() += 1;
        if self.face(bed) {
            // The answer is no unless somebody says yes.
            while !self.0.idle() {
                tap(&mut self.0, Pad::UP);
                tap(&mut self.0, Pad::A);
            }
        }
    }

    /// Rides the buckets up all three shafts, having thought about it first. False if a battle was lost on the way.
    fn ride_to_the_top(&mut self) -> bool {
        for (shaft, top) in [43, 27, 7].into_iter().enumerate() {
            let there = |g: &Game| g.y == top || g.y == top + 1;
            let known = |g: &Game| (g.x, g.y, buckets(g));
            let mut seen = HashSet::from([known(&self.0)]);
            let mut queue = VecDeque::from([(at(&self.0, (WELLHOUSE, self.0.x, self.0.y), UP), vec![])]);
            let plan: Vec<(i32, i32)> = loop {
                let (now, ridden) = queue.pop_front().expect("a way up");
                if there(&now) {
                    break ridden;
                }
                for spot in about(&now, (WELLHOUSE, now.x, now.y), false) {
                    if spot.0 != WELLHOUSE || letter(WELLHOUSE, spot.1, spot.2 - 1) != 'k' {
                        continue;
                    }
                    let mut after = at(&now, spot, UP);
                    tap(&mut after, Pad::A);
                    agree(&mut after);
                    if (after.x, after.y) != (spot.1, spot.2) && seen.insert(known(&after)) {
                        queue.push_back((after, [&ridden[..], &[(spot.1, spot.2 - 1)]].concat()));
                    }
                }
            };
            for landing in plan {
                if !self.face(landing) {
                    assert_ne!(self.0.map, WELLHOUSE, "{}", self.0.debug());
                    return false;
                }
                self.carry_on();
            }
            assert!(self.0.flags[WELLS + shaft], "{}", self.0.debug());
        }
        true
    }

    /// Walks all three yards, everywhere once.
    fn rake_the_yards(&mut self) {
        for (yard, (door, _)) in YARDS.into_iter().enumerate() {
            let sand: HashSet<_> = self.tiles('y').into_iter().filter(|p| p.1 < door && p.1 > YARDS[yard].1).collect();
            assert!(self.walk(&[(6, door)]), "{}", self.0.debug());
            let mut way = vec![(6, door - 1)];
            assert!(whole_walk(&sand, &mut way));
            for on in way {
                step_to(&mut self.0, on);
            }
            assert!(self.0.flags[RAKED + yard]);
        }
    }
}

/// Which door leads on from one of these maps towards another: the first step of the shortest way.
fn next_door(from: usize, to: usize) -> char {
    let mut queue = VecDeque::from([(from, None)]);
    let mut seen = HashSet::from([from]);
    while let Some((map, first)) = queue.pop_front() {
        if map == to {
            return first.expect("somewhere else");
        }
        for (letter, _, entity) in MAPS[map].entities {
            if let Entity::Warp(on, ..) = entity {
                if seen.insert(*on) {
                    queue.push_back((*on, first.or(Some(*letter))));
                }
            }
        }
    }
    panic!("no road from {} to {}", MAPS[from].name, MAPS[to].name)
}

/// The whole story of the desert, from the end of the jungle to the lit road, with real presses and real battles.
#[test]
fn the_desert_can_be_played_from_end_to_end() {
    let (x, y) = mark(SANDS, '1');
    let mut g = beyond(&[]);
    g.party = [50, 59, 65, 68, 71, 98].map(|kind| Kin::new(story::grown(kind, 80), 80)).to_vec();
    let g = at(&g, (SANDS, x, y - 1), DOWN);
    let mut player = Player(g);
    // Out again, and in by the road.
    player.travel(BLOOMS);
    // The town's light, and what is at the bottom of its well.
    player.travel(HNOON);
    player.face(mark(HNOON, '2'));
    player.carry_on();
    assert_eq!(home(&player.0).0, HNOON);
    player.until(EVERNOON, 'Q', LULLABY);
    player.until(EVERNOON, 'K', CISTERN);
    for _ in 0..20 {
        if player.0.flags[WELL_LIT] {
            break;
        }
        player.mend();
        player.travel(WELLHOUSE);
        if player.ride_to_the_top() {
            player.face(mark(WELLHOUSE, 'H'));
            player.carry_on();
        }
    }
    assert!(player.0.flags[WELL_LIT], "{}", player.0.debug());
    // Supper, with somebody who is somewhere else tomorrow.
    player.until(HNOON, '4', INVITED);
    for _ in 0..20 {
        let stop = (0..4).find(|stop| player.0.flags[CAMPS + stop]).expect("it's always somewhere");
        player.travel(OUTSIDE[stop]);
        if player.0.flags[CAMPS + stop] && player.face(mark(OUTSIDE[stop], '{')) {
            player.carry_on();
        }
        if player.0.flags[ASKED] {
            break;
        }
    }
    assert!(player.0.flags[ASKED], "{}", player.0.debug());
    player.travel(HALFWAY);
    player.rake_the_yards();
    player.until(HALFWAY, 'H', SANDS_LIT);
    // And home again, by the road, with the lamps on.
    player.travel(BLOOMS);
    let after = resume(&player.0.to_save(), 5, 200);
    assert!(ALL_DONE.iter().all(|flag| after.flags[*flag]) && after.idle());
}
