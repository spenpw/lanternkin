//! Teaching moves, mostly through the buttons: lessons, tutors, who can learn what, and saving.
use lanternkin::{
    battle::*,
    data::*,
    engine::gfx::{has_glyph, text_w, wrap},
    features::lessons::*,
    game::*,
    world::maps::*,
};

use std::collections::HashSet;

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 2);
}

fn taps(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        tap(g, b);
    }
}

/// Corrie has been met, so no letter interrupts: see src/story/corrie.rs for that.
fn boot(save: &str) -> Game {
    let mut g = Game::new(7, Some(&format!("{save}\ncorrie 1\n")));
    g.drawing = false;
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 60);
    assert!(g.idle(), "{}", g.debug());
    g
}

/// Everything done, saved by a version that had never heard of lessons.
fn finished(party: Vec<Kin>) -> Game {
    let mut h = Game::new(3, None);
    h.party = party;
    for f in (0..100).filter(|f| *f != F_NONE) {
        h.flags[f] = true;
    }
    (h.trial, h.coins, h.mats) = (6, 50_000, [99; 4]);
    for i in 48..=50 {
        h.cleared[i] = true;
    } // long since past what stands across the road
    h
}

fn old(g: &Game) -> String {
    g.to_save()
        .lines()
        .filter(|l| !l.starts_with("lessons") && !l.starts_with("taught"))
        .map(|l| format!("{l}\n"))
        .collect()
}

