//! Village life, played through the buttons: pastimes, prizes, the market and saving.
mod common;

use common::{boot, moved, run, tap};
use lanternkin::{
    battle::*,
    data::*,
    engine::gfx::{has_glyph, text_w},
    features::village::*,
    game::*,
    world::maps::*,
};

use std::collections::VecDeque;

/// Every place a pastime is offered: map, marker, which one.
const HOSTS: [(usize, char, usize); 5] =
    [(WICK, '5', FISH), (SALT, 'G', FISH), (LOW, 'G', FISH), (MOSS, 'G', RACE), (CKILN, '2', GLASS)];

/// Someone standing beside marker `c` and facing it, with these flags set.
fn beside(map: usize, c: char, flags: &[usize], seed: u64) -> Game {
    let mut h = Game::new(seed, None);
    h.party = vec![Kin::new(10, 12), Kin::new(7, 14), Kin::new(18, 13)];
    h.flags[F_START] = true;
    h.flags[F_POLE] = true;
    for f in flags {
        h.flags[*f] = true;
    }
    let (x, y) = MAPS[map].find(c).unwrap();
    let d = [DOWN, UP, LEFT, RIGHT]
        .into_iter()
        .find(|d| {
            let q = delta(*d);
            !h.blocked(map, x + q.0, y + q.1) && MAPS[map].raw(x + q.0, y + q.1) != c
        })
        .expect("reachable");
    let q = delta(d);
    let s = moved(&h.to_save(), map, x + q.0, y + q.1, d ^ 1);
    boot(&s, seed, 60)
}

/// Mash A until a pastime opens.
fn begin(g: &mut Game) {
    let t = g.ticks;
    while g.pastime().is_none() {
        tap(g, Pad::A);
        assert!(g.ticks < t + 4000, "never began: {}", g.debug());
    }
    run(g, 0, 40);
}

fn leave(g: &mut Game) {
    for b in [Pad::B, Pad::DOWN, Pad::A] {
        run(g, 0, 14);
        if g.pastime().is_some_and(|p| b == Pad::B || p.paused()) {
            tap(g, b);
        }
    }
    run(g, 0, 60);
    assert!(g.idle() && g.pastime().is_none(), "still inside: {}", g.debug());
}

/// Follow the coach for a while, pressing everything `delay` frames late.
fn play(g: &mut Game, frames: usize, delay: usize) {
    play_on(g, frames, &mut VecDeque::from(vec![0u16; delay]))
}

fn play_on(g: &mut Game, frames: usize, q: &mut VecDeque<u16>) {
    for _ in 0..frames {
        let Some(p) = g.pastime() else {
            g.tick(0);
            continue;
        };
        q.push_back(p.coach());
        let b = q.pop_front().unwrap();
        g.tick(b);
    }
}

#[test]
fn every_pastime_starts_finishes_and_can_be_left() {
    for (i, &(map, c, n)) in HOSTS.iter().enumerate() {
        let mut g = beside(map, c, &[], 100 + i as u64);
        assert!(!g.flags[F_TOLD + n]);
        begin(&mut g);
        assert!(g.flags[F_TOLD + n], "explained before the first go");
        // Leave at once, then in the middle of things, then after finishing a round.
        leave(&mut g);
        let (coins, bag, mats, party) = (g.coins, g.bag, g.mats, g.party.clone());
        for wait in [30, 90, 200, 420, 700] {
            begin(&mut g);
            tap(&mut g, Pad::A);
            run(&mut g, 0, wait);
            leave(&mut g);
            assert_eq!(
                (g.coins, g.bag, g.mats, &g.party),
                (coins, bag, mats, &party),
                "leaving {n} after {wait} cost something"
            );
        }
        begin(&mut g);
        let mut t = 0;
        while g.village.paid(n) == 0 {
            play(&mut g, 60, 6);
            t += 1;
            if g.pastime().is_none() || t == 200 {
                break;
            }
        }
        assert!(g.village.paid(n) == 1 && g.coins > coins, "pastime {n} on {} was never finished", MAPS[map].name);
        // The prize is already in the save, and the save is a normal one.
        let s = g.to_save();
        let h = Game::new(1, Some(&s));
        assert_eq!((h.to_save(), &h.village, h.coins), (s, &g.village, g.coins));
        assert!(g.save_now());
        leave(&mut g);
        assert_eq!((g.map, &g.party), (map, &party));
    }
}

