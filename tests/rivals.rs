//! Beaten keepers who relight their lanterns.
use lanternkin::{battle::*, data::*, features::village::DAY, game::*, story::DELUXE, world::maps::*};

fn load(g: &Game) -> Game {
    let s = Game::new(6, Some(&format!("{}\ncorrie 1\n", g.to_save()))).to_save();
    let mut g = Game::new(6, Some(&s));
    assert_eq!(g.to_save(), s);
    g.drawing = false;
    g.tick(Pad::A);
    for _ in 0..200 {
        g.tick(0);
    }
    assert!(g.idle(), "{}", g.debug());
    g
}

/// Standing in front of a keeper beaten just now.
fn beside(k: usize, flags: &[usize], lvl: u8) -> Game {
    let mut g = Game::new(5, None);
    g.party = [52u8, 67, 94, 58, 91, 79]
        .iter()
        .map(|&s| {
            let mut k = Kin::new(s as _, lvl);
            (k.gift, k.train) = ([15; 4], [10; 4]);
            k.hp = k.max_hp();
            k
        })
        .collect();
    for f in flags.iter().chain(&[F_START]) {
        g.flags[*f] = true;
    }
    let (m, c) = MAPS
        .iter()
        .enumerate()
        .find_map(|(m, map)| {
            map.entities.iter().find(|e| matches!(e.2, Entity::Keeper(j, _) if j == k)).map(|e| (m, e.0))
        })
        .unwrap();
    let (x, y) = MAPS[m].find(c).unwrap();
    let d0 = (0..4u8)
        .find(|&q| {
            let (dx, dy) = delta(q);
            !g.blocked(m, x + dx, y + dy)
        })
        .unwrap();
    let (dx, dy) = delta(d0);
    (g.map, g.x, g.y, g.dir) = (m, x + dx, y + dy, d0 ^ 1);
    g.been[m] = true;
    g.embers.beaten(k, g.village.day());
    load(&g)
}

fn days(g: &mut Game, n: i32) {
    g.village.pass(n * DAY);
}

/// Fights with the strongest move it can pay for until the talk afterwards is over.
fn win(g: &mut Game) {
    let mut fought = false;
    for i in 0..60_000 {
        let b = match g.arena() {
            None => Pad::A,
            Some(a) => {
                fought = true;
                let k = a.battle.kin(0);
                let steer = |cur: usize, to: usize, cols: usize| {
                    if cur == to {
                        Pad::A
                    } else if cur / cols < to / cols {
                        Pad::DOWN
                    } else if cur / cols > to / cols {
                        Pad::UP
                    } else if cur < to {
                        Pad::RIGHT
                    } else {
                        Pad::LEFT
                    }
                };
                match a.screen() {
                    // After a fall: on to who is next.
                    (6, _) => Pad::B,
                    (1, c) => steer(c, 0, 3),
                    (2, c) => steer(
                        c,
                        (0..k.moves.len())
                            .filter(|&i| a.battle.affordable(0, i))
                            .max_by_key(|&i| (a.battle.estimate(0, &MOVES[k.moves[i] as usize]) * 10.0) as i32)
                            .unwrap(),
                        2,
                    ),
                    (3, c) => {
                        if a.battle.mine[c].alive() {
                            Pad::A
                        } else {
                            Pad::DOWN
                        }
                    }
                    (0, _) => Pad::A,
                    _ => Pad::B,
                }
            }
        };
        g.tick(if i % 2 == 0 { b } else { 0 });
        if i % 2 == 1 && fought && g.idle() {
            return;
        }
    }
    panic!("no battle, or no end to it: {}", g.debug());
}

const BEFORE: [usize; 1] = [F_BEACON];
const ALL: [usize; 4] = [F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END];

