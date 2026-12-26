//! A festival evening, through the buttons.
mod common;

use common::{boot, moved, run, tap};
use lanternkin::{battle::Kin, features::village::*, game::*, world::maps::*};
use std::collections::VecDeque;

/// Beside the host on Lamp Night.
fn lamp_night() -> Game {
    let mut g = Game::new(3, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    g.village.pass(5 * DAY);
    boot(&moved(&g.to_save(), WICK, 13, 11, UP), 5, 260)
}

fn begin(g: &mut Game) {
    let until = g.ticks + 3000;
    while g.pastime().is_none() {
        tap(g, Pad::A);
        assert!(g.ticks < until, "never began: {}", g.debug());
    }
    run(g, 0, 40);
}

/// A whole round, pressing everything so many frames late.
fn round(g: &mut Game, late: usize) {
    let mut thumbs = VecDeque::from(vec![0; late]);
    let mut started = false;
    for _ in 0..4000 {
        let play = g.pastime().expect("still catching");
        if started && play.debug() == "card" {
            // The game waits a moment too, so that nobody presses past the score.
            return run(g, 0, 20);
        }
        started |= play.debug() == "catch";
        thumbs.push_back(play.coach());
        g.tick(thumbs.pop_front().unwrap_or(0));
    }
    panic!("the evening never ended");
}

#[test]
fn wishes_are_caught_paid_for_and_kept() {
    let mut g = lamp_night();
    let honey = g.bag[1];
    begin(&mut g);
    assert_eq!(g.bag[1], honey + 2, "the host's present");
    for (late, enough) in [(6, 35), (40, 8)] {
        let coins = g.coins;
        round(&mut g, late);
        println!("{late} frames late: best {}, {} coins", g.village.wishes.best, g.coins - coins);
        assert!(g.coins - coins >= enough, "{late} frames late brings only {}", g.coins - coins);
        tap(&mut g, Pad::B);
        run(&mut g, 0, 60);
        assert!(g.idle(), "{}", g.debug());
        begin(&mut g);
    }
    let h = Game::new(1, Some(&g.to_save()));
    assert_eq!((h.village.wishes, h.coins), (g.village.wishes, g.coins));
    // The purse is empty after three rounds, and packing up half way costs nothing.
    tap(&mut g, Pad::B);
    run(&mut g, 0, 60);
    begin(&mut g);
    round(&mut g, 6);
    let coins = g.coins;
    for _ in 0..2 {
        tap(&mut g, Pad::B);
        run(&mut g, 0, 60);
        begin(&mut g);
        round(&mut g, 6);
    }
    assert_eq!(g.coins, coins);
}

#[test]
fn most_evenings_a_good_player_earns_the_scarf() {
    let mut fine = 0;
    for seed in 0..8 {
        let save = lamp_night().to_save();
        let mut g = boot(&save, seed, 260);
        begin(&mut g);
        round(&mut g, 4);
        println!("{}", g.village.wishes.best);
        fine += (g.village.wishes.best >= FINE_ROUND) as i32;
    }
    assert!((3..=8).contains(&fine), "{fine} of 8");
}