/// Everything pressed two thirds of a second late still catches fish, runs races and blows good lanterns.
#[test]
fn slow_hands_can_play() {
    let mut g = beside(WICK, '5', &[], 7);
    begin(&mut g);
    play(&mut g, 24_000, 40);
    let n = g.village.fish.iter().filter(|f| **f > 0).count();
    assert!(n >= 2, "only {n} kinds in 400 seconds");
    let mut g = beside(MOSS, 'G', &[], 8);
    begin(&mut g);
    let mut wins = 0;
    for _ in 0..12 {
        let w = g.village.wins[0];
        play(&mut g, 3200, 40);
        wins += (g.village.wins[0] > w) as i32;
        tap(&mut g, Pad::A);
        run(&mut g, 0, 20);
    }
    assert!(wins >= 4, "{wins} of 12 races");
    let mut g = beside(CKILN, '2', &[], 9);
    begin(&mut g);
    play(&mut g, 16000, 40);
    eprintln!("slow: {n} kinds, {wins}/12 races, glass {}", g.village.glass);
    assert!(g.village.glass >= 200, "glass {}", g.village.glass);
}

/// Hooking a wild kin leads to an ordinary meeting, only if you want one.
#[test]
fn a_wild_kin_can_be_met_or_left() {
    for (map, c, lvls) in [(WICK, '5', 3..=5), (SALT, 'G', 13..=16), (LOW, 'G', 24..=27)] {
        let mut g = beside(map, c, &[], 77);
        begin(&mut g);
        let find = |g: &mut Game| {
            let mut n = 0;
            while g.pastime().unwrap().debug() != "meet" {
                play(g, 1, 0);
                if !g.pastime().unwrap().busy() && n % 40 == 0 && g.pastime().unwrap().debug() != "meet" {
                    tap(g, Pad::A);
                }
                n += 1;
                assert!(n < 400_000, "no wild kin on {}", MAPS[map].name);
            }
            run(g, 0, 16);
        };
        find(&mut g);
        tap(&mut g, Pad::B);
        assert!(g.pastime().is_some_and(|p| !p.busy()) && !g.in_battle());
        find(&mut g);
        let before = g.party.len();
        tap(&mut g, Pad::A);
        run(&mut g, 0, 40);
        assert!(g.in_battle() && lvls.contains(&g.arena().unwrap().battle.kin(1).level));
        // Run away: back on the bank, everyone still there.
        while !g.idle() {
            let b = if g.ticks % 8 < 4 {
                match g.arena().map(|a| a.screen()) {
                    Some((1, 2)) => Pad::LEFT,
                    Some((1, 0 | 1)) => Pad::DOWN,
                    Some((1, 3)) => Pad::RIGHT,
                    _ => Pad::A,
                }
            } else {
                0
            };
            g.tick(b);
            assert!(g.ticks < 9_000_000, "{}", g.debug());
        }
        assert_eq!((g.map, g.party.len() + g.lodge.len()), (map, before));
    }
}