fn placed(s: &str, map: usize, x: i32, y: i32, d: u8) -> String {
    s.lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {map} {x} {y} {d}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

/// Where to stand to face a tile, and which way.
fn beside(g: &Game, map: usize, x: i32, y: i32) -> (i32, i32, u8) {
    (0..4u8)
        .map(|d| (x + delta(d).0, y + delta(d).1, d ^ 1))
        .find(|&(x, y, _)| !g.blocked(map, x, y) && !matches!(MAPS[map].ent(x, y), Some(Ent::Warp(..))))
        .expect("somewhere to stand")
}

fn talk_out(g: &mut Game) {
    for _ in 0..400 {
        if g.idle() {
            return;
        }
        tap(g, Pad::A);
    }
    panic!("never ends: {}", g.debug());
}

/// Finish whatever is being said, but leave menus alone.
fn hush(g: &mut Game) {
    for _ in 0..200 {
        if !g.debug().contains("dialog true") {
            return;
        }
        tap(g, Pad::A);
    }
    panic!("{}", g.debug());
}

fn knows(k: &Kin, m: u8) -> bool {
    k.known().contains(&m)
}

fn mv(n: &str) -> u8 {
    MOVES.iter().position(|m| m.name == n).unwrap_or_else(|| panic!("{n}")) as u8
}

#[test]
fn lessons_read_well_and_repeat_nothing() {
    let mut seen = HashSet::new();
    for m in all_moves() {
        assert!(seen.insert(m), "{} is taught twice", MOVES[m as usize].name);
    }
    let mut names = HashSet::new();
    for m in MOVES {
        assert!(names.insert(m.name) && m.name.chars().chain(m.desc.chars()).all(has_glyph), "{}", m.name);
        assert!(text_w(m.name) <= 100, "{}", m.name);
    }
    for t in [Ty::Plain, Ty::Moss, Ty::Ember, Ty::Tide, Ty::Gale, Ty::Stone, Ty::Spark, Ty::Gloom, Ty::Glow] {
        assert!(LESSONS.iter().filter(|l| MOVES[l.mv as usize].ty == t).count() >= 3, "too few {t:?} lessons");
    }
    let party: Vec<Kin> = (0..6).map(|i| Kin::new(i, 50)).collect();
    for (i, l) in LESSONS.iter().enumerate() {
        assert!(l.hint.chars().all(has_glyph) && text_w(l.hint) <= 284, "{}", l.hint);
        assert!(wrap(&about(i, &party), 280).len() <= 2, "{}", about(i, &party));
        if let Got::Gift(_, s) = l.from {
            assert!(s.chars().all(has_glyph));
        }
    }
    for t in TUTORS {
        assert!(t.talk.chars().chain(t.name.chars()).all(has_glyph));
    }
}

/// Scrolls and tutors can be walked up to, and nothing else gets cut off or seen past while they stand there.
#[test]
fn nothing_stands_in_the_way() {
    // Tiles that docs/STORY.md keeps for new doors.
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
    let g = finished(vec![Kin::new(0, 9)]);
    for map in 0..MAPS.len() {
        let spots: Vec<_> = standing(map, &[false; N]).collect();
        if spots.is_empty() {
            continue;
        }
        let m = &MAPS[map];
        // Every way in, then everywhere you can walk with and without them.
        let flood = |stop: &dyn Fn(i32, i32) -> bool| {
            let mut q: Vec<(i32, i32)> = (0..m.h())
                .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(m.ent(x, y), Some(Ent::Warp(..))))
                .collect();
            q.truncate(1);
            let mut seen: HashSet<(i32, i32)> = q.iter().copied().collect();
            while let Some((x, y)) = q.pop() {
                for d in 0..4 {
                    let n = (x + delta(d).0, y + delta(d).1);
                    if !solid(m.tile(n.0, n.1))
                        && !m.ent(n.0, n.1).is_some_and(|e| {
                            !matches!(
                                e,
                                Ent::Warp(..) | Ent::Fog(_) | Ent::Nook(48..=50, _) | Ent::If(_, _, Ent::Thing(_))
                            ) && !matches!(e, Ent::Thing(t) if !t.solid)
                        })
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
        for &(x, y, s) in &spots {
            assert!(open.contains(&(x, y)) && m.ent(x, y).is_none(), "{}: {s:?} is not on open ground", m.name);
            assert!(!wild_tile(m.tile(x, y)), "{}: {s:?} hides in the grass", m.name);
            assert!(
                (-1..=1).all(|a| (0..=2 - (a as i32).abs()).all(|b| !"TRL".contains(m.tile(x + a, y + b)))),
                "{}: {s:?} is hidden behind something tall",
                m.name
            );
            assert!(
                (0..4).any(|d| now.contains(&(x + delta(d).0, y + delta(d).1))),
                "{}: {s:?} cannot be reached",
                m.name
            );
            for &(sm, sx, sy) in &story {
                assert!(
                    sm != map || (sx - x).abs() + (sy - y).abs() > 3,
                    "{}: {s:?} crowds a door the story needs",
                    m.name
                );
            }
            beside(&g, map, x, y);
        }
        assert_eq!(now.len() + spots.len(), open.len(), "{}: something is cut off", m.name);
        for (_, _, e) in m.ents.iter().filter(|e| matches!(e.2, Ent::Keeper(..))) {
            let Ent::Keeper(k, d) = e else { continue };
            let (kx, ky) = (0..m.h())
                .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
                .find(|&(x, y)| matches!(m.ent(x, y), Some(Ent::Keeper(j, _)) if j == k))
                .unwrap();
            for i in 1..=4 {
                assert!(
                    !spots.iter().any(|s| (s.0, s.1) == (kx + delta(*d).0 * i, ky + delta(*d).1 * i)),
                    "{}: blocks the view of {}",
                    m.name,
                    KEEPERS[*k].name
                );
            }
        }
    }
}

/// A save from before lessons, with the story and the isles all done, can still get every one, by walking up and
/// pressing A.
#[test]
fn every_lesson_can_be_had_by_a_finished_save() {
    let base = old(&finished(vec![Kin::new(0, 40)]));
    for (i, l) in LESSONS.iter().enumerate() {
        let find = |want: &dyn Fn(&Ent) -> bool| {
            (0..MAPS.len())
                .flat_map(|m| MAPS[m].ents.iter().filter(|e| want(&e.2)).map(move |e| (m, MAPS[m].find(e.0).unwrap())))
                .next()
                .unwrap()
        };
        let what = MOVES[l.mv as usize].name;
        let start = boot(&base);
        assert!(start.lessons.iter().all(|h| !h));
        let (map, (x, y)) = match l.from {
            Got::Found(m, x, y) => (m, (x, y)),
            Got::Sold(m, _) => {
                let c = MAPS[m].ents.iter().find(|e| matches!(e.2, Ent::Shop(_))).unwrap().0;
                let (x, y) = MAPS[m].find(c).unwrap();
                (m, (x, y + 1))
            }
            Got::Gift(k, _) => find(&|e| matches!(e, Ent::Keeper(j, _) if *j == k)),
            Got::Trial(_) => find(&|e| matches!(e, Ent::Trial)),
        };
        let (sx, sy, d) = beside(&start, map, x, y);
        let mut g = boot(&placed(&base, map, sx, sy, d));
        if let Got::Sold(..) = l.from {
            for _ in 0..200 {
                if g.debug().starts_with("menus 1") {
                    break;
                }
                tap(&mut g, Pad::A);
            }
            let coins = g.coins;
            // Lessons follow the ordinary goods.
            taps(&mut g, Pad::DOWN, N_BATTLE + on_sale(map, &[false; N]).position(|j| j == i).unwrap());
            tap(&mut g, Pad::A);
            assert_eq!(g.coins, coins - price(i), "{what}");
            hush(&mut g);
            assert!(!on_sale(map, &g.lessons).any(|j| j == i));
            tap(&mut g, Pad::B);
        } else {
            tap(&mut g, Pad::A);
            talk_out(&mut g);
        }
        assert!(g.lessons[i] && g.flags[F_TOLD_LESSON], "{what} was never handed over: {}", g.debug());
        assert_eq!(g.lessons.iter().filter(|h| **h).count(), 1);
        let mut g = boot(&g.to_save());
        assert!(g.lessons[i]);
        // It is not there a second time.
        if let Got::Found(..) = l.from {
            assert_eq!(at(map, x, y, &g.lessons), None);
            tap(&mut g, Pad::A);
            assert!(g.idle());
        }
    }
}

/// Beating a keeper hands over their lesson there and then.
#[test]
fn a_win_brings_its_lesson() {
    for k in [2usize, 26] {
        let mut g = boot(&placed(
            &{
                let mut h = finished(vec![Kin::new(94, 50); 3]);
                h.flags[k] = false;
                old(&h)
            },
            WICK,
            10,
            9,
            DOWN,
        ));
        let mut foe = Kin::new(6, 2);
        foe.hp = 1;
        g.debug_event(Ev::Fight(Foe::Keeper(k), vec![foe]));
        for _ in 0..3000 {
            tap(&mut g, Pad::A);
            if g.flags[k] && g.idle() {
                break;
            }
        }
        assert!(
            g.flags[k] && LESSONS.iter().zip(g.lessons).any(|(l, h)| h && matches!(l.from, Got::Gift(j, _) if j == k)),
            "{}",
            g.debug()
        );
    }
}

#[test]
fn every_kin_learns_a_sensible_number() {
    let total = all_moves().count();
    let count = |s: &Species| all_moves().filter(|&m| suits(s, m) == Can::Yes).count();
    let v: Vec<usize> = SPECIES.iter().map(count).collect();
    let (lo, hi) = (v.iter().min().unwrap(), v.iter().max().unwrap());
    eprintln!(
        "of {total}: from {lo} ({}) to {hi} ({}), {:.1} on average",
        SPECIES[v.iter().position(|n| n == lo).unwrap()].name,
        SPECIES[v.iter().position(|n| n == hi).unwrap()].name,
        v.iter().sum::<usize>() as f32 / v.len() as f32
    );
    for (s, n) in SPECIES.iter().zip(&v) {
        assert!((9..=30).contains(n), "{} can learn {n} of {total}", s.name);
    }
    for m in all_moves() {
        let who: Vec<&Species> = SPECIES.iter().filter(|s| suits(s, m) == Can::Yes).collect();
        let n = &MOVES[m as usize];
        eprintln!(
            "{:<16} {:<6} pow {:>3} cost {} from level {:>2}: {} kin",
            n.name,
            n.ty.name(),
            n.pow,
            n.cost,
            level_for(m),
            who.len()
        );
        assert!(who.len() >= 12, "{} suits only {}", n.name, who.len());
        for s in who {
            let own = s.types();
            if n.ty == Ty::Plain || own.contains(&n.ty) {
                continue;
            }
            // Never fire for a sea kin, and never the greatest moves of another type.
            assert!(
                n.cost <= 3 && own.iter().all(|t| t.against(n.ty) <= 1.0 && n.ty.against(*t) <= 1.0),
                "{} should not learn {}",
                s.name,
                n.name
            );
            assert!(own.iter().all(|&t| t == Ty::Plain || akin(t, n.ty)));
        }
    }
    let by = |n: &str| SPECIES.iter().find(|s| s.name == n).unwrap();
    assert_eq!(suits(by("Puddlet"), mv("Hot Coals")), Can::NotItsKind);
    assert_eq!(suits(by("Puddlet"), mv("Wink")), Can::NotItsKind);
    assert_eq!(suits(by("Kettlekin"), mv("Quick Charge")), Can::AtOdds(Ty::Tide));
    assert_eq!(suits(by("Fizzkit"), mv("Hot Coals")), Can::Yes);
    assert_eq!(suits(by("Fizzkit"), mv("Eruption")), Can::TooMighty);
    assert_eq!(suits(by("Tormount"), mv("Flint Jab")), Can::TooSlow);
    assert_eq!(suits(by("Nibbin"), mv("Headlong")), Can::TooLight);
    // Strong moves wait for a grown kin.
    assert_eq!(can(&Kin::new(56, 10), mv("Eruption")), Can::Later(36));
    assert_eq!(can(&Kin::new(56, 36), mv("Eruption")), Can::Yes);
    assert_eq!(can(&Kin::new(0, 5), mv("Nudge")), Can::Knows);
}

/// Every kin, taught everything it can learn, through every way of blazing up, the lodge, more levels and a save.
#[test]
fn nothing_known_is_ever_lost() {
    for sp in 0..SPECIES.len() {
        let ways: Vec<u16> = SPECIES[sp]
            .evo
            .iter()
            .map(|e| e.1 as u16)
            .chain(SPECIES[sp].alt.iter().map(|a| a.1 as u16))
            .collect();
        for (n, to) in std::iter::once(None).chain(ways.into_iter().map(Some)).enumerate() {
            if to.is_none() && !SPECIES[sp].alt.is_empty() {
                continue;
            }
            let mut g = Game::new(1, None);
            g.flags[F_START] = true;
            let mut k = Kin::new(sp as _, 40);
            for (i, m) in
                all_moves().enumerate().filter(|(_, m)| suits(&SPECIES[sp], *m) == Can::Yes).collect::<Vec<_>>()
            {
                let before = k.known();
                k.teach(m, [Some(0), Some(3), None][(i + n) % 3]);
                assert!(before.iter().all(|m| knows(&k, *m)) && knows(&k, m) && (1..=4).contains(&k.moves.len()));
                assert_eq!(k.moves.iter().collect::<HashSet<_>>().len(), k.moves.len());
            }
            let knew = k.known();
            g.party = vec![Kin::new(0, 9), k];
            let mut g = boot(&g.to_save());
            if let Some(to) = to {
                g.debug_event(Ev::Evolve(1, 0, to as _, true));
                run(&mut g, 0, 460);
                assert!(g.idle() && g.party[1].sp as u16 == to);
            }
            // Off to the lodge and back.
            g.debug_event(Ev::Lodge);
            run(&mut g, 0, 2);
            tap(&mut g, Pad::DOWN);
            tap(&mut g, Pad::A);
            assert_eq!((g.party.len(), g.lodge.len()), (1, 1));
            tap(&mut g, Pad::B);
            let mut g = boot(&g.to_save());
            g.debug_event(Ev::Lodge);
            run(&mut g, 0, 2);
            tap(&mut g, Pad::RIGHT);
            tap(&mut g, Pad::A);
            tap(&mut g, Pad::B);
            let s = g.to_save();
            assert_eq!(Game::new(2, Some(&s)).to_save(), s);
            let k = &mut g.party[1];
            k.lvl = 50;
            assert!(knew.iter().all(|m| knows(k, *m)), "{} forgot something as {}", SPECIES[sp].name, k.name());
        }
    }
}

/// Lessons page, choosing a kin, choosing a slot, and swapping back through the old screen.
#[test]
fn a_lesson_is_taught_through_the_menus() {
    let mut h = finished(vec![Kin::new(2, 14), Kin::new(0, 14), Kin::new(10, 4)]);
    let i = LESSONS.iter().position(|l| l.mv == mv("Tail Sweep")).unwrap();
    h.lessons[i] = true;
    let mut g = boot(&h.to_save());
    let was = g.party[1].clone();
    assert_eq!(was.moves.len(), 4);
    // Menu, Lessons, the only one owned, second kin, third move.
    tap(&mut g, Pad::START);
    taps(&mut g, Pad::DOWN, 3);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::DOWN);
    tap(&mut g, Pad::A);
    taps(&mut g, Pad::DOWN, 2);
    assert_eq!(g.party[1], was, "nothing happens before the choice is made");
    tap(&mut g, Pad::A);
    hush(&mut g);
    let k = &g.party[1];
    assert_eq!((k.moves[2], k.moves[0], k.moves.len()), (mv("Tail Sweep"), was.moves[0], 4));
    assert!(g.save_out.is_some() && g.lessons[i], "saved, and the lesson is still there");
    // It already knows this one now, so nothing more happens.
    let s = g.to_save();
    tap(&mut g, Pad::A);
    taps(&mut g, Pad::A, 2);
    assert_eq!(g.to_save(), s);
    // The next one down has a slot free.
    assert!(g.party[2].moves.len() < 4);
    let n = g.party[2].moves.len();
    tap(&mut g, Pad::DOWN);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::A);
    hush(&mut g);
    assert_eq!((g.party[2].moves.len(), *g.party[2].moves.last().unwrap()), (n + 1, mv("Tail Sweep")));
    // The first learns it from its own page, without using it.
    taps(&mut g, Pad::B, 4);
    assert!(g.idle(), "{}", g.debug());
    tap(&mut g, Pad::START);
    taps(&mut g, Pad::A, 2);
    taps(&mut g, Pad::DOWN, 3);
    taps(&mut g, Pad::A, 2);
    tap(&mut g, Pad::UP);
    let moves = g.party[0].moves.clone();
    tap(&mut g, Pad::A);
    hush(&mut g);
    assert_eq!(g.party[0].moves, moves);
    assert!(knows(&g.party[0], mv("Tail Sweep")));
    // Swap it in and out again by the old way: Kin, Details, first move.
    taps(&mut g, Pad::B, 4);
    for back in [false, true] {
        assert!(g.idle(), "{}", g.debug());
        tap(&mut g, Pad::START);
        taps(&mut g, Pad::A, 4);
        let known = g.party[0].known();
        taps(
            &mut g,
            Pad::DOWN,
            known.iter().position(|&m| m == if back { moves[0] } else { mv("Tail Sweep") }).unwrap(),
        );
        tap(&mut g, Pad::A);
        assert_eq!(g.party[0].moves[0], if back { moves[0] } else { mv("Tail Sweep") });
        taps(&mut g, Pad::B, 4);
    }
    assert_eq!(boot(&g.to_save()).to_save(), {
        let s = g.to_save();
        s
    });
}

/// A tutor is paid once for each kin taught, and never when there is nothing to teach.
#[test]
fn tutors_take_a_fair_price() {
    for (t, tu) in TUTORS.iter().enumerate() {
        for (n, &(m, coins, need)) in tu.teach.iter().enumerate() {
            let sp = (0..SPECIES.len())
                .find(|&s| suits(&SPECIES[s], m) == Can::Yes && !learnset(s).iter().any(|l| l.1 == m))
                .unwrap();
            let mut h = finished(vec![Kin::new(sp as _, 40), Kin::new(sp as _, 40)]);
            h.flags[F_TOLD_TUTOR] = n > 0;
            let (x, y, d) = beside(&h, tu.at.0, tu.at.1, tu.at.2);
            let s = placed(&h.to_save(), tu.at.0, x, y, d);
            for poor in [true, false] {
                let mut g = boot(&s);
                (g.coins, g.mats) = if poor { (coins - 1, need) } else { (coins, need) };
                for _ in 0..200 {
                    if g.debug().starts_with("menus 1") {
                        break;
                    }
                    tap(&mut g, Pad::A);
                }
                assert!(g.flags[F_TOLD_TUTOR], "tutor {t}");
                taps(&mut g, Pad::DOWN, n);
                taps(&mut g, Pad::A, 3);
                hush(&mut g);
                if poor {
                    assert_eq!((g.coins, g.mats, knows(&g.party[0], m)), (coins - 1, need, false));
                    continue;
                }
                assert_eq!((g.coins, g.mats, knows(&g.party[0], m)), (0, [0; 4], true), "{}", MOVES[m as usize].name);
                (g.coins, g.mats) = (9000, [50; 4]);
                taps(&mut g, Pad::A, 3);
                assert_eq!((g.coins, g.mats), (9000, [50; 4]), "paid for something it already knew");
            }
        }
    }
}

#[test]
fn saves_round_trip_and_broken_lines_do_no_harm() {
    let mut h = finished(vec![Kin::new(3, 24), Kin::new(10, 9)]);
    h.lodge = vec![Kin::new(25, 30), Kin::new(60, 30)];
    h.party[1].teach(mv("Tail Sweep"), None);
    h.lodge[1].teach(mv("Wing Buffet"), Some(1));
    for i in [0, 4, N - 1] {
        h.lessons[i] = true;
    }

    // Loading once settles when beaten keepers may next ask for a rematch.
    let s = Game::new(1, Some(&h.to_save())).to_save();
    let g = Game::new(1, Some(&s));
    assert_eq!((g.to_save(), &g.party, &g.lodge, g.lessons), (s.clone(), &h.party, &h.lodge, h.lessons));
    // Older saves have none of this, and load as they always did.
    let g = Game::new(1, Some(&old(&h)));
    assert!(g.has_save() && g.lessons.iter().all(|l| !l) && g.party[1].taught.is_empty());
    // A move in use counts as known even if the line about it went missing.
    assert_eq!(g.lodge[1].taught, [mv("Wing Buffet")]);
    let bare: String = old(&h);
    for bad in [
        "lessons",
        "lessons ",
        "lessons 9x1",
        "lessons 1111111111111111111111111111111111111111111111111",
        "taught",
        "taught 0",
        "taught 0 0",
        "taught 0 9 92",
        "taught 7 0 92",
        "taught x 0 92",
        "taught 0 -1 92",
        "taught 0 0 999",
        "taught 0 0 300 -4 x",
        "taught 99999999999999999999 1 1",
        "taught 0 0 5 5 5",
    ] {
        for text in [format!("{bare}{bad}\n"), format!("{bare}{bad}"), bare.replacen('\n', &format!("\n{bad}\n"), 1)] {
            let g = Game::new(1, Some(&text));
            assert!(g.has_save() && g.party.len() == 2 && g.lodge.len() == 2, "{bad:?}");
            assert!(
                g.party
                    .iter()
                    .chain(&g.lodge)
                    .all(|k| k.taught.iter().all(|m| (*m as usize) < MOVES.len()) && k.taught.len() <= 1),
                "{bad:?}"
            );
            let again = g.to_save();
            assert_eq!(Game::new(1, Some(&again)).to_save(), again, "{bad:?}");
        }
    }

    // Good moves on a partly broken line are kept.
    assert_eq!(Game::new(1, Some(&format!("{bare}taught 0 0 999 92 zz\n"))).party[0].taught, [92]);
}

/// Greedy and well-fed players against every keeper from Kilnrow on, with and without everything they could have been
/// taught by then.
#[test]
fn lessons_help_but_do_not_win_by_themselves() {
    // Four well-grown kin of the keeper's level, as in the playthrough's own report.
    let grown = |lvl: u8, pick: usize| {
        let mut sp = [50usize, 59, 65, 68, 71, 56, 62, 98][pick % 8];
        while let Some((l, to)) = SPECIES[sp].evo {
            if lvl >= l {
                sp = to as usize
            } else {
                break;
            }
        }
        Kin::new(sp as _, lvl)
    };
    // What lies on the road before each keeper's level, roughly.
    let by_then = |m: u8, lvl: u8| {
        let (o, tutor) = (LESSONS.iter().find(|l| l.mv == m), TUTORS.iter().find(|t| t.teach.iter().any(|t| t.0 == m)));
        let map = match (o.map(|l| l.from), tutor) {
            (Some(Got::Found(m, ..) | Got::Sold(m, _)), _) => m,
            (Some(Got::Gift(k, _)), _) => return KEEPERS[k].team.iter().map(|t| t.1).max().unwrap() < lvl,
            (_, Some(t)) => t.at.0,
            _ => return lvl > 45,
        };
        lvl > match map {
            FERN | DOWNS => 4,
            MOSS | HMOSS => 5,
            CAVE | WHISPER => 11,
            KILN | HKILN => 13,
            SHORE | FELL => 16,
            SALT | HSALT => 17,
            VAULT | MARSH => 22,
            LOW | HLOW => 24,
            RIME => 25,
            CIDER => 27,
            FOUNDRY => 33,
            NIGHT => 34,
            _ => 38,
        }
    };
    // How good a move is over a few turns for this kin: harm for each turn spent, counting the wait for Focus.
    let worth = |k: &Kin, m: u8| {
        let v = &MOVES[m as usize];
        v.pow as f32 * if k.species().types().contains(&v.ty) { 1.25 } else { 1.0 } * v.acc as f32
            / 100.0
            / (1.0 + v.cost as f32 * 0.12)
    };
    let mut r = Rng(99);
    let mut fight = |k: usize, taught: bool, bold: bool| {
        let top = KEEPERS[k].team.iter().map(|t| t.1).max().unwrap();
        let mut wins = 0;
        for round in 0..200 {
            let mut mine: Vec<Kin> = (0..4).map(|j| grown(top - (j as u8 + 1) / 2, round + j * 3)).collect();
            if taught {
                for q in &mut mine {
                    for m in all_moves() {
                        if by_then(m, top) && can(q, m) == Can::Yes {
                            q.teach(m, None);
                        }
                    }
                    // The best four of all it knows: one free, the rest the best of different types.
                    let mut all = q.known();
                    all.sort_by(|a, b| worth(q, *b).total_cmp(&worth(q, *a)));
                    let free =
                        *all.iter().find(|m| MOVES[**m as usize].cost == 0 && MOVES[**m as usize].pow > 0).unwrap();
                    let mut pick = vec![free];
                    for m in all {
                        if pick.len() < 4
                            && !pick.contains(&m)
                            && pick[1..].iter().all(|p| MOVES[*p as usize].ty != MOVES[m as usize].ty)
                        {
                            pick.push(m);
                        }
                    }
                    // The bold open with whatever raises Attack the most.
                    if bold {
                        if let Some(m) = ["Stoke", "Inspire"].iter().map(|n| mv(n)).find(|m| knows(q, *m)) {
                            pick.pop();
                            pick.push(m);
                        }
                    }
                    q.moves = pick;
                }
            }
            let mut b = Battle::new(Foe::Keeper(k), mine, KEEPERS[k].team.iter().map(|t| Kin::new(t.0, t.1)).collect());
            let mut heals = 2;
            while b.over.is_none() {
                if b.need_swap {
                    let i = b.mine.iter().position(|k| k.alive()).unwrap();
                    b.send_in(i);
                    continue;
                }
                let me = b.kin(0);
                if me.hp * 3 < me.max_hp() && heals > 0 {
                    heals -= 1;
                    let i = b.side[0].at;
                    b.turn(Action::Item(HONEY, i), &mut r);
                    continue;
                }
                let rouse = (0..me.moves.len()).find(|&i| {
                    bold && b.affordable(0, i)
                        && MOVES[me.moves[i] as usize].fx == Fx::Raise(0, 2)
                        && b.side[0].stage[0] < 2
                        && me.hp * 3 > me.max_hp() * 2
                });
                if let Some(i) = rouse {
                    b.turn(Action::Move(i), &mut r);
                    b.steps.clear();
                    continue;
                }
                let best = (0..me.moves.len())
                    .filter(|&i| b.affordable(0, i))
                    .max_by_key(|&i| b.estimate(0, &MOVES[me.moves[i] as usize]) as i32);
                b.turn(best.map_or(Action::Brace, Action::Move), &mut r);
                b.steps.clear();
            }
            wins += (b.over == Some(Outcome::Won)) as i32;
        }
        wins / 2
    };
    let (mut gain, mut n) = (0, 0);
    for (k, kp) in KEEPERS.iter().enumerate().skip(5) {
        let (a, b, c) = (fight(k, false, false), fight(k, true, false), fight(k, true, true));
        eprintln!("{k:>2} {:<18} {a:>3} -> {b:>3}, bold {c:>3}", kp.name);
        if a < 95 {
            gain += b.max(c) - a;
            n += 1;
        }
    }
    eprintln!("keepers that were not already easy: {:+} on average", gain / n);
    assert!((-5..=20).contains(&(gain / n)), "{}", gain / n);
}

/// A lesson counts from the moment it is picked up, even if the game closes before the message is read.
#[test]
fn a_lesson_survives_closing_the_game_mid_message() {
    let (i, (m, x, y)) = LESSONS
        .iter()
        .enumerate()
        .find_map(|(i, l)| if let Got::Found(m, x, y) = l.from { Some((i, (m, x, y))) } else { None })
        .unwrap();
    let h = finished(vec![Kin::new(0, 20)]);
    let (sx, sy, d) = beside(&h, m, x, y);
    let mut g = boot(&placed(&old(&h), m, sx, sy, d));
    run(&mut g, Pad::A, 1);
    let g2 = boot(&g.to_save());
    assert!(g2.lessons[i] && standing(m, &g2.lessons).all(|s| (s.0, s.1) != (x, y)));
}
