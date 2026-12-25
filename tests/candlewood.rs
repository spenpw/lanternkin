//! Candlewood, visited through the buttons by careful people, careless people, and people who close the game halfway.
use lanternkin::{
    battle::*,
    data::*,
    engine::audio::Synth,
    engine::gfx::{has_glyph, text_w},
    features::candlewood::*,
    game::*,
    world::maps::*,
};

use std::collections::VecDeque;

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 3);
}

fn boot(save: &str, seed: u64) -> Game {
    let mut g = Game::new(seed, Some(save));
    g.drawing = false;
    assert!(g.has_save(), "the save loads");
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 60);
    g
}

/// Somebody in front of the keeper, with some of the save's lines replaced.
fn at_gate(kin: usize, coins: i32, level: u8, wood: Option<&str>) -> Game {
    let mut h = Game::new(3, None);
    h.party = (0..kin).map(|i| Kin::new([10, 7, 18, 12, 16, 22][i], 12 + i as u8)).collect();
    h.party[0].hp = 3;
    h.party[0].charm = 2;
    h.lodge = vec![Kin::new(26, 9)];
    h.bag[HONEY] = 4;
    (h.coins, h.level) = (coins, level);
    for f in [F_START, F_BEACON] {
        h.flags[f] = true;
    }
    let (x, y) = MAPS[CANDLEWOOD].find('K').unwrap();
    let s: Vec<String> = h
        .to_save()
        .lines()
        .filter(|l| wood.is_none() || !l.starts_with("candlewood"))
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {CANDLEWOOD} {} {y} {RIGHT}", x - 1)
            } else {
                l.into()
            }
        })
        .chain(wood.map(String::from))
        .collect();
    boot(&s.join("\n"), 5 + kin as u64)
}

fn visit(g: &Game) -> Option<&Visit> {
    match g.in_wood() {
        Some(Inside::Walk(v)) => Some(v),
        _ => None,
    }
}

fn enter(g: &mut Game) {
    let t = g.ticks;
    while g.in_wood().is_none() {
        tap(g, Pad::A);
        assert!(g.ticks < t + 6000, "never got in: {}", g.debug());
    }
    run(g, 0, 40);
}