/// Coins a minute from each pastime, with and without the daily purse, beside plain battling at the same stage.
#[test]
fn pastimes_pay_less_than_battling() {
    // Battling: the bot's own pace, walking in the grass and always using its best move.
    let battling = |map: usize, team: &[(u16, u8)]| {
        let mut h = Game::new(4, None);
        h.party = team.iter().map(|t| Kin::new(t.0, t.1)).collect();
        for f in 0..40 {
            h.flags[f] = true;
        }
        for f in F_START..F_END {
            h.flags[f] = true;
        }
        let (x, y) = (0..MAPS[map].h())
            .flat_map(|y| (0..MAPS[map].w()).map(move |x| (x, y)))
            .find(|&(x, y)| wild_tile(MAPS[map].tile(x, y)) && wild_tile(MAPS[map].tile(x + 1, y)))
            .unwrap();
        let s = moved(&h.to_save(), map, x, y, 1);
        let mut g = boot(&s, 5, 60);
        let (c, m, t) = (g.coins, g.mats.iter().sum::<i32>(), g.ticks);
        while g.ticks < t + 36_000 {
            let k = g.ticks % 8 < 4;
            let b = if let Some(a) = g.arena() {
                if !k {
                    0
                } else {
                    match a.screen() {
                        // After a fall: on to who is next.
                        (6, _) => Pad::B,
                        (1, 0) => Pad::A,
                        (1, _) => Pad::LEFT,
                        (2, c) => {
                            let k = a.battle.kin(0);
                            let best = (0..k.moves.len())
                                .filter(|&i| a.battle.affordable(0, i))
                                .max_by_key(|&i| a.battle.estimate(0, &MOVES[k.moves[i] as usize]) as i32)
                                .unwrap();
                            if c == best {
                                Pad::A
                            } else if c / 2 < best / 2 {
                                Pad::DOWN
                            } else if c / 2 > best / 2 {
                                Pad::UP
                            } else if c < best {
                                Pad::RIGHT
                            } else {
                                Pad::LEFT
                            }
                        }
                        (3, c) => {
                            if a.battle.mine[c].alive() {
                                Pad::A
                            } else {
                                Pad::DOWN
                            }
                        }
                        _ => Pad::A,
                    }
                }
            } else if g.idle() || !k {
                if g.in_world() && g.idle() || g.debug().starts_with("menus 0 events 0 dialog false fade false") {
                    if (g.x, g.y) == (x, y) {
                        Pad::RIGHT
                    } else if g.x > x {
                        Pad::LEFT
                    } else {
                        0
                    }
                } else {
                    0
                }
            } else {
                Pad::A
            };
            g.tick(b);
            for k in &mut g.party {
                if g.ticks.is_multiple_of(60) {
                    k.heal_full();
                }
            }
        }
        ((g.coins - c) as f32 / 10.0, (g.mats.iter().sum::<i32>() - m) as f32 / 10.0)
    };
    let fights = [
        battling(FERN, &[(0, 7), (6, 6)]),
        battling(CAVE, &[(10, 11), (7, 13)]),
        battling(SHORE, &[(3, 17), (5, 17)]),
        battling(RIME, &[(3, 28), (13, 28), (5, 28)]),
    ];
    eprintln!("battling, coins and materials a minute: {fights:.1?}");
    // One material is worth about 50 coins at the market.
    let worth = |f: (f32, f32)| f.0 + f.1 * 50.0;
    for (&(map, c, n), fight) in HOSTS.iter().zip([fights[0], fights[2], fights[3], fights[1], fights[1]]) {
        let mut g = beside(map, c, &[], 31);
        g.flags[F_TOLD + n] = true;
        begin(&mut g);
        let (coins, bag, mats, t) = (g.coins, g.bag, g.mats.iter().sum::<i32>(), g.ticks);
        let mut hands = VecDeque::from(vec![0u16; 12]);
        while g.village.paid(n) < PAID[n] {
            play_on(&mut g, 10, &mut hands);
            tap_if_card(&mut g);
            assert!(g.ticks < t + 120_000);
        }
        let mins = (g.ticks - t) as f32 / 3600.0;
        let (c, m) = ((g.coins - coins) as f32 / mins, (g.mats.iter().sum::<i32>() - mats) as f32 / mins);
        let items = (0..N_ITEMS).map(|i| (g.bag[i] - bag[i]) * ITEMS[i].price).sum::<i32>() as f32 / mins;
        eprintln!(
            "{:<20} {n}: day's purse in {mins:.1} min: {c:.0} coins, {m:.1} materials, {items:.0} in lanterns a minute",
            MAPS[map].name
        );
        assert!(
            c + m * 50.0 + items < worth(fight),
            "pastime {n} on {} beats battling: {c} {m} {items} vs {fight:?}",
            MAPS[map].name
        );
        // And after that, nothing at all.
        let (coins, bag, mats) = (g.coins, g.bag, g.mats);
        for _ in 0..60 {
            play(&mut g, 120, 12);
            tap_if_card(&mut g);
        }
        assert_eq!((g.coins, g.bag, g.mats), (coins, bag, mats));
        assert_eq!(g.village.paid(n), PAID[n]);
        // Until the next market day.
        g.village.pass(DAY);
        assert_eq!(g.village.paid(n), 0);
    }
}

/// The coach never leaves a result card by itself.
fn tap_if_card(g: &mut Game) {
    if g.pastime().is_some_and(|p| !p.busy() && p.debug() != "meet") {
        run(g, 0, 14);
        tap(g, Pad::A);
    }
}