#[test]
fn a_rematch_comes_days_later_pays_once_and_touches_nothing_in_the_story() {
    let mut g = beside(0, &[&BEFORE[..], &[0]].concat(), 40);
    assert!(!g.relit(0));
    days(&mut g, 3);
    assert!(!g.relit(0));
    days(&mut g, 1);
    assert!(g.relit(0));
    assert_eq!(g.relit_on(g.map).collect::<Vec<_>>(), [KEEPERS[0].name]);
    // Saying no costs nothing and leaves the lantern lit.
    g.tick(Pad::A);
    for i in 0..4000 {
        g.tick(if i % 2 == 0 { Pad::B } else { 0 });
    }
    assert!(g.idle() && g.relit(0) && g.arena().is_none());
    let (flags, coins, pay) = (g.flags, g.coins, g.rematch_pay(0));
    let mut g = load(&g);
    g.tick(Pad::A);
    win(&mut g);
    let mut same = flags;
    same[lanternkin::features::rekindle::F_TOLD] = true;
    assert_eq!(g.flags, same);
    assert_eq!((g.coins, g.relit(0), g.embers.wins(0)), (coins + pay, false, 1));
    // Loading doesn't bring it back, each rest is longer, and the purse is smaller.
    let mut g = load(&g);
    days(&mut g, 5);
    assert!(!g.relit(0));
    days(&mut g, 1);
    assert!(g.relit(0) && g.rematch_pay(0) < pay + 40);
}

#[test]
fn wardens_wait_for_the_end_and_their_beacon_is_not_lit_twice() {
    let mut g = beside(2, &[&ALL[..3], &[2]].concat(), 50);
    days(&mut g, 50);
    assert!(!g.relit(2));
    let mut g = beside(
        2,
        &[
            &ALL[..],
            &[
                2,
                lanternkin::features::lessons::F_TOLD_LESSON,
                lanternkin::features::skills::F_SKILL,
                lanternkin::features::skills::F_SKILL + 1,
                lanternkin::story::F_KEEPSAKE,
            ],
        ]
        .concat(),
        50,
    );
    days(&mut g, 50);
    assert!(g.relit(2));
    let flags = g.flags;
    g.tick(Pad::A);
    win(&mut g);
    assert_eq!(g.embers.wins(2), 1);
    assert_eq!(
        g.flags
            .iter()
            .zip(&flags)
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, _)| i)
            .collect::<Vec<_>>(),
        [lanternkin::features::rekindle::F_TOLD]
    );
}

#[test]
fn losing_a_rematch_keeps_them_beaten() {
    let mut g = beside(0, &[&ALL[..], &[0]].concat(), 40);
    days(&mut g, 9);
    g.debug_event(Event::Fight(Foe::Keeper(0), vec![Kin::new(255 as _, 50); 3]));
    for i in 0..60_000 {
        if g.arena().is_some() {
            for k in &mut g.party {
                k.train = [0; 4];
            }
        }
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
        if i > 600 && g.arena().is_none() && g.idle() {
            break;
        }
    }
    assert!(g.flags[0] && g.embers.wins(0) == 0 && g.relit(0), "{}", g.debug());
}

#[test]
fn old_saves_get_their_rivals_back_a_few_at_a_time() {
    let mut g = Game::new(5, None);
    g.party = vec![Kin::new(3, 40)];
    for f in (0..KEEPERS.len()).chain(ALL).chain([F_START]) {
        g.flags[f] = true;
    }
    days(&mut g, 30);
    let old: String = g.to_save().lines().filter(|l| !l.starts_with("embers")).map(|l| format!("{l}\n")).collect();
    let mut h = Game::new(1, Some(&old));
    assert!(h.has_save());
    let lit = |h: &Game| (0..KEEPERS.len()).filter(|&k| h.relit(k)).count();
    assert_eq!(lit(&h), 0);
    days(&mut h, 1);
    assert!((1..12).contains(&lit(&h)));
    days(&mut h, 4);
    assert_eq!(lit(&h), KEEPERS.len());
    // Nonsense in the line never locks anyone away for good, and nobody unbeaten is ever relit.
    let mad = old.clone() + "embers 5 999999 -3 77 x\n";
    let mut h = Game::new(1, Some(&mad));
    days(&mut h, 14);
    assert_eq!(lit(&h), KEEPERS.len());
    h.flags[7] = false;
    assert!(!h.relit(7));
}

