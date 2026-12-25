//! Always running, the Lamplighter's Bicycle and the places made for it, mostly through the buttons.
use lanternkin::{
    battle::*,
    data::*,
    engine::gfx::{has_glyph, text_w},
    features::bicycle::*,
    features::skills,
    game::*,
    world::maps::*,
};

use std::collections::{HashMap, HashSet, VecDeque};

const BTN: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];
const ALL: [usize; 5] = [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END];
fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 2);
}

fn boot(save: &str) -> Game {
    let mut g = Game::new(7, Some(&format!("{save}\ncorrie 1\n")));
    g.drawing = false;
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 60);
    assert!(g.idle(), "{}", g.debug());
    g
}

/// Somebody standing here with everything done, a tired kin so that nothing fights, and these flags on top.
fn save(map: usize, x: i32, y: i32, d: u8, flags: &[usize], tired: bool) -> String {
    let mut h = Game::new(3, None);
    h.party = vec![Kin::new(94, 50), Kin::new(94, 50)];
    if tired {
        for k in &mut h.party {
            k.hp = 0;
        }
    }
    for f in (0..34).chain(ALL).chain(flags.iter().copied()) {
        h.flags[f] = true;
    }
    h.to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {map} {x} {y} {d}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

fn rider(map: usize, x: i32, y: i32, d: u8) -> Game {
    let mut g = boot(&save(map, x, y, d, &[F_BIKE, F_RUN], true));
    tap(&mut g, Pad::B);
    assert!(g.cycling(), "{} {x},{y}", MAPS[map].name);
    g
}

fn talk_out(g: &mut Game) {
    for _ in 0..600 {
        if g.idle() {
            return;
        }
        tap(g, Pad::A);
    }
    panic!("never ends: {}", g.debug());
}

/// Shortest way to a tile, as directions.
fn path(g: &Game, goal: impl Fn(i32, i32) -> bool) -> Option<Vec<u8>> {
    let (m, start) = (g.map, (g.x, g.y));
    let mut from: HashMap<(i32, i32), ((i32, i32), u8)> = HashMap::new();
    let mut q = VecDeque::from([start]);
    while let Some(p) = q.pop_front() {
        if p != start && goal(p.0, p.1) {
            let (mut v, mut c) = (vec![], p);
            while c != start {
                let (b, d) = from[&c];
                v.push(d);
                c = b;
            }
            v.reverse();
            return Some(v);
        }
        if p != start && matches!(MAPS[m].ent(p.0, p.1), Some(Ent::Warp(..))) {
            continue;
        }
        for d in 0..4u8 {
            let n = (p.0 + delta(d).0, p.1 + delta(d).1);
            if n != start && !from.contains_key(&n) && !g.blocked(m, n.0, n.1) {
                from.insert(n, (p, d));
                q.push_back(n);
            }
        }
    }
    None
}

#[test]
fn a_tap_gets_on_and_off_and_nothing_else_does() {
    let mut g = boot(&save(WICK, 6, 8, RIGHT, &[F_RUN], true));
    tap(&mut g, Pad::B);
    assert!(!g.cycling() && !g.wheels.on, "no bicycle yet");
    let mut g = rider(WICK, 6, 8, RIGHT);
    tap(&mut g, Pad::B);
    assert!(!g.cycling());
    // Held down it is a brake or a sprint, never a way on or off.
    run(&mut g, Pad::B, 40);
    run(&mut g, 0, 5);
    assert!(!g.cycling());
    // Closing the menu, or a conversation, with B is not a tap either.
    tap(&mut g, Pad::START);
    assert!(!g.idle());
    g.tick(Pad::B);
    run(&mut g, 0, 6);
    assert!(g.idle() && !g.cycling());
    g.debug_event(Ev::Say("Hello.".into()));
    run(&mut g, 0, 60);
    g.tick(Pad::B);
    g.tick(Pad::B);
    run(&mut g, 0, 6);
    assert!(g.idle() && !g.cycling());
    // On the move works too.
    run(&mut g, Pad::RIGHT, 9);
    run(&mut g, Pad::RIGHT | Pad::B, 5);
    run(&mut g, Pad::RIGHT, 30);
    assert!(g.cycling() && g.x > 7);
    run(&mut g, Pad::B, 40);
    run(&mut g, 0, 9);
    assert!(g.cycling());
    let shut = g.wheels.rides;
    tap(&mut g, Pad::A);
    assert!(g.idle() && g.wheels.rides == shut, "A rings the bell");
}

/// Frames to cover `n` tiles once under way, holding `b` as well.
fn pace(g: &mut Game, b: u16, n: i32) -> usize {
    run(g, Pad::RIGHT | b, 40);
    while g.prog() != 0 {
        g.tick(Pad::RIGHT | b);
    }
    let (x, mut t) = (g.x, 0);
    while g.x < x + n || g.prog() != 0 {
        g.tick(Pad::RIGHT | b);
        t += 1;
        assert!(t < 900 && g.idle_but_moving(), "{}", g.debug());
    }
    t
}

trait Peek {
    fn prog(&self) -> i32;
    fn idle_but_moving(&self) -> bool;
}

impl Peek for Game {
    fn prog(&self) -> i32 {
        self.debug().split("prog ").nth(1).unwrap().trim().parse().unwrap()
    }

    fn idle_but_moving(&self) -> bool {
        self.debug().starts_with("menus 0 events 0 dialog false fade false")
    }
}

#[test]
fn speeds_are_as_promised() {
    let foot = || boot(&save(SHORE, 4, 6, RIGHT, &[F_BIKE], true));
    let (walk, dash) = (pace(&mut foot(), 0, 10), pace(&mut foot(), Pad::B, 10));
    assert_eq!((walk, dash), (120, 70));
    let mut g = foot();
    g.wheels.always = true;
    let mut g = boot(&g.to_save());
    assert!(g.wheels.always, "saved");
    assert_eq!(pace(&mut g, 0, 10), dash);
    let mut g = foot();
    g.wheels.always = true;
    assert_eq!(pace(&mut g, Pad::B, 10), walk);
    // Flats has a long road and no stones on its first few tiles; Kilnrow's street has none at all.
    let road = pace(&mut rider(KILN, 1, 7, RIGHT), 0, 10);
    assert!(road == 40, "{road} frames");
    // Pressing B while under way brakes to a walk once it is clearly held.
    let mut g = rider(KILN, 1, 7, RIGHT);
    run(&mut g, Pad::RIGHT, 30);
    assert_eq!(pace(&mut g, Pad::B, 4), 48);
}

/// Up, down, left and right at random over every place that can be ridden in: one tile at a time, never into a wall,
/// and never past a keeper who should have noticed.
#[test]
fn speed_never_skips_a_tile_or_a_keeper() {
    let mut r = Rng(11);
    let mut spotted = 0;
    for map in (0..MAPS.len()).filter(|m| rides(*m) && !MAPS[*m].ents.is_empty()) {
        let m = &MAPS[map];
        for (k, e) in m
            .ents
            .iter()
            .filter_map(|e| if let Ent::Keeper(k, _) = e.2 { Some((k, e)) } else { None })
            .chain([(99, &m.ents[0])])
        {
            // From somewhere near the keeper, unbeaten, or anywhere at all.
            let (kx, ky) = m.find(e.0).unwrap();
            let dry = |x: i32, y: i32| {
                !solid(m.tile(x, y)) && m.ent(x, y).is_none() && at(map, x, y, &[true; N_FLAGS]).is_none()
            };
            let Some((x, y)) = (2..12)
                .flat_map(|n| (-n..=n).flat_map(move |a| [(kx + a, ky + n - a.abs()), (kx + a, ky - n + a.abs())]))
                .find(|&(x, y)| dry(x, y))
            else {
                continue;
            };
            let s = save(map, x, y, DOWN, &[F_BIKE, F_RUN], false);
            let mut h = Game::new(5, None);
            assert!(h.load(&s));
            for j in 0..KEEPERS.len() {
                h.flags[j] = false;
            }
            if k == 99 {
                for j in 0..KEEPERS.len() {
                    h.flags[j] = true;
                }
            }
            let mut g = boot(&h.to_save());
            if !g.idle() {
                continue;
            }
            tap(&mut g, Pad::B);
            let mut b = Pad::DOWN;
            let mut last = (g.map, g.x, g.y);
            for i in 0..2500u32 {
                if i % 9 == 0 {
                    b = BTN[r.below(4) as usize] | if r.pct(20) { BTN[r.below(4) as usize] } else { 0 };
                }
                g.tick(b);
                if g.map != map || g.in_battle() {
                    break;
                }
                assert!(
                    (g.x - last.1).abs() + (g.y - last.2).abs() <= 1,
                    "{}: jumped from {last:?} to {},{}",
                    m.name,
                    g.x,
                    g.y
                );
                assert!(!g.blocked(map, g.x, g.y), "{}: inside something at {},{}", m.name, g.x, g.y);
                last = (g.map, g.x, g.y);
                // Settled on a tile that a keeper watches? Then they have spoken.
                if g.prog() == 0 && g.idle_but_moving() && (g.x, g.y) != (x, y) {
                    for (c, _, e) in m.ents {
                        if let Ent::Keeper(j, d) = e {
                            if !g.flags[*j] && lanternkin::story::waits(*j, &g.flags).is_none() {
                                let (kx, ky) = m.find(*c).unwrap();
                                for n in 1..=4 {
                                    let p = (kx + delta(*d).0 * n, ky + delta(*d).1 * n);
                                    assert!(p != (g.x, g.y), "{}: {} never looked up", m.name, KEEPERS[*j].name);
                                    if g.blocked(map, p.0, p.1) {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                } else if !g.idle_but_moving() {
                    if k != 99 {
                        spotted += 1;
                        break;
                    }
                    tap(&mut g, Pad::A);
                    last = (g.map, g.x, g.y);
                }
            }
        }
    }
    assert!(spotted >= 8, "only {spotted} keepers met");
}

/// Straight at full speed through the longest view there is.
#[test]
fn a_keeper_sees_a_rider_at_full_tilt() {
    let mut h = Game::new(3, None);
    assert!(h.load(&save(SHORE, 4, 6, RIGHT, &[F_BIKE, F_RUN], false)));
    h.flags[7] = false;
    let mut g = boot(&h.to_save());
    tap(&mut g, Pad::B);
    for _ in 0..200 {
        g.tick(Pad::RIGHT);
        if !g.idle_but_moving() {
            break;
        }
    }
    assert_eq!((g.x, g.y), (MAPS[SHORE].find('4').unwrap().0, 6));
    for _ in 0..200 {
        tap(&mut g, Pad::A);
        if g.in_battle() {
            return;
        }
    }
    panic!("{}", g.debug());
}

#[test]
fn wild_kin_still_turn_up_and_you_ride_on_afterwards() {
    let (x, y) = (0..MAPS[FERN].h())
        .flat_map(|y| (0..MAPS[FERN].w()).map(move |x| (x, y)))
        .find(|&(x, y)| (0..4).all(|i| MAPS[FERN].tile(x + i, y) == '"'))
        .unwrap();
    let mut g = boot(&save(FERN, x, y, RIGHT, &[F_BIKE, F_RUN], false));
    tap(&mut g, Pad::B);
    let mut n = 0;
    while !g.in_battle() {
        g.tick(if n / 24 % 2 == 0 { Pad::RIGHT } else { Pad::LEFT });
        n += 1;
        assert!(n < 20_000);
    }
    for _ in 0..4000 {
        tap(&mut g, Pad::A);
        if g.idle() {
            break;
        }
    }
    assert!(g.idle() && g.cycling(), "{}", g.debug());
}

#[test]
fn the_bicycle_waits_where_it_cannot_go() {
    for (i, m) in MAPS.iter().enumerate() {
        let puzzle = m.ents.iter().any(|e| matches!(e.2, Ent::Piece(_)))
            || (FROGWALK..=STAIR).contains(&i)
            || (FROSTLIGHT..=FIRSTSTAR).contains(&i);
        assert_eq!(
            rides(i),
            !puzzle && !matches!(m.biome, Biome::Indoor | Biome::Tower | Biome::Cave) || i == CAVE,
            "{}",
            m.name
        );
        if rides(i) {
            continue;
        }
        let mut g = Game::new(1, None);
        g.flags[F_BIKE] = true;
        g.wheels.on = true;
        g.map = i;
        assert!(!g.cycling());
    }

    // In through a door and out again: off, then on, without touching a button. Asking indoors changes nothing.
    let mut g = rider(WICK, 4, 7, UP);
    run(&mut g, Pad::UP, 60);
    assert!(g.map == LODGE && !g.cycling() && g.wheels.on);
    run(&mut g, 0, 40);
    tap(&mut g, Pad::B);
    assert!(g.wheels.on && g.idle());
    let s = g.to_save();
    let mut g = boot(&s);
    for _ in 0..200 {
        g.tick(Pad::DOWN);
        if g.map == WICK {
            break;
        }
    }
    run(&mut g, 0, 60);
    assert!(g.map == WICK && g.cycling());
}

#[test]
fn it_never_learned_to_swim_but_it_comes_along() {
    let all: Vec<usize> = (0..skills::N_SKILLS).map(|k| skills::F_SKILL + k).chain([F_BIKE, F_RUN]).collect();
    let (x, y) = (0..MAPS[SHORE].h())
        .flat_map(|y| (0..MAPS[SHORE].w()).map(move |x| (x, y)))
        .find(|&(x, y)| {
            MAPS[SHORE].tile(x, y) == 's'
                && MAPS[SHORE].ent(x, y).is_none()
                && MAPS[SHORE].tile(x, y + 1) == '~'
                && MAPS[SHORE].tile(x, y + 2) == '~'
        })
        .unwrap();
    let mut h = Game::new(2, None);
    assert!(h.load(&save(SHORE, x, y, DOWN, &all, false)));
    h.party = vec![Kin::new(150, 50)];
    let mut g = boot(&h.to_save());
    tap(&mut g, Pad::B);
    assert!(g.cycling());
    for _ in 0..60 {
        tap(&mut g, Pad::A);
        if g.afloat() {
            break;
        }
    }
    talk_out(&mut g);
    assert!(g.afloat() && !g.cycling());
    tap(&mut g, Pad::B);
    assert!(g.wheels.on && g.afloat());
    run(&mut g, Pad::UP, 40);
    run(&mut g, 0, 60);
    assert!(!g.afloat() && g.cycling(), "{}", g.debug());
}

/// Pressing the way you want to go a little early still takes the turning, with only one direction ever held, as a
/// phone's joystick gives it. Rolling both at once on a D-pad does too.
#[test]
fn turnings_can_be_taken_early() {
    let mut tried = 0;
    for map in (0..MAPS.len()).filter(|m| rides(*m) && *m != MOSS) {
        let m = &MAPS[map];
        let g0 = boot(
            &save(map, m.w() / 2, m.h() / 2, UP, &[F_BIKE, F_RUN], true)
                .lines()
                .map(|l| if l.starts_with("pos") { "pos 0 6 9 1\n".into() } else { format!("{l}\n") })
                .collect::<String>(),
        );
        let open = |x: i32, y: i32| !g0.blocked(map, x, y) && m.ent(x, y).is_none();
        let wall = |x: i32, y: i32| solid(m.tile(x, y)) && m.tile(x, y) != '~' && m.ent(x, y).is_none();
        let mut here = 0;
        for y in 1..m.h() - 1 {
            for x in 4..m.w() - 2 {
                // Four tiles of run-up, wall above, and an opening above the last.
                if here < 2
                    && (0..5).all(|i| open(x - i, y))
                    && open(x + 1, y)
                    && open(x, y - 1)
                    && open(x, y - 2)
                    && wall(x - 1, y - 1)
                    && wall(x - 2, y - 1)
                    && ![x, x - 1, x - 2].iter().any(|&q| at(map, q, y - 1, &g0.flags).is_some())
                {
                    here += 1;
                    for both in [0, Pad::RIGHT] {
                        let mut g = rider(map, x - 4, y, RIGHT);
                        while g.x < x - 1 {
                            g.tick(Pad::RIGHT);
                            assert!(g.idle_but_moving());
                        }
                        for _ in 0..24 {
                            g.tick(Pad::UP | both);
                            if g.y < y {
                                break;
                            }
                        }
                        assert!((g.x, g.y) == (x, y - 1), "{}: missed the turning at {x},{y}: {},{}", m.name, g.x, g.y);
                        tried += 1;
                    }
                }
            }
        }
    }
    assert!(tried >= 6, "{tried}");
    // Letting go stops on the next tile, and a wall is a wall.
    let mut g = rider(KILN, 1, 7, RIGHT);
    run(&mut g, Pad::RIGHT, 40);
    let x = g.x;
    run(&mut g, 0, 30);
    assert!(g.x <= x + 1 && g.idle());
}

#[test]
fn folk_and_stones_are_well_placed() {
    let story = [
        (MOSS, 0, 7),
        (KILN, 7, 0),
        (KILN, 13, 0),
        (SHORE, 27, 0),
        (SALT, 25, 8),
        (RIME, 33, 15),
        (FLATS, 32, 13),
        (ASH, 14, 20),
        (STAR, 34, 12),
        (TALLOW, 6, 1),
    ];
    let mut flags = [true; N_FLAGS];
    flags[F_BIKE] = false;
    for map in 0..MAPS.len() {
        let m = &MAPS[map];
        let spots: Vec<_> = standing(map, &flags).collect();
        if spots.is_empty() {
            continue;
        }
        let flood = |stop: &dyn Fn(i32, i32) -> bool| {
            let mut q: Vec<(i32, i32)> = (0..m.h())
                .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(m.ent(x, y), Some(Ent::Warp(..))))
                .take(1)
                .collect();
            let mut seen: HashSet<(i32, i32)> = q.iter().copied().collect();
            while let Some((x, y)) = q.pop() {
                for d in 0..4 {
                    let n = (x + delta(d).0, y + delta(d).1);
                    if !solid(m.tile(n.0, n.1))
                        && !m.ent(n.0, n.1).is_some_and(|e| !matches!(e, Ent::Warp(..) | Ent::Fog(_)))
                        && !stop(n.0, n.1)
                        && seen.insert(n)
                    {
                        q.push(n);
                    }
                }
            }
            seen
        };
        let (open, now) = (flood(&|_, _| false), flood(&|x, y| spots.iter().any(|s| (s.0, s.1) == (x, y))));
        assert_eq!(now.len() + spots.len(), open.len(), "{}: something is cut off", m.name);
        for &(x, y, s) in &spots {
            assert!(
                open.contains(&(x, y))
                    && m.ent(x, y).is_none()
                    && !wild_tile(m.tile(x, y))
                    && lanternkin::features::lessons::at(map, x, y, &[false; lanternkin::features::lessons::N])
                        .is_none(),
                "{}: {s:?}",
                m.name
            );
            assert!((0..4).any(|d| now.contains(&(x + delta(d).0, y + delta(d).1))));
            for &(sm, sx, sy) in &story {
                assert!(sm != map || (sx - x).abs() + (sy - y).abs() > 3, "{s:?} crowds a story door");
            }
        }
    }
    for r in &ROADS {
        assert!(rides(r.map));
        for i in 0..=(r.n - 1) * GAP {
            for across in 0..2 {
                let (x, y) = if r.down { (r.x + across, r.y + i) } else { (r.x + i, r.y + across) };
                assert!(
                    !solid(MAPS[r.map].tile(x, y)) && MAPS[r.map].ent(x, y).is_none(),
                    "{}: {x},{y}",
                    MAPS[r.map].name
                );
            }
        }
    }
}

/// Each road, both ways and in either lane, in one go. The gift comes once.
#[test]
fn whole_roads_wake_and_pay_once() {
    for (i, r) in ROADS.iter().enumerate() {
        let mut g: Option<Game> = None;
        for (lap, (back, lane)) in [(false, 1), (true, 0), (false, 0), (true, 1)].into_iter().enumerate() {
            let (a, z) = (r.stone(0), r.stone(r.n - 1));
            let from = if back { z } else { a };
            let d = match (r.down, back) {
                (true, false) => DOWN,
                (true, true) => UP,
                (false, false) => RIGHT,
                _ => LEFT,
            };
            let mut at = (from.0 - delta(d).0, from.1 - delta(d).1);
            if r.down {
                at.0 += lane
            } else {
                at.1 += lane
            }
            let s = match &g {
                Some(g) => g
                    .to_save()
                    .lines()
                    .map(|l| {
                        if l.starts_with("pos") {
                            format!("pos {} {} {} {d}\n", r.map, at.0, at.1)
                        } else {
                            format!("{l}\n")
                        }
                    })
                    .collect(),
                None => save(r.map, at.0, at.1, d, &[F_BIKE, F_RUN], true),
            };
            let mut h = boot(&s);
            if !h.wheels.on {
                tap(&mut h, Pad::B);
            }
            let bag = h.bag[r.gift.0];
            for _ in 0..600 {
                h.tick(BTN[d as usize]);
                if h.wheels.streak.is_some_and(|s| s.n == r.n) {
                    break;
                }
            }
            assert_eq!(h.wheels.streak.map(|s| s.n), Some(r.n), "{} lap {lap}", MAPS[r.map].name);
            talk_out(&mut h);
            assert_eq!(h.bag[r.gift.0], bag + if lap == 0 { r.gift.1 } else { 0 });
            assert_eq!(h.wheels.roads, 1 << i);
            g = Some(h);
        }
        // On foot they stay asleep.
        let mut h = boot(&save(r.map, r.x, r.y, DOWN, &[F_BIKE, F_RUN], true));
        run(&mut h, if r.down { Pad::DOWN } else { Pad::RIGHT }, 200);
        assert_eq!(h.wheels.streak, None);
    }
}

/// From Barm's tray to Tansy by the shortest way, stopping for nothing. Frames taken.
fn deliver(bike: bool) -> (i32, Game) {
    let mut g = boot(&save(KILN, 11, 12, LEFT, &[F_BIKE, F_RUN], true));
    if bike {
        tap(&mut g, Pad::B);
    }
    for _ in 0..200 {
        tap(&mut g, Pad::A);
        if g.wheels.errand.is_some() {
            break;
        }
    }
    talk_out(&mut g);
    let mut tiles = 0;
    for (i, &map) in ROUTE.iter().enumerate() {
        assert_eq!(g.map, map, "{}", g.debug());
        let next = ROUTE.get(i + 1).copied();
        let goal = |x: i32, y: i32| match next {
            Some(n) => matches!(MAPS[map].ent(x, y), Some(Ent::Warp(to, ..)) if *to == n),
            None => (x, y) == (11, 3),
        };
        for _ in 0..6000 {
            if g.map != map || g.wheels.errand.is_none() {
                break;
            }
            if g.prog() == 0 && g.idle_but_moving() {
                if let Some(p) = path(&g, goal) {
                    tiles += 1;
                    let b = BTN[p[0] as usize] | if bike { 0 } else { Pad::B };
                    let at = (g.x, g.y);
                    for _ in 0..30 {
                        g.tick(b);
                        if (g.x, g.y) != at {
                            break;
                        }
                    }
                    while g.prog() != 0 && g.map == map {
                        g.tick(b);
                    }
                    continue;
                }
            }
            g.tick(0);
        }
        run(&mut g, 0, 40);
    }
    assert!(g.wheels.errand.is_none() && g.wheels.best > 0, "{} {}", g.m().name, g.debug());
    talk_out(&mut g);
    eprintln!("bicycle {bike}: {} tiles in {} seconds", tiles, clock(g.wheels.best));
    (g.wheels.best, g)
}

#[test]
fn buns_stay_hot_only_on_wheels() {
    let (t, g) = deliver(true);
    assert!(t * 5 / 4 <= HOT, "a perfect ride takes {t}, which leaves no room for a wobble");
    assert!(g.flags[F_BUNS] && g.charms[SWIFT_BELL as usize] == 1 && CHARMS[SWIFT_BELL as usize].name == "Swift Bell");
    let h = Game::new(1, Some(&g.to_save()));
    assert_eq!((h.wheels.best, h.wheels.errand), (t, None));
    let (t, g) = deliver(false);
    assert!(t > HOT && t <= WARM && !g.flags[F_BUNS] && g.coins > 0, "on foot in {t}");
}

#[test]
fn flying_or_stepping_indoors_spoils_the_buns() {
    let mut g = rider(KILN, 11, 9, DOWN);
    g.wheels.errand = Some(5);
    let s = path(&g, |x, y| matches!(MAPS[KILN].ent(x, y), Some(Ent::Warp(HKILN, ..)))).unwrap();
    for d in s {
        let at = (g.x, g.y);
        for _ in 0..40 {
            g.tick(BTN[d as usize]);
            if (g.x, g.y) != at || g.map != KILN {
                break;
            }
        }
        while g.prog() != 0 {
            g.tick(0);
        }
    }
    run(&mut g, 0, 60);
    assert_eq!((g.map, g.wheels.errand), (HKILN, None));
}

/// A save from before any of this, finished: walk past Hesper and the bicycle is yours. Nothing asks for it before
/// that.
#[test]
fn a_finished_save_gets_it_by_walking_past() {
    let s: String = save(MOSS, 13, 8, RIGHT, &[], false)
        .lines()
        .filter(|l| !l.starts_with("wheels"))
        .map(|l| format!("{l}\n"))
        .collect();
    let mut g = boot(&s);
    assert!(!g.flags[F_BIKE] && !g.wheels.always);
    for _ in 0..200 {
        g.tick(Pad::RIGHT);
        if !g.idle_but_moving() {
            break;
        }
    }

    // Leaving half-way through costs nothing: she asks again.
    assert!(!g.flags[F_BIKE] && !g.save_now());
    talk_out(&mut g);
    assert!(g.flags[F_BIKE] && !g.cycling());
    let mut g = boot(&g.to_save());
    tap(&mut g, Pad::B);
    assert!(g.cycling());
    let s = g.to_save();
    let h = boot(&s);
    assert!(h.cycling() && h.to_save() == s, "saved in the saddle");
    // Before the first beacon nobody is there.
    let mut f = [false; N_FLAGS];
    f[F_START] = true;
    assert_eq!(standing(MOSS, &f).count(), 0);
}

#[test]
fn tansy_teaches_running_once() {
    let mut g = boot(&save(WICK, 11, 6, UP, &[], true));
    for _ in 0..100 {
        g.tick(Pad::UP);
        if !g.idle_but_moving() {
            break;
        }
    }
    talk_out(&mut g);
    assert!(g.flags[F_RUN] && g.wheels.always);
    let y = g.y;
    run(&mut g, Pad::UP, 8);
    assert!(g.y < y);
    // The setting is in the menu, whichever rows a platform has.
    for controls in [false, true] {
        let mut g = boot(&g.to_save());
        if controls {
            g.host.controls = vec![("Move".into(), "Any".into())];
        }
        tap(&mut g, Pad::START);
        for _ in 0..8 {
            tap(&mut g, Pad::DOWN);
        }
        tap(&mut g, Pad::A);
        for _ in 0..4 {
            tap(&mut g, Pad::DOWN);
        }
        tap(&mut g, Pad::A);
        assert!(!g.wheels.always);
        tap(&mut g, Pad::RIGHT);
        assert!(g.wheels.always);
    }
}

/// Every string in a source file, each with the code just before it. Comments are left out.
fn strings(source: &str) -> Vec<(String, String)> {
    let code: Vec<&str> = source.lines().map(str::trim).filter(|l| !l.starts_with("//")).collect();
    // A backslash at the end of a line carries a string on to the next.
    let code = code.join("\n").replace("\\\n", "");
    let parts: Vec<&str> = code.split('"').collect();
    let before =
        |i: usize| parts[i - 1].trim_end().chars().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect();
    (1..parts.len()).step_by(2).map(|i| (before(i), parts[i].replace("\\n", " "))).collect()
}

#[test]
fn words_fit_and_can_be_drawn() {
    let all = strings(include_str!("../src/features/bicycle/mod.rs"));
    let mut short = 0;
    for (before, s) in all.iter().filter(|s| !s.1.starts_with("wheels {}")) {
        assert!(s.replace(['{', '}'], "").chars().all(has_glyph), "the font can't print this: {s}");
        // What appears for a moment has one line.
        let near = |code: &str| before.contains(code);
        // Speech has pages, and starts with a name.
        let shown_briefly = near("return")
            || near("=>") && !near("format!")
            || ["self.toast", "if flew", "} else {"].iter().any(|code| near(code));
        if shown_briefly && !s.contains(": ") {
            short += 1;
            assert!(text_w(s) <= 280, "too wide: {s}");
        }
    }
    assert!(
        all.len() > 30 && short > 5,
        "{} strings, {short} of them short: is this test still reading them?",
        all.len()
    );
    // Odd or damaged lines never break a save.
    for bad in ["wheels", "wheels 1", "wheels 7 -3 99999 -1 -5 6 7", "wheels x y"] {
        assert!(Game::new(1, None).load(&format!("{}{bad}\n", save(WICK, 6, 9, DOWN, &[], true))));
    }
}

/// Draw every pose on every kind of ground, to be sure nothing falls off the edge of the picture.
#[test]
fn drawing_holds_up_everywhere() {
    for map in (0..MAPS.len()).filter(|m| rides(*m)) {
        let m = &MAPS[map];
        let (x, y) = (0..m.h())
            .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
            .find(|&(x, y)| !solid(m.tile(x, y)) && m.ent(x, y).is_none())
            .unwrap();
        let mut g = rider(map, x, y, DOWN);
        g.drawing = true;
        for b in BTN {
            run(&mut g, b, 14);
        }
        tap(&mut g, Pad::A);
    }
}