#[test]
fn any_kind_of_kin_can_win_a_race() {
    // Each kind of ground gives somebody a home, and every kin finds enough of its own on each course.
    for (name, rows, _) in COURSES {
        for r in rows {
            assert_eq!(r.len(), COURSES[0].1[0].len(), "{name}");
        }
        for t in [Ty::Moss, Ty::Ember, Ty::Tide, Ty::Gale, Ty::Stone, Ty::Spark, Ty::Gloom, Ty::Glow] {
            let home = (0..rows[0].len())
                .filter(|&i| rows.iter().any(|r| footing([t, t], r.as_bytes()[i] as char) > 1.05))
                .count();
            assert!(home >= 4, "{name}: {t:?} is at home on only {home} stretches");
        }
    }
    let (mut worst, mut total, mut n) = (100, [0; 3], 0);
    for sp in [0u16, 2, 6, 8, 10, 12, 14, 16, 18, 24, 47, 77, 43, 255] {
        let mut won = 0;
        for cup in 0..3 {
            let mut g = beside(MOSS, 'G', &[], 900 + sp as u64);
            g.party = vec![Kin::new(sp, 5)];
            g.village.wins = [1; 3];
            begin(&mut g);
            for _ in 0..cup {
                tap(&mut g, Pad::RIGHT);
            }
            for _ in 0..5 {
                let w = g.village.wins[cup];
                play(&mut g, 2700, 10);
                let win = g.village.wins[cup] - w;
                won += win;
                total[cup] += win;
                tap(&mut g, Pad::A);
                run(&mut g, 0, 20);
            }
        }
        n += 5;
        worst = worst.min(won);
        eprintln!("{:<12} wins {won}/15", SPECIES[sp as usize].name);
    }
    eprintln!("wins by cup out of {n}: {total:?}");
    assert!(worst >= 2, "somebody hardly ever wins");
    assert!(total[0] > total[2] && total[0] * 10 > n * 6 && total[2] * 10 > n * 2, "{total:?} of {n}");
}

#[test]
fn a_lantern_is_marked_fairly() {
    for (_, want) in SHAPES {
        assert_eq!(marks(&want, &want), 100);
        assert!(marks(&[9.0; 3], &want) < 25);
    }
    assert!(marks(&[20.0, 30.0, 36.0], &[21.5, 28.0, 38.0]) > 80);
}

#[test]
fn the_market_cannot_be_rerolled() {
    let mut g = beside(MOSS, '$', &[F_BEACON], 55);
    g.coins = 5000;
    let g = &mut boot(&g.to_save(), 1, 60);
    let stock = |g: &Game| g.village.goods(0, Village::tier(&g.flags));
    let first = stock(g);
    // Loading again, with any luck of the draw, or standing about, changes nothing.
    for seed in 2..6 {
        let mut h = boot(&g.to_save(), seed, 60);
        run(&mut h, 0, 5000);
        assert_eq!(stock(&h), first);
    }

    // Buy out the top row through the menu.
    while g.debug().starts_with("menus 0") {
        tap(g, Pad::A);
    }
    let Good::Item(item) = first[0].good else { panic!() };
    let had = g.bag[item];
    for _ in 0..first[0].left + 3 {
        tap(g, Pad::A);
    }
    assert_eq!((g.bag[item] - had, 5000 - g.coins), (first[0].left, first[0].left * first[0].price));
    tap(g, Pad::B);
    assert!(g.idle());
    let h = boot(&g.to_save(), 9, 60);
    assert_eq!(stock(&h)[0].left, 0);
    assert_eq!(stock(&h)[1..], first[1..]);
    // New goods with travel and with another beacon.
    let mut v = g.village.clone();
    v.pass(DAY);
    assert_ne!(v.goods(0, 1), first);
    assert_ne!(g.village.goods(0, 2), first);
}