#[test]
fn teams_match_the_story_and_the_player() {
    for (tier, top) in [(1, 18), (2, 24), (3, 42), (4, 50)] {
        for lvl in [5u8, 15, 25, 35, 50, 65, 80] {
            // Once the story is over they keep up with whoever goes on past 50.
            let top = if tier == 4 { top.max(lvl as i32) } else { top };
            for k in 0..KEEPERS.len() {
                let mut g = Game::new(5, None);
                g.party = vec![Kin::new(3, lvl); 5];
                for f in &ALL[..tier] {
                    g.flags[*f] = true;
                }
                let team = g.rematch_team(k);
                assert_eq!(team, g.rematch_team(k));
                let (was, now) =
                    (KEEPERS[k].team.iter().map(|t| t.1).max().unwrap(), team.iter().map(|k| k.level).max().unwrap());
                assert!(
                    now as i32 <= top.max(was as i32 + 2) && now > was && now <= MAX_LEVEL,
                    "{} at {now}",
                    KEEPERS[k].name
                );
                assert!(now as i32 <= (lvl as i32).max(was as i32 + 2));
                assert!(team.len() >= KEEPERS[k].team.len() && team.len() <= 5);
                for t in &team {
                    assert!(
                        t.species().evo.is_none_or(|e| e.0 > t.level),
                        "{} should have grown by {}",
                        t.name(),
                        t.level
                    );
                }
                // Resting the strong ones at the lodge doesn't make it easier.
                let mut h = Game::new(5, None);
                h.flags = g.flags;
                (h.party, h.lodge) = (vec![Kin::new(6, 5); 5], vec![Kin::new(3, lvl); 5]);
                assert_eq!(h.rematch_team(k), team);
            }
        }
    }

    // A purse is worth less than an hour's wandering would have brought in while they rested.
    let mut g = Game::new(5, None);
    g.party = vec![Kin::new(3, 50); 5];
    for f in ALL {
        g.flags[f] = true;
    }
    for k in 0..KEEPERS.len() {
        let p = g.rematch_pay(k);
        assert!((300..=1100).contains(&p), "{} pays {p}", KEEPERS[k].name);
    }
}

/// The same careful player as in the balance report, with kin of the right level.
#[test]
fn rematches_are_a_fair_fight() {
    let mut r = Rng(77);
    let mut out = vec![];
    for (tier, lvl) in [(1usize, 15u8), (2, 21), (3, 32), (4, 46), (4, 60), (4, 70), (4, 80)] {
        let (mut won, mut n) = (0, 0);
        for k in 0..KEEPERS.len() {
            if KEEPERS[k].team.iter().map(|t| t.1).max().unwrap() + 2 > lvl {
                continue;
            }
            let mut g = Game::new(5, None);
            for f in &ALL[..tier] {
                g.flags[*f] = true;
            }
            for s in 0..12 {
                g.party = (0..5)
                    .map(|j| {
                        let mut sp = [50usize, 59, 65, 68, 71, 56, 62, 98][(s + j * 3) % 8];
                        while let Some((l, to)) = SPECIES[sp].evo {
                            if lvl >= l {
                                sp = to as usize
                            } else {
                                break;
                            }
                        }
                        Kin::new(sp as _, lvl - j as u8 / 2)
                    })
                    .collect();
                let mut b = Battle::new(&DELUXE, Foe::Keeper(k), g.party.clone(), g.rematch_team(k));
                b.edge = 20;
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
                        let i = b.sides[0].at;
                        b.turn(Action::Item(HONEY, i), &mut r);
                        continue;
                    }
                    let best = (0..me.moves.len())
                        .filter(|&i| b.affordable(0, i))
                        .max_by_key(|&i| b.estimate(0, &MOVES[me.moves[i] as usize]) as i32);
                    b.turn(best.map_or(Action::Brace, Action::Move), &mut r);
                    b.steps.clear();
                }
                n += 1;
                won += (b.over == Some(Outcome::Won)) as i32;
            }
        }
        out.push((lvl, won * 100 / n));
    }
    eprintln!("rematches won by level: {out:?}");
    assert!(out.iter().all(|o| (50..=97).contains(&o.1)), "{out:?}");
}
