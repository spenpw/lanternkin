//! What stands across the main road after each beacon, who teaches the way past it, and that nobody is ever stuck
//! there.
use lanternkin::flags;
use lanternkin::{battle::Kin, data::*, engine::gfx::has_glyph, features::skills::*, game::*, world::maps::*};
use std::collections::{HashMap, HashSet, VecDeque};

type Spot = (usize, i32, i32);
/// Nibbin's kind of kin: suits no skill at all.
const DUFFER: u16 = 116;
const BEACONS: [usize; 3] = [F_BEACON, F_BEACON + 1, F_BEACON + 2];
/// The skill each stretch of road needs, where you stand to use it, which way you face, and the map beyond.
const STOPS: [(usize, Spot, u8, usize); 4] = [
    (PRUNE, (MOSS, 22, 9), RIGHT, CAVE),
    (SHINE, (CAVE, 9, 3), RIGHT, KILN),
    (CRUMBLE, (KILN, 11, 15), DOWN, SHORE),
    (SWIM, (MARSH, 12, 11), UP, TALLOW),
];

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 3);
}

fn boot(save: &str) -> Game {
    let mut g = Game::new(5, Some(&format!("{save}\ncorrie 1\n")));
    assert!(g.has_save(), "refused: {save}");
    g.drawing = false;
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    assert!(g.idle(), "{}", g.debug());
    g
}