#[test]
fn market_goods_are_sound_and_fairly_priced() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..40u64 {
        for tier in 0..5 {
            for stall in 0..STALLS {
                let goods = Village::new(seed * 7717 + 5).goods(stall, tier);
                assert_eq!(goods.len(), N_GOODS);
                for (i, l) in goods.iter().enumerate() {
                    seen.insert(l.good.name());
                    assert!(l.left > 0 && goods[..i].iter().all(|o| o.good != l.good));
                    assert!(
                        text_w(&l.good.name()) < 130
                            && l.good.desc().chars().all(has_glyph)
                            && lanternkin::engine::gfx::wrap(&l.good.desc(), 280).len() <= 3
                    );
                    match l.good {
                        Good::Item(i) => {
                            assert!(l.price * 10 >= ITEMS[i].price * 7 && l.price < ITEMS[i].price);
                            assert!(i < N_BATTLE || tier >= 3, "heartstones come late");
                        }
                        Good::Mat(_, n) => assert!(l.price / n >= 45),
                        Good::Charm(_) => assert!(l.price >= 700 && tier >= 2),
                    }
                }
            }
        }
    }
    assert!(seen.len() > 25, "{seen:?}");
}

#[test]
fn village_records_survive_a_save_and_old_or_broken_lines_do_no_harm() {
    let mut g = beside(WICK, '5', &[F_KEEPSAKE], 12);
    g.village.fish = std::array::from_fn(|i| i as i32 * 31);
    (g.village.laps, g.village.wins, g.village.glass) = ([1500, 0, 1711], [3, 0, 1], 288);
    g.village.pass(4321);
    g.village.bought(2, 3, 4);
    let s = g.to_save();
    let h = Game::new(99, Some(&s));
    assert_eq!((&h.village, h.to_save()), (&g.village, s.clone()));
    // A save from before village life: no records, and it still loads and saves.
    let old: String = s.lines().filter(|l| !l.starts_with('v')).map(|l| format!("{l}\n")).collect();
    let a = Game::new(3, Some(&old));
    assert!(a.village.fish.iter().all(|f| *f == 0) && a.map == WICK && a.coins == g.coins);
    assert_eq!(Game::new(4, Some(&a.to_save())).village, a.village);
    // The same old save always opens on the same market.
    assert_eq!(Game::new(4, Some(&old)).village, a.village);
    for bad in [
        "village",
        "village x y",
        "vfish -5 99999999 3",
        "vrace 1 2",
        "vglass 100000",
        "vpaid 1",
        "vsold 9 9 9 9 9 99 -1",
        "vsold -5 1 1 1 1 1",
    ] {
        let h = Game::new(1, Some(&format!("{old}{bad}\n")));
        assert_eq!(h.map, WICK, "{bad}");
        for s in 0..STALLS {
            assert!(h.village.goods(s, 4).iter().all(|l| l.left >= 0));
        }
        assert!(h.village.glass <= 300 && h.village.fish.iter().all(|f| (0..10_000).contains(f)));
        assert_eq!(Game::new(2, Some(&h.to_save())).village, h.village);
    }
}

/// Answers everything with A until the player can walk again. True if a pastime began on the way.
fn talk(g: &mut Game) -> bool {
    let t = g.ticks;
    tap(g, Pad::A);
    while !g.idle() {
        if g.pastime().is_some() {
            return true;
        }
        tap(g, Pad::A);
        assert!(g.ticks < t + 9000, "{}", g.debug());
    }
    false
}

/// The same game, seen by someone who has never had a pole.
fn without_pole(map: usize, mark: char, flags: &[usize]) -> Game {
    let mut g = beside(map, mark, flags, 5);
    g.flags[F_POLE] = false;
    g
}

#[test]
fn nobody_fishes_before_old_withy_has_given_them_a_pole() {
    let spots = || HOSTS.iter().filter(|host| host.2 == FISH);
    assert_eq!(spots().count(), 3);
    for flags in [&[][..], &[F_BEACON]] {
        for &(map, mark, _) in spots() {
            let mut g = without_pole(map, mark, flags);
            assert!(!talk(&mut g), "fished without a pole on {}", MAPS[map].name);
            assert!(!g.flags[F_POLE] && !g.flags[F_TOLD + FISH]);
        }
    }
    // Withy has nothing to give while it is dark.
    let mut g = without_pole(MOSS, '(', &[]);
    talk(&mut g);
    assert!(!g.flags[F_POLE]);
    // Once the light burns the pole is handed over, and it is kept, even if the game stops in mid-sentence.
    let mut g = without_pole(MOSS, '(', &[F_BEACON]);
    tap(&mut g, Pad::A);
    assert!(Game::new(1, Some(&g.to_save())).flags[F_POLE]);
    talk(&mut g);
    let save = g.to_save();
    assert!(Game::new(1, Some(&save)).flags[F_POLE]);
    assert_eq!(Game::new(1, Some(&save)).to_save(), save);
    for &(map, mark, _) in spots() {
        let mut h = without_pole(map, mark, &[F_BEACON]);
        h.flags[F_POLE] = g.flags[F_POLE];
        assert!(talk(&mut h), "couldn't fish on {}", MAPS[map].name);
    }
}

