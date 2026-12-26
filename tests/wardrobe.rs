//! The wardrobe, played through the buttons: the first choice, the looking-glass and the tailors.
mod common;

use common::{boot, moved, run, tap};
use lanternkin::{features::wardrobe::pieces::*, game::*, world::maps::*};

/// In front of the tailor of this hearth, or of the looking-glass, with this many coins.
fn before_the_page(map: usize, coins: i32) -> Game {
    let mut g = Game::new(3, None);
    g.party = vec![lanternkin::battle::Kin::new(10, 12)];
    g.flags[F_START] = true;
    g.coins = coins;
    let (x, y) = MAPS[map].find('(').unwrap();
    let mut g = boot(&moved(&g.to_save(), map, x, y + 1, UP), 5, 60);
    tap(&mut g, Pad::A);
    while g.wardrobe_page().is_none() {
        tap(&mut g, Pad::A);
        assert!(g.ticks < 3000, "{}", g.debug());
    }
    run(&mut g, 0, 5);
    g
}

/// Moves from the last row up to this one.
fn up_to(g: &mut Game, slot: usize) {
    for _ in slot..N_SLOTS {
        tap(g, Pad::UP);
    }
}

fn leave(g: &mut Game, button: u16) {
    tap(g, button);
    run(g, 0, 10);
    assert!(g.idle(), "{}", g.debug());
}

#[test]
fn a_new_hero_can_be_dressed_or_left_alone() {
    for change in [false, true] {
        let mut g = Game::new(1, None);
        run(&mut g, 0, 5);
        tap(&mut g, Pad::A);
        while g.wardrobe_page().is_none() {
            tap(&mut g, Pad::A);
            assert!(g.ticks < 4000, "{}", g.debug());
        }
        if change {
            up_to(&mut g, SKIN);
            tap(&mut g, Pad::RIGHT);
            tap(&mut g, Pad::UP);
        }
        leave(&mut g, Pad::A);
        assert_eq!(g.outfit().0[SKIN], change as u8);
        assert_eq!(g.outfit().0[1..], [0; N_SLOTS - 1]);
    }
}

#[test]
fn trying_on_is_free_and_only_what_is_paid_for_is_kept() {
    for map in [HMOSS, HKILN, HSALT, HLOW] {
        let mut g = before_the_page(map, 5000);
        up_to(&mut g, HAT);
        // The lamplighter's, none, and then the first that is sold here.
        tap(&mut g, Pad::RIGHT);
        tap(&mut g, Pad::RIGHT);
        leave(&mut g, Pad::B);
        assert_eq!((g.outfit(), g.coins), (Outfit::default(), 5000), "it went back on the peg");

        let mut g = before_the_page(map, 5000);
        up_to(&mut g, HAT);
        tap(&mut g, Pad::RIGHT);
        tap(&mut g, Pad::RIGHT);
        tap(&mut g, Pad::A);
        let paid = 5000 - g.coins;
        assert!(paid > 0);
        leave(&mut g, Pad::B);
        let hat = g.outfit().0[HAT];
        assert!(
            hat > 1 && matches!(SLOTS[HAT].1[hat as usize].source, Source::Sold(m, price) if m == map && price == paid)
        );
        let save = g.to_save();
        let h = Game::new(8, Some(&save));
        assert_eq!((h.outfit(), h.coins, h.to_save()), (g.outfit(), g.coins, save));
    }
}

#[test]
fn an_empty_purse_buys_nothing_and_never_traps_anyone() {
    let mut g = before_the_page(HLOW, 0);
    up_to(&mut g, COAT);
    tap(&mut g, Pad::LEFT);
    tap(&mut g, Pad::A);
    for _ in COAT..N_SLOTS {
        tap(&mut g, Pad::DOWN);
    }
    tap(&mut g, Pad::A);
    assert!(g.wardrobe_page().is_some() && g.coins == 0, "the bill can't be paid");
    leave(&mut g, Pad::B);
    assert_eq!(g.outfit(), Outfit::default());
}

#[test]
fn the_looking_glass_sells_nothing() {
    let mut g = before_the_page(LODGE, 5000);
    for slot in (0..N_SLOTS).rev() {
        tap(&mut g, Pad::UP);
        for _ in 0..12 {
            tap(&mut g, Pad::RIGHT);
            let worn = g.wardrobe_page().unwrap().0[slot] as usize;
            assert!(g.owns(slot, worn), "{} in the glass", SLOTS[slot].1[worn].name);
        }
    }
    assert_eq!(g.coins, 5000);
}
