//! Draws what growing past level 50 looks like, with the largest numbers there are, into shots/gr_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, press, run, shown, tap};
use lanternkin::{battle::*, data::*, engine::gfx::save_ppm, flags::pairs::TANDEM, game::*, world::maps::*};

/// Lets the words go by until there is something to choose.
fn wait_for_orders(g: &mut Game) {
    while g.arena().is_some_and(|a| a.screen().0 == 0) || g.arena().is_none() {
        run(g, Pad::A, 1);
        run(g, 0, 7);
    }
    run(g, 0, 10);
}

/// Somewhere quiet with this party, as good as it gets.
fn with(party: &[(u16, u8, &[u8])], map: usize, x: i32, y: i32) -> Game {
    let mut g = Game::new(9, None);
    for &(kind, level, moves) in party {
        let mut kin = Kin::new(kind, level);
        (kin.gift, kin.train, kin.charm) = ([15; 4], [20, 20, 20, level - 60], WHETSTONE);
        if !moves.is_empty() {
            kin.moves = moves.to_vec();
        }
        kin.hp = kin.max_hp();
        g.party.push(kin);
    }
    (F_START..F_BEACON + 3).for_each(|flag| g.flags[flag] = true);
    shown(&moved(&g.to_save(), map, x, y, UP), 7, 60)
}

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/gr_{name}.ppm"));
    let six = [(158, 80), (3, 79), (100, 80), (91, 76), (198, 80), (66, 71)].map(|(kind, l)| (kind, l, &[][..]));

    // Through the menu to the party, the strongest kin's page, everything it knows, and its training.
    let mut g = with(&six, SHORE, 5, 8);
    tap(&mut g, Pad::START);
    tap(&mut g, Pad::A);
    shot(&g, "party");
    tap(&mut g, Pad::A);
    shot(&g, "actions");
    tap(&mut g, Pad::A);
    shot(&g, "page");
    tap(&mut g, Pad::A);
    for _ in 0..40 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "known");
    for _ in 0..2 {
        tap(&mut g, Pad::B);
    }
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::DOWN);
    tap(&mut g, Pad::A);
    shot(&g, "training");

    // The greatest move of each type, being chosen and landing.
    for (n, id) in (0..MOVES.len() as u8).filter(|id| is_late_move(*id) && MOVES[*id as usize].cost == 6).enumerate() {
        let ty = MOVES[id as usize].ty;
        let who = (0..N_COMMON).filter(|kind| SPECIES[*kind].evo.is_none() && SPECIES[*kind].ty == ty).nth(1).unwrap();
        let others = [id - 2, id - 1, id, MOVES.iter().position(|mv| mv.name == "Nudge").unwrap() as u8];
        let mut g = with(&[(who as u16, 80, &others)], SHORE, 5, 8);
        g.debug_event(Event::Fight(Foe::Keeper(20), vec![Kin::new(65, 80), Kin::new(82, 80)]));
        wait_for_orders(&mut g);
        while !g.arena().unwrap().battle.affordable(0, 2) {
            for button in [Pad::RIGHT, Pad::A, Pad::A] {
                press(&mut g, button);
            }
            wait_for_orders(&mut g);
            press(&mut g, Pad::LEFT);
        }
        press(&mut g, Pad::A);
        press(&mut g, Pad::DOWN);
        run(&mut g, 0, 4);
        shot(&g, &format!("move{n}"));
        press(&mut g, Pad::A);
        while !g.arena().unwrap().striking() {
            run(&mut g, 0, 1);
        }
        run(&mut g, 0, 9);
        shot(&g, &format!("strike{n}"));
    }

    // Two against two, where there is the least room.
    let mut g = with(&six[..2], SALT, 11, 8);
    g.duel(TANDEM);
    wait_for_orders(&mut g);
    shot(&g, "pair");
}