/// Everything that must come out of the wood exactly as it went in.
fn belongings(g: &Game) -> String {
    g.to_save()
        .lines()
        .filter(|l| !["candlewood", "seen", "friend", "flags", "coins"].contains(&l.split(' ').next().unwrap()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Presses what `f` says until the candle is done, `delay` frames late when face to face with a kin.
/// Returns how many came along.
fn stay(g: &mut Game, delay: usize, f: impl Fn(&Visit) -> u16) -> u32 {
    let mut q: VecDeque<u16> = vec![0; delay].into();
    let (mut won, mut n) = (0, 0);
    while let Some(v) = visit(g) {
        won = won.max(v.lit.won.count_ones());
        q.push_back(f(v));
        let late = q.pop_front().unwrap();
        g.tick(if v.debug() == "meet" { late } else { f(v) });
        n += 1;
        assert!(n < 40_000, "the visit never ended: {}", visit(g).unwrap().debug());
    }
    let t = g.ticks;
    while !g.idle() {
        tap(g, Pad::B);
        assert!(g.ticks < t + 3000, "stuck at the gate: {}", g.debug());
    }
    won
}

#[test]
fn careful_visitors_fill_the_book() {
    for (level, delay) in [(0, 20), (1, 9), (1, 18), (2, 14)] {
        let mut g = at_gate(3, 5000, level, None);
        let mut count = vec![];
        for n in 0..10 {
            if g.wood.all_won() {
                break;
            }
            let coins = g.coins;
            let (team, lodge) = (g.party.len(), g.lodge.len());
            enter(&mut g);
            assert_eq!(coins - g.coins, if n == 0 { 0 } else { FEE }, "paid once");
            let won = stay(&mut g, delay, |v| v.coach());
            assert_eq!(
                (g.party.len() + g.lodge.len()) as u32,
                (team + lodge) as u32 + won,
                "everybody won over is somewhere"
            );
            assert_eq!(g.party.len(), 6.min(team + won as usize));
            assert_eq!(coins - g.coins, if n == 0 { 0 } else { FEE }, "and no coins are made in there");
            count.push(won);
        }
        println!("level {level} delay {delay}: {count:?}, {:012b}", g.wood.won);
        assert!(count.iter().all(|c| (2..=6).contains(c)), "level {level}, {delay} late: {count:?}");
        assert!(g.wood.all_won(), "level {level}, {delay} late: {:012b} after {count:?}", g.wood.won);
        // Twelve of twelve earns the keepsake, once.
        let had = g.charms[LAST_WICK as usize];
        for _ in 0..2 {
            for _ in 0..60 {
                tap(&mut g, Pad::B);
                if g.idle() {
                    break;
                }
            }
            tap(&mut g, Pad::A);
            run(&mut g, 0, 20);
            for _ in 0..200 {
                tap(&mut g, Pad::B);
                if g.idle() {
                    break;
                }
            }
        }
        assert!(g.flags[F_KEEPSAKE] && g.idle());
        assert_eq!(g.charms[LAST_WICK as usize], had + 1);
    }
}

#[test]
fn careless_visitors_lose_kin_but_nothing_else() {
    type Hands = fn(&Visit) -> u16;
    let runs: [(&str, Hands); 5] = [
        ("runs everywhere", |v| v.coach() | if v.t % 40 > 2 && v.debug() == "walk" { Pad::B } else { 0 }),
        ("never stands still", |v| match &v.stage {
            Stage::Meet(_) => Pad::RIGHT,
            _ => v.coach(),
        }),
        ("never looks up", |v| match &v.stage {
            Stage::Meet(m) if m.mood(v.shaded) == Mood::Look => Pad::RIGHT,
            _ => v.coach(),
        }),
        ("mashes everything", |v| {
            (v.t as u32).wrapping_mul(0x9E37_79B9).rotate_left(9) as u16 & 0x3f & if v.t % 6 < 3 { !0 } else { 0 }
        }),
        ("falls asleep", |_| 0),
    ];
    for (who, hands) in runs {
        let mut g = at_gate(3, 700, 1, Some("candlewood 1 77 0 0 0"));
        let before = belongings(&g);
        enter(&mut g);
        let won = stay(&mut g, 0, hands);
        println!("{who}: {won} won, met {:012b}", g.wood.met);
        if who != "mashes everything" {
            assert_eq!(won, 0, "{who}");
        }
        assert_eq!(g.coins, 700 - FEE);
        if won == 0 {
            assert_eq!(belongings(&g), before, "{who}");
        }
        assert!(g.wood.lit.is_none() && g.idle());
    }
}

fn meeting(who: usize, level: u8, seed: u64) -> Meeting {
    Meeting::new(who, Kin::new(SHY[who].sp as _, 13), false, level, seed)
}

#[test]
fn nothing_runs_without_a_reason_and_every_look_is_announced() {
    for who in 0..SHY.len() {
        for level in 0..3 {
            for seed in 0..12 {
                // Someone who follows the drawing is never so much as frowned at, and always wins.
                for late in [0usize, 10, 19] {
                    let (mut m, mut p, mut s, mut shaded, mut food) =
                        (meeting(who, level, seed * 31 + 7), Pad::default(), Synth::default(), false, [1; 3]);
                    let mut q: VecDeque<u16> = vec![0; late].into();
                    let (mut mind, mut warned) = (m.mind, 0);
                    while m.done.is_none() {
                        q.push_back(m.coach(shaded, &food));
                        p.feed(q.pop_front().unwrap());
                        m.tick(&p, &mut shaded, &mut food, &mut s);
                        assert_eq!(m.fright, 0.0, "{} took fright at somebody careful", m.kin.name());
                        if m.mind == Mind::Heed {
                            warned += 1;
                        }
                        if m.mind == Mind::Look && mind != Mind::Look {
                            assert!(
                                mind == Mind::Heed && warned >= 30,
                                "{} looked round after {warned} frames",
                                m.kin.name()
                            );
                        }
                        if m.mind != Mind::Heed {
                            warned = 0;
                        }
                        mind = m.mind;
                        assert!(m.t < 4200, "{} takes too long", m.kin.name());
                    }
                    assert_eq!(m.done, Some(End::Won));
                }
                // Doing nothing at all is always safe, with the flame open or shaded.
                for dark in [false, true] {
                    let (mut m, p, mut s, mut shaded, mut food) =
                        (meeting(who, level, seed), Pad::default(), Synth::default(), dark, [1; 3]);
                    for _ in 0..3000 {
                        m.tick(&p, &mut shaded, &mut food, &mut s);
                    }
                    assert!(m.done.is_none() && m.fright == 0.0);
                }
            }
        }
    }
}

#[test]
fn a_kin_that_runs_off_says_why() {
    let play = |who: usize, f: &mut dyn FnMut(&Meeting, bool) -> u16| {
        let (mut m, mut p, mut s, mut shaded, mut food) =
            (meeting(who, 1, 9), Pad::default(), Synth::default(), false, [1; 3]);
        for _ in 0..6000 {
            if m.done.is_some() {
                break;
            }
            p.feed(f(&m, shaded));
            m.tick(&p, &mut shaded, &mut food, &mut s);
        }
        (m.done, m.blame())
    };
    for who in 0..SHY.len() {
        // Fidgeting while it looks.
        let (end, why) = play(who, &mut |m, shaded| {
            if !shaded {
                if m.t % 4 < 2 {
                    Pad::A
                } else {
                    0
                }
            } else if m.mind == Mind::Look {
                if m.t % 60 < 30 {
                    Pad::RIGHT
                } else {
                    Pad::LEFT
                }
            } else {
                0
            }
        });
        assert!(end == Some(End::Bolted) && why == Blame::Moved, "{}: {end:?} {why:?}", SPECIES[SHY[who].sp].name);
        // Bringing the open flame right up to it, but only while it looks away.
        let (end, why) = play(who, &mut |m, _| if m.mind == Mind::Busy || m.gap() < POOL { Pad::RIGHT } else { 0 });
        assert!(
            end == Some(End::Bolted) && matches!(why, Blame::Glare | Blame::Moved),
            "{}: {end:?} {why:?}",
            SPECIES[SHY[who].sp].name
        );
        // Creeping up in the dark, then uncovering the flame before it knows you, again and again.
        let (end, why) = play(who, &mut |m, shaded| {
            if m.gap() > REACH - 2.0 {
                if !shaded {
                    if m.t % 4 < 2 {
                        Pad::A
                    } else {
                        0
                    }
                } else if m.mind == Mind::Busy {
                    Pad::RIGHT
                } else {
                    0
                }
            } else if m.mind == Mind::Look && m.t % 4 < 2 {
                Pad::A
            } else {
                0
            }
        });
        assert!(
            end == Some(End::Bolted) && matches!(why, Blame::TooSoon | Blame::Glare),
            "{}: {end:?} {why:?}",
            SPECIES[SHY[who].sp].name
        );
    }
}

#[test]
fn food_is_a_real_choice() {
    // What it likes brings it closer and counts as a spark; anything else is left lying; neither can lose you the kin.
    for who in 0..SHY.len() {
        for kind in 0..3 {
            let (mut m, mut p, mut s, mut shaded, mut food) =
                (meeting(who, 1, 4), Pad::default(), Synth::default(), true, [1; 3]);
            m.pick = kind;
            for _ in 0..1800 {
                let b = if m.t == 30 { Pad::B } else { 0 };
                p.feed(b);
                m.tick(&p, &mut shaded, &mut food, &mut s);
            }
            assert_eq!((food[kind], m.fright), (0, 0.0));
            let likes = SHY[who].food == kind;
            assert_eq!(
                (m.ate, m.sparks, m.it < HOME),
                (likes, likes as i32, likes),
                "{} and {}",
                m.kin.name(),
                FOODS[kind]
            );
        }
    }
}

#[test]
fn the_candle_lasts_as_long_as_it_says() {
    let mut w = Wood::default();
    let mut s = Synth::default();
    w.light(&mut Rng(5));
    let burn = |keys: &dyn Fn(i32) -> u16, w: &mut Wood, s: &mut Synth| {
        let (mut v, mut p, mut n) = (Visit::new(w, 1), Pad::default(), 0);
        loop {
            p.feed(keys(n));
            n += 1;
            if v.tick(&p, w, s).iter().any(|g| matches!(g, Gain::Home(Out::Burnt))) {
                return n;
            }
        }
    };
    let still = burn(&|_| 0, &mut w, &mut s);
    assert!((WAX..WAX + 30).contains(&still), "{still}");
    assert!(w.lit.is_none(), "nothing left to come back to");
    w.light(&mut Rng(5));
    let hurry = burn(&|n| Pad::B | if n / 90 % 2 == 0 { Pad::LEFT } else { Pad::RIGHT }, &mut w, &mut s);
    assert!(hurry < WAX / 2, "running burns it faster: {hurry}");
    // It doesn't burn while you read the pause menu.
    w.light(&mut Rng(5));
    let (mut v, mut p) = (Visit::new(&w, 1), Pad::default());
    for i in 0..500 {
        p.feed(if i == 20 { Pad::START } else { 0 });
        v.tick(&p, &mut w, &mut s);
    }
    assert!(v.pause.is_some() && v.lit.wax > WAX - 40);
}

#[test]
fn every_glade_wakes_and_everybody_can_be_reached() {
    for seed in [1, 77, 0xffffff] {
        for n in (0..60).step_by(2) {
            let mut a: Vec<usize> = awake(seed, n).into_iter().chain(awake(seed, n + 1)).collect();
            a.sort();
            assert_eq!(a, [0, 1, 2, 3, 4, 5], "two visits wake all six");
        }
    }
    assert!(
        (2..40).map(|n| awake(9, n)).collect::<std::collections::HashSet<_>>().len() > 6,
        "and not always the same three"
    );
    for at in 0..=STUMP {
        let m = ground(at);
        assert!((m.w(), m.h()) == (20, 15) && m.rows.iter().all(|r| r.len() == 20));
        let wall = |x: i32, y: i32| solid(m.tile(x, y)) || "12SOMAB".contains(m.raw(x, y));
        let (ex, ey) = m.find('E').unwrap();
        let mut seen = vec![(ex, ey - 1)];
        let mut i = 0;
        while i < seen.len() {
            for d in 0..4 {
                let n = (seen[i].0 + delta(d).0, seen[i].1 + delta(d).1);
                if n.0 >= 0 && n.1 >= 0 && n.0 < 20 && n.1 < 15 && !wall(n.0, n.1) && !seen.contains(&n) {
                    seen.push(n);
                }
            }
            i += 1;
        }
        for c in if at == STUMP { "Sabcdeg" } else { "AB12E" }.chars() {
            let (x, y) = m.find(c).unwrap_or_else(|| panic!("{c} in {at}"));
            assert!((0..4).any(|d| seen.contains(&(x + delta(d).0, y + delta(d).1))), "{c} in glade {at}");
        }
        for (x, y) in &seen {
            assert!("AB12SOMEabcdeg.,:\"~".contains(m.raw(*x, *y)));
        }
    }

    // The wood holds what its kin like, and nobody is met twice.
    for g in 0..6 {
        assert_ne!(SHY[g * 2].food, SHY[g * 2 + 1].food, "two different bushes in {}", GLADES[g]);
    }
    let mut sp: Vec<usize> = SHY.iter().map(|s| s.sp).collect();
    assert!(
        sp.iter().all(|s| MAPS[CANDLEWOOD].wild.iter().any(|w| w.0 as usize == *s)),
        "the journal says where to look"
    );
    sp.sort();
    sp.dedup();
    assert_eq!(sp.len(), 12);
}

#[test]
fn closing_the_game_loses_nothing() {
    let mut g = at_gate(3, 700, 1, Some("candlewood 4 77 0 0 0"));
    let before = belongings(&g);
    enter(&mut g);
    let paid = g.coins;
    assert_eq!(paid, 700 - FEE);
    // Reload over and over: on the path, in a glade, in the middle of a meeting.
    let (mut met, mut wax) = (vec![], WAX);
    for round in 0..14 {
        for _ in 0..170 + round * 23 {
            let Some(v) = visit(&g) else { break };
            let b = v.coach();
            g.tick(b);
        }
        let Some(v) = visit(&g) else { break };
        if let Stage::Meet(m) = &v.stage {
            met.push((m.who, m.kin.lvl, m.kin.temper, m.kin.gift, m.kin.gild));
        }
        let (lit, team) = (v.lit, g.party.len());
        assert!(g.save_now(), "the page may reload here");
        let s = g.save_out.take().unwrap();
        g = boot(&s, 900 + round as u64);
        assert_eq!((g.wood.lit, g.party.len(), g.coins), (Some(lit), team, paid));
        assert!(lit.wax <= wax);
        wax = lit.wax;
        assert!(g.in_world() && g.map == CANDLEWOOD);
        enter(&mut g);
        assert_eq!(visit(&g).unwrap().lit.gone, lit.gone, "whoever has gone stays gone");
        assert_eq!(g.coins, paid, "going back in is free");
    }
    assert!(met.len() >= 2, "{met:?}");
    for a in &met {
        for b in &met {
            assert!(a.0 != b.0 || a == b, "reloading made a different kin");
        }
    }
    while visit(&g).is_some() {
        tap(&mut g, Pad::START);
        tap(&mut g, Pad::DOWN);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 40);
    }
    let extra = g.party.len() - 3;
    let mut after = belongings(&g);
    for k in 0..extra {
        let l = after.lines().filter(|l| l.starts_with("party")).nth(3).unwrap().to_string();
        after = after.replacen(&(l + "\n"), "", 1);
        let _ = k;
    }
    let strip = |s: &str| {
        s.lines()
            .filter(|l| !l.starts_with("lessons") && !l.starts_with("pos"))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(strip(&after), strip(&before));
}

#[test]
fn old_and_broken_saves_load() {
    let g = at_gate(2, 100, 1, None);
    let old: String = g.to_save().lines().filter(|l| !l.starts_with("candlewood")).map(|l| format!("{l}\n")).collect();
    assert_eq!(boot(&old, 1).wood, Wood::default());
    let full = Wood {
        visits: 8,
        seed: 99,
        met: 511,
        won: 5,
        fed: 3,
        lit: Some(Lit { wax: 512, at: 3, gone: 9, picked: 64, food: [3, 0, 2], won: 1 }),
    };
    let mut w = Wood::default();
    let n: Vec<i32> = full.to_save().split_whitespace().skip(1).map(|v| v.parse().unwrap()).collect();
    w.load(&n);
    assert_eq!(w, full);
    for line in [
        "candlewood",
        "candlewood x",
        "candlewood 1 2 3",
        "candlewood -5 -5 -5 -5 -5",
        "candlewood 3 1 99999 99999 99999 2147483647 99 -1 -1 99 -9 5 -1",
        "candlewood 0 0 0 0 0 9000 0 0 0 1 1 1 0",
        "candlewood 5 5 0 0 0 100 2 0 0",
    ] {
        let mut g = boot(&format!("{old}{line}\n"), 2);
        assert!(g.coins == 100 && g.party.len() == 2);
        if g.wood.lit.is_some() {
            enter(&mut g);
            stay(&mut g, 0, |v| v.coach());
        }
        for _ in 0..80 {
            tap(&mut g, Pad::B);
        }
        assert!(g.idle(), "{line}: {}", g.debug());
    }
}

#[test]
fn a_full_team_and_an_empty_purse() {
    let mut g = at_gate(6, 0, 1, None);
    let team = g.party.iter().map(|k| (k.sp, k.lvl, k.hp, k.charm)).collect::<Vec<_>>();
    enter(&mut g); // the first candle is free
    let won = stay(&mut g, 6, |v| v.coach()) as usize;
    assert!(won >= 2 && g.lodge.len() == 1 + won);
    assert_eq!(
        g.party.iter().map(|k| (k.sp, k.lvl, k.hp, k.charm)).collect::<Vec<_>>(),
        team,
        "the team waited by the stove, no better and no worse"
    );
    for k in &g.lodge[1..] {
        let sp = k.sp as usize;
        assert!(g.seen[sp] && g.friend[sp] && (LVLS.0..=LVLS.1).contains(&k.lvl));
    }

    // The second is not.
    for _ in 0..60 {
        tap(&mut g, Pad::A);
        assert!(g.in_wood().is_none());
    }
    assert!(g.coins == 0 && g.wood.visits == 1);
}

#[test]
fn the_way_in_from_whisperwood() {
    // Through the door, past the sign, to the book, and out again.
    let (x, y) = MAPS[WHISPER].find('2').unwrap();
    let s = at_gate(1, 0, 1, None)
        .to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {WHISPER} {x} {} {UP}", y + 1)
            } else {
                l.into()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = boot(&s, 4);
    run(&mut g, Pad::UP, 30);
    run(&mut g, 0, 80);
    assert!(g.map == CANDLEWOOD && g.idle(), "{}", g.debug());
    run(&mut g, Pad::DOWN, 60);
    run(&mut g, 0, 60);
    assert_eq!(g.map, WHISPER);
    // The book opens and closes from the stand.
    let (x, y) = MAPS[CANDLEWOOD].find('B').unwrap();
    let s = g
        .to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {CANDLEWOOD} {} {y} {RIGHT}", x - 1)
            } else {
                l.into()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = boot(&s, 4);
    enter(&mut g);
    assert!(matches!(g.in_wood(), Some(Inside::Book(_))));
    for b in [Pad::RIGHT, Pad::UP, Pad::LEFT, Pad::DOWN, Pad::B] {
        tap(&mut g, b);
    }
    run(&mut g, 0, 60);
    assert!(g.idle() && g.in_wood().is_none(), "{}", g.debug());
}

#[test]
fn everything_said_fits() {
    let fits = |s: &str, w: i32| {
        assert!(s.chars().all(has_glyph), "{s}");
        assert!(text_w(s) <= w, "{s}: {}", text_w(s));
    };
    for s in &SHY {
        fits(s.note, 288);
    }
    for g in GLADES {
        fits(g, 110);
    }
    for b in [Blame::Moved, Blame::Glare, Blame::Flash, Blame::TooSoon, Blame::Ran] {
        fits(b.why(), 288);
    }

    // Every hint anybody can come across.
    let mut seen = std::collections::HashSet::new();
    for who in 0..SHY.len() {
        for seed in 0..6u64 {
            let (mut m, mut p, mut s, mut shaded, mut food) =
                (meeting(who, 1, seed), Pad::default(), Synth::default(), false, [3; 3]);
            let mut r = Rng(seed * 99 + who as u64 + 1);
            let mut b = 0;
            for i in 0..6000 {
                if m.done.is_some() {
                    break;
                }
                if i % 12 == 0 {
                    b = if r.pct(60) {
                        m.coach(shaded, &food)
                    } else {
                        [Pad::RIGHT, Pad::LEFT, Pad::A, Pad::B, Pad::DOWN, 0][r.below(6) as usize]
                    };
                }
                p.feed(b);
                m.tick(&p, &mut shaded, &mut food, &mut s);
                seen.insert(m.hint(shaded));
            }
        }
    }
    assert!(seen.len() > 14, "{}", seen.len());
    for h in seen {
        fits(h.0, 288);
        fits(h.1, 288);
    }
}
