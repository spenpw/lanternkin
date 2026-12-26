//! Turning round to talk to the kin that follows, through the buttons.
mod common;

use common::{boot, moved, run, tap};
use lanternkin::{battle::Kin, features::friendship::*, game::*, world::maps::*};

/// On the path in Wickhollow with one kin a step behind, and the player turned to face it.
fn face_to_face(bond: u8) -> Game {
    let mut g = Game::new(3, None);
    g.party = vec![Kin::new(10, 12)];
    g.party[0].bond = bond;
    g.flags[F_START] = true;
    let mut g = boot(&moved(&g.to_save(), WICK, 11, 9, UP), 5, 60);
    run(&mut g, Pad::UP, 13);
    run(&mut g, 0, 20);
    let up = g.y;
    assert!(up < 9, "went up the path");
    tap(&mut g, Pad::DOWN);
    run(&mut g, 0, 10);
    assert_eq!((g.y, g.dir), (up, DOWN), "turned, but stayed");
    g
}

fn hear_it_out(g: &mut Game) {
    tap(g, Pad::A);
    assert!(!g.idle(), "the kin had nothing to say");
    while !g.idle() {
        tap(g, Pad::A);
        assert!(g.ticks < 9000);
    }
}

#[test]
fn the_kin_behind_you_talks_and_warms_to_you_once_a_day() {
    let mut g = face_to_face(NEW);
    hear_it_out(&mut g);
    let warmer = g.party[0].bond;
    assert!(warmer > NEW);
    hear_it_out(&mut g);
    assert_eq!(g.party[0].bond, warmer, "once a day is enough");
    let save = g.to_save();
    let h = Game::new(1, Some(&save));
    assert_eq!((h.party[0].bond, h.to_save()), (warmer, save));
}

#[test]
fn only_a_good_friend_brings_something_and_only_once_a_day() {
    let things = |g: &Game| g.bag.iter().sum::<i32>() + g.mats.iter().sum::<i32>();
    for (bond, gives) in [(NEW, false), (160, true)] {
        let mut g = face_to_face(bond);
        let had = things(&g);
        hear_it_out(&mut g);
        assert_eq!(things(&g) > had, gives, "warmth {bond}");
        let had = things(&g);
        hear_it_out(&mut g);
        assert_eq!(things(&g), had);
    }
}

#[test]
fn a_tired_kin_says_so_and_gives_nothing() {
    let mut g = face_to_face(200);
    g.party[0].hp = 1;
    let had = g.bag;
    hear_it_out(&mut g);
    assert_eq!(g.bag, had);
}
