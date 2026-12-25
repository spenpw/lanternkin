//! Prizes for filling the journal, through the real menus.
use lanternkin::{battle::*, data::*, features::leaf, game::*, world::maps::*};

fn press(g: &mut Game, b: u16) {
    g.tick(b);
    g.tick(0);
    g.tick(0);
}

fn load(s: &str) -> Game {
    let mut g = Game::new(6, Some(s));
    g.drawing = false;
    press(&mut g, Pad::A);
    for _ in 0..200 {
        g.tick(0);
    }
    assert!(g.idle(), "{}", g.debug());
    g
}

fn with(friends: usize) -> Game {
    let mut g = Game::new(5, None);
    g.party = vec![Kin::new(3, 20), Kin::new(6, 9)];
    g.flags[F_START] = true;
    for i in 0..friends {
        g.friend[i] = true;
    }
    g
}

const JOURNAL: [u16; 8] = [Pad::START, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::A, Pad::A];

#[test]
fn an_old_save_takes_what_it_has_earned_once() {
    let old: String =
        with(100).to_save().lines().filter(|l| !l.starts_with("leaf")).map(|l| format!("{l}\n")).collect();
    let mut g = load(&old);
    assert_eq!(g.leaves_waiting(), 4);
    let bag = g.bag;
    for b in JOURNAL {
        press(&mut g, b);
    }
    for _ in 0..8 {
        press(&mut g, Pad::A);
        press(&mut g, Pad::DOWN);
    }
    assert_eq!((g.leaves_waiting(), g.leaf), (0, [true, true, true, true, false, false, false, false]));
    assert_eq!(
        (g.bag[LANTERN], g.bag[BRIGHT], g.bag[HONEY], g.charms[LOCKET as usize]),
        (bag[LANTERN] + 5, bag[BRIGHT] + 3, bag[HONEY] + 8, 1)
    );
    let (s, after) = (g.save_out.clone().unwrap(), g.bag);
    let mut g = load(&s);
    assert_eq!(g.leaves_waiting(), 0);
    for i in 0..leaf::N {
        assert!(!g.leaf_take(i));
    }
    assert_eq!(g.bag, after);
}

#[test]
fn a_full_bag_keeps_the_prize_waiting() {
    let mut g = with(12);
    g.bag[LANTERN] = 97;
    assert!(!g.leaf_take(0) && g.bag[LANTERN] == 97 && g.leaves_waiting() == 1);
    g.bag[LANTERN] = 94;
    assert!(g.leaf_take(0) && g.bag[LANTERN] == 99);
}

#[test]
fn the_whole_journal_gives_the_brush_and_later_legends_are_not_needed() {
    let mut g = with(leaf::total() - 1);
    // Kin added after the first 256 don't count, and don't stand in for one that is missing either.
    g.friend.extend([true, true]);
    assert_eq!(g.pages(), leaf::total() - 1);
    assert!(!g.leaf_take(leaf::N - 1) && !g.has_brush());
    let mut g = with(leaf::total());
    g.friend.extend([false, false]);
    assert_eq!(g.leaves_waiting(), leaf::N);

    let mut g = load(&with(leaf::total()).to_save());
    for b in JOURNAL {
        press(&mut g, b);
    }
    press(&mut g, Pad::UP);
    press(&mut g, Pad::A);
    assert!(g.has_brush());
    for i in 0..2000 {
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
        if i > 20 && i % 2 == 1 && g.idle() {
            break;
        }
    }
    assert!(g.idle(), "{}", g.debug());
    // Gild the second kin and nothing about it changes but the shine. Then back again.
    let before = g.party[1].clone();
    for gold in [true, false] {
        for b in [Pad::START, Pad::A, Pad::DOWN, Pad::A, Pad::UP, Pad::UP, Pad::A, Pad::B, Pad::B] {
            press(&mut g, b);
        }
        assert!(g.idle(), "{}", g.debug());
        assert_eq!(g.party[1], Kin { gild: gold, ..before.clone() });
        assert!(g.save_out.as_ref().unwrap().contains("leaf 00000001\n"));
    }
}

#[test]
fn nobody_gilds_without_the_brush() {
    let mut g = load(&with(40).to_save());
    // The same presses land on Lead party instead.
    for b in [Pad::START, Pad::A, Pad::DOWN, Pad::A, Pad::UP, Pad::UP, Pad::A, Pad::B, Pad::B] {
        press(&mut g, b);
    }
    assert!(g.party.iter().all(|k| !k.gild) && g.party[0].sp as usize == 6);
}