fn moved(save: &str, p: Spot, d: u8) -> String {
    save.lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {} {} {} {d}", p.0, p.1, p.2)
            } else {
                l.into()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Says yes to everything until the world is quiet, whatever comes up on the way.
fn agree(g: &mut Game) {
    let t = g.ticks;
    while !g.idle() {
        tap(g, Pad::A);
        assert!(g.ticks < t + 60_000, "stuck: {}", g.debug());
    }
}

fn button(d: u8) -> u16 {
    [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT][d as usize]
}

/// A game of this version with so many beacons lit and lessons learned.
fn taught(n: usize) -> Game {
    let mut g = Game::new(3, None);
    g.flags[F_START] = true;
    for b in 0..n {
        (g.flags[BEACONS[b]], g.cleared[flags::nooks::skills::TAUGHT + b], g.flags[[2, 5, 8][b]]) = (true, true, true);
        for k in 0..N_SKILLS {
            if taught_by(k) == b {
                g.flags[F_SKILL + k] = true;
            }
        }
    }
    g.flags[F_GAP] = n == 3;
    lanternkin::story::open_gates(&mut g.flags);
    g
}

/// A save from before any of this: no marks, no gap, and perhaps none of the newer lines.
fn old(beacons: usize, end: bool, skills: bool, cleared_line: bool) -> String {
    let mut g = Game::new(3, None);
    g.party = vec![Kin::new(DUFFER, 20)];
    g.flags[F_START] = true;
    for b in BEACONS.iter().take(beacons) {
        g.flags[*b] = true;
    }
    g.flags[F_END] = end;
    if skills {
        for k in 0..N_SKILLS {
            g.flags[F_SKILL + k] = g.flags[BEACONS[taught_by(k)]];
        }
    }
    g.to_save()
        .lines()
        .filter(|l| cleared_line || !l.starts_with("cleared"))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// Everywhere that can be walked to from here, through doors, with the first step of the way to each.
fn walk(g: &Game, from: Spot) -> HashMap<Spot, Option<(Spot, u8)>> {
    let (mut seen, mut q) = (HashMap::from([(from, None)]), VecDeque::from([from]));
    while let Some(p) = q.pop_front() {
        let mut next = vec![];
        for d in 0..4u8 {
            let n = (p.0, p.1 + delta(d).0, p.2 + delta(d).1);
            if !g.blocked(n.0, n.1, n.2) {
                next.push((n, d));
            }
        }
        if let Some(&Ent::Warp(to, mk, d)) = MAPS[p.0].ent(p.1, p.2) {
            let t = MAPS[to].find(mk).unwrap();
            next = vec![((to, t.0 + delta(d).0, t.1 + delta(d).1), 9)];
        }
        for (n, d) in next {
            if let std::collections::hash_map::Entry::Vacant(e) = seen.entry(n) {
                e.insert(Some((p, d)));
                q.push_back(n);
            }
        }
    }
    seen
}

fn maps(s: &HashMap<Spot, Option<(Spot, u8)>>) -> HashSet<usize> {
    s.keys().map(|p| p.0).collect()
}

const HOME: Spot = (WICK, 6, 9);
fn at_stop(g: &Game, i: usize) -> Game {
    boot(&moved(&g.to_save(), STOPS[i].1, STOPS[i].2))
}

fn open(g: &Game, i: usize) -> bool {
    if i == 3 {
        g.afloat() || !g.flags[F_GAP]
    } else {
        g.cleared[ROADS[i].nook]
    }
}

/// Beside this marker, facing it.
fn beside(map: usize, c: char, g: &Game) -> (Spot, u8) {
    let (x, y) = MAPS[map].find(c).unwrap();
    (0..4u8)
        .map(|d| ((map, x - delta(d).0, y - delta(d).1), d))
        .find(|p| !g.blocked(map, p.0 .1, p.0 .2))
        .unwrap()
}

#[test]
fn the_road_on_needs_what_was_just_learned() {
    for (i, &(skill, stop, _, beyond)) in STOPS.iter().enumerate() {
        let n = taught_by(skill) + 1;
        let mut g = taught(n);
        for r in &ROADS[..i.min(3)] {
            g.cleared[r.nook] = true;
        }
        let s = walk(&g, HOME);
        assert!(
            s.contains_key(&stop) && !maps(&s).contains(&beyond),
            "{} isn't needed for {}",
            SKILLS[skill].name,
            MAPS[beyond].name
        );
        if i < 3 {
            assert_eq!((ROADS[i].map, ROADS[i].skill), (stop.0, skill));
            g.cleared[ROADS[i].nook] = true;
        } else {
            g.flags[F_GAP] = false;
        }
        assert!(
            maps(&walk(&g, HOME)).contains(&beyond),
            "{} doesn't open the way to {}",
            SKILLS[skill].name,
            MAPS[beyond].name
        );
        // The Hush still stands behind it: with everything out of the way but the beacon dark, nobody gets further.
        let mut g = taught(n - 1);
        for r in &ROADS {
            g.cleared[r.nook] = true;
        }
        for k in 0..N_SKILLS {
            g.flags[F_SKILL + k] = true;
        }
        assert!(!maps(&walk(&g, HOME)).contains(&beyond), "{} opened early", MAPS[beyond].name);
    }
}

#[test]
fn wardens_teach_as_their_beacon_burns() {
    for (n, w) in WARDENS.iter().enumerate() {
        let mut h = taught(n);
        h.party = [5u16, 1, 11].iter().map(|&s| Kin::new(s, 70)).collect();
        let c = MAPS[[MOSS, KILN, SALT][n]]
            .ents
            .iter()
            .find(|e| matches!(e.2, Ent::Keeper(k, _) if k == w.keeper))
            .unwrap()
            .0;
        let (p, d) = beside([MOSS, KILN, SALT][n], c, &h);
        let mut g = boot(&moved(&h.to_save(), p, d));
        g.drawing = true;
        // Closing the game at any moment after the win must lose nothing: not the beacon, not the lesson, not what
        // stands in the road.
        let mine: Vec<usize> = w.shows.iter().flatten().map(|s| s.2).collect();
        let (mut checked, mut shown, mut was) = (0, 0, 0);
        tap(&mut g, Pad::A);
        while !g.idle() {
            assert!(g.ticks < 60_000, "stuck: {}", g.debug());
            if !g.flags[w.keeper] {
                g.drawing = false;
                tap(&mut g, Pad::A);
                continue;
            }
            g.drawing = checked % 10 == 0;
            let f = g.demo().filter(|f| *f > 0);
            if let Some(f) = f {
                shown += (was == 0) as usize;
                was = f;
            } else {
                was = 0;
                tap(&mut g, Pad::A);
            }
            g.tick(0);
            checked += 1;
            if checked % 31 == 1 {
                let b = Game::new(1, Some(&g.to_save()));
                assert!(
                    b.flags[BEACONS[n]]
                        && b.cleared[flags::nooks::skills::TAUGHT + n]
                        && mine.iter().all(|k| b.knows(*k)),
                    "{} at {checked}",
                    KEEPERS[w.keeper].name
                );
                assert!(ROADS.iter().all(|r| b.cleared[r.nook] == false) && b.flags[F_GAP] == (n == 2));
            }
        }
        assert!(checked > 60 && shown == mine.len(), "{checked} {shown}");
        assert!((0..N_SKILLS).all(|k| g.knows(k) == (taught_by(k) <= n)));
        assert_eq!(boot(&g.to_save()).to_save(), g.to_save());
    }
}

/// Any first kin, a full party of no use, nobody at all: an empty purse and an empty bag still get past every stop.
#[test]
fn a_helper_is_always_to_be_had() {
    let first = [(0u16, 5u8), (2, 5), (4, 5), (1, 20), (3, 20), (5, 20), (DUFFER, 5)];
    for (i, &(skill, stop, _, beyond)) in STOPS.iter().enumerate() {
        let l = LESSONS.iter().find(|l| l.skill == skill).unwrap();
        let mut h = taught(taught_by(skill) + 1);
        for r in &ROADS[..i.min(3)] {
            h.cleared[r.nook] = true;
        }
        (h.bag, h.coins) = ([0; N_ITEMS], 0);
        // A common wild kin on the way here would do as well.
        let near = maps(&walk(&h, HOME));
        assert!(near.iter().any(|&m| {
            let all: u32 = MAPS[m].wild.iter().map(|w| w.1).sum();
            let fit: u32 = MAPS[m].wild.iter().filter(|w| suits(w.0 as usize, skill)).map(|w| w.1).sum();
            fit * 5 > all
        }));
        for full in [false, true] {
            for f in first {
                h.party = vec![Kin::new(f.0, f.1)];
                if full {
                    while h.party.len() < 6 {
                        h.party.push(Kin::new(DUFFER, 9));
                    }
                }
                h.lodge.clear();
                let mut g = at_stop(&h, i);
                // The road explains itself just by being walked into, and says where help is.
                run(&mut g, button(STOPS[i].2), 8);
                run(&mut g, 0, 3);
                assert!(!g.idle(), "walking into it says nothing");
                if g.helper(skill).is_err() {
                    agree(&mut g);
                    assert!(!open(&g, i));
                    // On foot from here to somebody with one to spare, and to a hearth, and back again.
                    let s = walk(&g, stop);
                    let (p, d) = beside(l.map, l.who, &g);
                    assert!(s.contains_key(&p), "{} can't be reached from {}", l.who, MAPS[stop.0].name);
                    assert!(walk(&g, p).contains_key(&stop));
                    let mut v = boot(&moved(&g.to_save(), p, d));
                    tap(&mut v, Pad::A);
                    agree(&mut v);
                    assert!(
                        v.party.iter().chain(&v.lodge).filter(|k| suits(k.sp as usize, skill)).count() == 1,
                        "nothing to spare for {}",
                        SKILLS[skill].name
                    );
                    // Only once: they have a helper now.
                    let n = v.party.len() + v.lodge.len();
                    tap(&mut v, Pad::A);
                    agree(&mut v);
                    assert_eq!(v.party.len() + v.lodge.len(), n);
                    if full {
                        assert_eq!((v.party.len(), v.lodge.len()), (6, 1));
                        // It waits at the hearth. Until it is fetched the road says so and stays shut.
                        let mut w = at_stop(&v, i);
                        tap(&mut w, Pad::A);
                        agree(&mut w);
                        assert!(!open(&w, i));
                        let hearth = [HMOSS, HKILN, HSALT][taught_by(skill)];
                        assert!(maps(&s).contains(&hearth));
                        let host = MAPS[hearth].ents.iter().find(|e| matches!(e.2, Ent::Host(_))).unwrap().0;
                        let (p, d) = beside(hearth, host, &v);
                        v = boot(&moved(&v.to_save(), p, d));
                        tap(&mut v, Pad::A);
                        for _ in 0..4000 {
                            if v.debug().starts_with("menus 1") {
                                break;
                            }
                            tap(&mut v, Pad::A);
                        }
                        // Leave the second at the lodge, then fetch the one that waits there.
                        for b in [Pad::DOWN, Pad::A, Pad::RIGHT, Pad::A, Pad::B] {
                            tap(&mut v, b);
                        }
                        assert!(
                            v.party.len() == 6 && v.helper(skill).is_ok(),
                            "{:?}",
                            v.party.iter().map(|k| k.name()).collect::<Vec<_>>()
                        );
                    }
                    g = at_stop(&v, i);
                    tap(&mut g, Pad::A);
                }
                agree(&mut g);
                assert!(open(&g, i), "{} with {:?} is still shut", MAPS[stop.0].name, f);
                if i < 3 {
                    assert!(maps(&walk(&boot(&g.to_save()), HOME)).contains(&beyond));
                }
            }
        }
        // Worn out, all of them: nothing opens, and a hearth on this side puts it right.
        h.party = vec![Kin::new(DUFFER, 9), Kin::new([6, 12, 19, 10][i], 12)];
        h.party[1].hp = 0;
        h.lodge.clear();
        let mut g = at_stop(&h, i);
        tap(&mut g, Pad::A);
        agree(&mut g);
        assert!(!open(&g, i), "{i}: {:?} at {},{},{}", g.party, g.map, g.x, g.y);
        assert!([HMOSS, HKILN, HSALT].iter().any(|m| maps(&walk(&g, stop)).contains(m)));
        for k in &mut g.party {
            k.heal_full();
        }
        tap(&mut g, Pad::A);
        agree(&mut g);
        assert!(open(&g, i));
    }
}

#[test]
fn the_gap_is_swum_once_and_mended_from_the_far_side() {
    let mut h = taught(3);
    for r in &ROADS {
        h.cleared[r.nook] = true;
    }
    h.party = vec![Kin::new(DUFFER, 30), Kin::new(10, 14)];
    let mut g = at_stop(&h, 3);
    tap(&mut g, Pad::A);
    agree(&mut g);
    assert!(g.afloat() && (g.x, g.y) == (12, 10));
    // Closing the game out there is fine, and the open water still belongs to the Hush.
    let mut g = boot(&g.to_save());
    assert!(g.afloat());
    assert!(!g.paddles(13, 10) && g.paddles(12, 9));
    while (g.x, g.y) == (12, 10) {
        run(&mut g, Pad::RIGHT, 12);
        if g.idle() {
            break;
        }
        agree(&mut g);
    }
    agree(&mut g);
    assert_eq!((g.x, g.y), (12, 10));
    let up = |g: &mut Game| {
        let y = g.y;
        let mut n = 0;
        while g.y == y {
            g.tick(Pad::UP);
            agree(g);
            n += 1;
            assert!(n < 99);
        }
    };
    up(&mut g);
    up(&mut g);
    assert!(!g.afloat() && (g.x, g.y) == (12, 8));
    // Everyone worn out on the far side: no swimming back, but there is the winch.
    for k in &mut g.party {
        k.hp = 0;
    }
    let mut g = boot(&g.to_save());
    assert!(!walk(&g, (MARSH, 12, 8)).contains_key(&(MARSH, 12, 11)));
    for _ in 0..4 {
        if g.dir != DOWN {
            g.tick(Pad::DOWN);
            run(&mut g, 0, 9);
        }
    }
    tap(&mut g, Pad::A);
    agree(&mut g);
    assert!(g.flags[F_GAP] && !g.afloat());
    for _ in 0..4 {
        if g.dir != RIGHT {
            g.tick(Pad::RIGHT);
            run(&mut g, 0, 9);
        }
    }
    tap(&mut g, Pad::A);
    agree(&mut g);
    assert!(!g.flags[F_GAP]);
    let mut g = boot(&g.to_save());
    assert!(walk(&g, (MARSH, 12, 8)).contains_key(&HOME) && maps(&walk(&g, HOME)).contains(&TALLOW));
    // And it stays mended.
    let s = g.to_save();
    for _ in 0..4 {
        if g.dir != RIGHT {
            g.tick(Pad::RIGHT);
            run(&mut g, 0, 9);
        }
    }
    tap(&mut g, Pad::A);
    agree(&mut g);
    assert!(!g.flags[F_GAP] && moved(&g.to_save(), HOME, 0) == moved(&s, HOME, 0));
}

/// Saves from every point in the story before this version, standing anywhere at all.
#[test]
fn old_saves_find_the_road_as_they_left_it() {
    for (n, end) in [(0, false), (1, false), (2, false), (3, false), (3, true)] {
        for skills in [false, true] {
            for line in [false, true] {
                let s = old(n, end, skills, line);
                let mut g = Game::new(1, None);
                assert!(g.load(&s));
                // Whatever a lit beacon opened before is open now, and nothing is across the causeway.
                let mut then = Game::new(1, None);
                then.load(&s);
                for r in &ROADS {
                    then.cleared[r.nook] = true;
                }
                let (was, now) = (walk(&then, HOME), walk(&g, HOME));
                let lost: Vec<&Spot> = was.keys().filter(|p| !now.contains_key(p)).collect();
                // Only the last steps before fog that nobody has passed yet are taken up.
                assert!(
                    lost.iter().all(|p| ROADS.iter().any(|r| r.map == p.0
                        && taught_by(r.skill) >= n
                        && (0..5u8).any(|d| {
                            let q = if d == 4 { (0, 0) } else { delta(d) };
                            matches!(MAPS[p.0].ent(p.1 + q.0, p.2 + q.1), Some(Ent::Nook(i, _)) if *i == r.nook)
                        }))),
                    "{n} {end}: {lost:?}"
                );
                assert!(lost.len() <= if n < 2 { 6 } else { 0 }, "{n}: {lost:?}");
                assert_eq!(maps(&was), maps(&now));
                assert!(!g.flags[F_GAP] && g.knows(PRUNE) == (skills && n > 0));
                // Standing on, beside and beyond every new obstacle.
                for r in ROADS.iter().map(|r| r.map).chain([MARSH]) {
                    for y in 0..MAPS[r].h() {
                        for x in 0..MAPS[r].w() {
                            // Every step near what is new there, and a scatter of the rest.
                            let near = (-3..=3).any(|a| {
                                (-3..=3).any(|b| {
                                    matches!(MAPS[r].ent(x + a, y + b), Some(Ent::If(..) | Ent::Nook(48..=55, _)))
                                })
                            });
                            if !was.contains_key(&(r, x, y)) || !near && (x + y * 3) % 13 != 0 {
                                continue;
                            }
                            let mut g = Game::new(1, None);
                            assert!(g.load(&moved(&s, (r, x, y), 1)));
                            if !lost.contains(&&(r, x, y)) {
                                assert_eq!((g.map, g.x, g.y), (r, x, y));
                            } else {
                                assert!(g.map == r && (g.x - x).abs() + (g.y - y).abs() <= 3);
                            }
                            assert!(!g.blocked(r, g.x, g.y) && now.contains_key(&(r, g.x, g.y)));
                            // Played on and saved by this version, it stays that way.
                            let mut h = Game::new(1, None);
                            assert!(h.load(&g.to_save()) && h.cleared == g.cleared && h.flags == g.flags);
                        }
                    }
                }
                assert_eq!((g.party.len(), g.coins), (1, 200));
            }
        }
    }
}

/// Someone who lit the beacons first learns from the Warden or from a neighbour, and meets only what lies ahead.
#[test]
fn old_saves_can_still_learn() {
    let s = old(1, false, false, false);
    let c = MAPS[MOSS].ents.iter().find(|e| matches!(e.2, Ent::Keeper(2, _))).unwrap().0;
    let mut g = Game::new(1, None);
    g.load(&s);
    g.flags[2] = true;
    let (p, d) = beside(MOSS, c, &g);
    let mut g = boot(&moved(&g.to_save(), p, d));
    for _ in 0..3 {
        tap(&mut g, Pad::A);
        agree(&mut g);
    }
    assert!(g.knows(PRUNE) && g.knows(SHINE) && !g.knows(CRUMBLE) && !g.flags[F_GAP]);
    // The first two are out of the way; the rockfall is still to come, and stays when the game is loaded again.
    let g = boot(&g.to_save());
    assert_eq!(ROADS.map(|r| g.cleared[r.nook]), [true, true, false]);
    let mut h = Game::new(1, None);
    h.load(&g.to_save());
    (h.flags[BEACONS[1]], h.cleared[flags::nooks::skills::TAUGHT + 1]) = (true, true);
    let mut b = Game::new(1, None);
    b.load(&h.to_save());
    assert_eq!(ROADS.map(|r| b.cleared[r.nook]), [true, true, false]);
}

#[test]
fn nana_is_glad_of_a_flight_home() {
    let mut h = taught(2);
    h.party = vec![Kin::new(5, 20)];
    h.been[WICK] = true;
    let mut g = boot(&moved(&h.to_save(), (KILN, 11, 9), DOWN));
    let had = g.bag[HONEY];
    for _ in 0..2 {
        g.fly_to(WICK);
        agree(&mut g);
        assert_eq!((g.map, g.bag[HONEY]), (WICK, had + 3));
        g = boot(&moved(&g.to_save(), (KILN, 11, 9), DOWN));
    }
}

#[test]
fn words_can_be_printed() {
    let ok = |s: &str| assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "{s}");
    for w in &WARDENS {
        for s in [w.first, w.last, w.late].into_iter().chain(w.shows.iter().flatten().map(|s| s.0)) {
            ok(s);
        }
    }
    for r in &ROADS {
        ok(r.what);
    }
    for l in &LESSONS {
        if let Some(s) = l.spare {
            ok(s.2);
            assert!(suits(s.0 as usize, l.skill));
        }
    }
    for w in &WARDENS {
        for s in w.shows.iter().flatten() {
            assert!(suits(s.1 as usize, s.2), "{} can't show how to {}", SPECIES[s.1 as usize].name, SKILLS[s.2].name);
        }
    }
}