#[test]
fn better_poles_are_earned_and_bring_giants() {
    for (map, mark, first, pole) in [(SALT, 'G', 5, 1), (LOW, 'G', 10, 2)] {
        let mut g = beside(map, mark, &[], 9);
        g.village.fish[first] = 100;
        assert!(talk(&mut g) && g.village.pole == 0, "one kind isn't enough");
        let mut g = beside(map, mark, &[], 9);
        g.village.fish[first..first + 3].fill(100);
        assert!(!talk(&mut g) && g.village.pole == pole);
        let save = g.to_save();
        assert_eq!(Game::new(1, Some(&save)).to_save(), save);
        assert!(talk(&mut g), "and then they fish as before");
    }
    let longest = |pole: u8| {
        let mut g = beside(WICK, '5', &[], 4);
        g.village.pole = pole;
        begin(&mut g);
        play(&mut g, 40_000, 6);
        *g.village.fish[..1].iter().max().unwrap()
    };
    assert!(longest(0) <= 90 && longest(2) > 90);
}

#[test]
fn a_save_that_has_fished_before_keeps_its_pole() {
    let mut g = without_pole(WICK, '5', &[]);
    assert!(!Game::new(1, Some(&g.to_save())).flags[F_POLE], "nobody gets one for nothing");
    g.village.fish[4] = 120;
    assert!(Game::new(1, Some(&g.to_save())).flags[F_POLE]);
    g.village.fish[4] = 0;
    g.flags[F_TOLD + FISH] = true;
    assert!(Game::new(1, Some(&g.to_save())).flags[F_POLE]);
}

#[test]
fn the_record_keeper_gives_each_keepsake_once() {
    let mut g = beside(LOFT, '2', &[F_BEACON], 21);
    g.village.fish = [100; 15];
    g.village.glass = 270;
    let mut talk = || {
        let t = g.ticks;
        tap(&mut g, Pad::A);
        while !g.idle() {
            tap(&mut g, Pad::A);
            assert!(g.ticks < t + 9000);
        }
        g.charms
    };
    let c = talk();
    assert_eq!((c[LOCKET as usize], c[PRISM as usize], c[CLOVER as usize]), (1, 1, 0));
    assert_eq!(talk(), c);
    assert!(g.flags[F_KEEPSAKE] && !g.flags[F_KEEPSAKE + 1] && g.flags[F_KEEPSAKE + 2]);
}

/// Carts, flags and newcomers arrive with the beacons, and never shut anyone in.
#[test]
fn villages_change_with_their_beacons_and_stay_open() {
    let mut g = Game::new(1, None);
    let mut faces = vec![];
    let mut sizes = std::collections::HashMap::new();
    for stage in 0..5usize {
        for f in F_BEACON..F_BEACON + stage {
            g.flags[f] = true;
        }
        faces.push([WICK, MOSS, KILN, SALT, LOW].map(|m| {
            MAPS[m]
                .entities
                .iter()
                .filter(|e| matches!(e.2, Entity::Later(f, ..) | Entity::Stall(_, _, f) if g.flags[f]))
                .count()
        }));
        for m in [WICK, MOSS, KILN, SALT, LOW, LOFT, BAKERY, CKILN] {
            let map = &MAPS[m];
            let open: Vec<_> = (0..map.h())
                .flat_map(|y| (0..map.w()).map(move |x| (x, y)))
                .filter(|p| !solid(g.tile(m, p.0, p.1)))
                .collect();
            let start = *open.iter().find(|p| matches!(map.ent(p.0, p.1), Some(Entity::Warp(..)))).unwrap();
            // Fog and what stands across the main road (tests/roads.rs) aside, every open tile, door and person can be
            // reached, even one an old save might be standing on.
            let (mut seen, mut q) = (vec![start], vec![start]);
            while let Some(p) = q.pop() {
                for d in 0..4 {
                    let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                    let wall = solid(g.tile(m, n.0, n.1))
                        || map.ent(n.0, n.1).is_some_and(|e| {
                            !matches!(
                                e,
                                Entity::Fog(_) | Entity::Warp(..) | Entity::Item(..) | Entity::Nook(48..=50, _)
                            ) && g.blocked(m, n.0, n.1)
                        });
                    if !wall && !seen.contains(&n) {
                        seen.push(n);
                        q.push(n);
                    }
                }
            }
            // Islanders ('i') and whatever skills lead to are for tests/skills.rs.
            for e in map.entities {
                let (x, y) = map.find(e.0).unwrap();
                if matches!(e.2, Entity::Beacon(_) | Entity::Nook(..)) || e.0 == 'i' {
                    continue;
                }
                let counter = matches!(e.2, Entity::Shop(_));
                assert!(
                    counter
                        || seen.contains(&(x, y))
                        || (0..4).any(|d| seen.contains(&(x + delta(d).0, y + delta(d).1))),
                    "{} marker {} is cut off at stage {stage}",
                    map.name,
                    e.0
                );
            }
            // A newcomer may stand where somebody saved, but there is always a way out.
            for p in &open {
                if matches!(map.ent(p.0, p.1), Some(Entity::Later(..) | Entity::Stall(..) | Entity::Pastime(..))) {
                    assert!(
                        (0..4).any(|d| seen.contains(&(p.0 + delta(d).0, p.1 + delta(d).1))),
                        "{}: {p:?} is walled in",
                        map.name
                    );
                }
            }
            // Whoever turns up later takes the tile they stand on and nothing else, whatever brings them.
            let total = seen.len()
                + open
                    .iter()
                    .filter(|p| !seen.contains(p) && map.ent(p.0, p.1).is_some_and(|e| !matches!(e, Entity::Fog(_))))
                    .count();
            assert_eq!(total, *sizes.entry(m).or_insert(total), "{} was cut in two", map.name);
        }
        for &(m, x, y, n, _) in BUNTING {
            for i in 0..n {
                assert!(x + i < MAPS[m].w() && y < MAPS[m].h());
            }
        }
    }
    assert_eq!(faces[0], [0, 0, 0, 0, 1]);
    assert_eq!(faces[1], [1, 2, 0, 0, 1]);
    assert_eq!(faces[4], [1, 2, 2, 2, 2]);
}

#[test]
fn village_words_fit_and_print() {
    let mut all: Vec<&str> = TEACH.iter().chain(&ASK).copied().collect();
    for m in MAPS.iter() {
        for e in m.all() {
            if let Entity::Pastime(_, _, _, t) | Entity::Later(_, _, _, t) = e {
                assert!(!t.is_empty());
                all.extend(t.iter().map(|s| s.1));
            }
        }
    }
    all.extend(CATCHES.iter().map(|c| c.name));
    for s in all {
        assert!(s.chars().all(has_glyph), "{s}");
    }
    for t in TEACH {
        assert!(lanternkin::engine::gfx::wrap(t, 292).len() <= 3, "{t}");
    }
}

/// Random buttons in every pastime: nothing breaks and no kin are lost.
#[test]
fn mashing_breaks_nothing() {
    for (i, &(map, c, _)) in HOSTS.iter().enumerate() {
        for seed in 0..3u64 {
            let mut g = beside(map, c, &[F_BEACON, F_BEACON + 1, F_BEACON + 2], seed * 31 + i as u64);
            let mut r = Rng(seed * 991 + i as u64 * 7 + 3);
            begin(&mut g);
            g.drawing = seed == 0;
            let mut b = 0;
            for t in 0..9000u32 {
                if t % 9 == 0 {
                    b = if r.pct(30) {
                        0
                    } else {
                        [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::A, Pad::A, Pad::A, Pad::B][r.below(8) as usize]
                    };
                }
                g.tick(b);
            }
            if g.in_battle() {
                continue;
            }
            assert!(g.party.len() + g.lodge.len() >= 3);
            let s = g.to_save();
            if g.in_world() || g.pastime().is_some() {
                assert_eq!(Game::new(1, Some(&s)).to_save(), s);
            }
        }
    }
}
