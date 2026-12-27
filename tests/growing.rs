//! Growing past level 50, where Tarnholm's story ends: the new cap, the moves that wait up there, and old saves.
mod common;

use common::{resume, shown, tap};
use lanternkin::{battle::*, data::*, engine::gfx::text_w, game::*, story::DELUXE, world::maps::*};

const TYPES: [Ty; 9] = [Ty::Plain, Ty::Moss, Ty::Ember, Ty::Tide, Ty::Gale, Ty::Stone, Ty::Spark, Ty::Gloom, Ty::Glow];

fn late_moves() -> Vec<u8> {
    (0..MOVES.len() as u8).filter(|id| is_late_move(*id)).collect()
}

#[test]
fn every_type_has_three_moves_that_wait_past_fifty() {
    for ty in TYPES {
        let late: Vec<&Move> = late_moves().iter().map(|id| &MOVES[*id as usize]).filter(|mv| mv.ty == ty).collect();
        assert_eq!(late.iter().map(|mv| mv.cost).collect::<Vec<_>>(), [2, 4, 6], "{ty:?}");
        // Better than what there was for the same Focus, but not by so much that a battle becomes a coin toss.
        for mv in late {
            let as_good = |old: &&Move| old.cost == mv.cost.min(5) && old.power > 0 && old.effect != Effect::Recoil;
            let old = MOVES[..105].iter().filter(as_good).map(|old| old.power).max().unwrap();
            assert!((old * 9 / 10..=old * 5 / 4).contains(&mv.power), "{} has {}, not about {old}", mv.name, mv.power);
        }
    }
}

#[test]
fn every_kin_learns_late_moves_of_its_own_types_and_none_before_fifty() {
    let mut learned = std::collections::HashSet::new();
    for kind in 0..SPECIES.len() {
        let species = &SPECIES[kind];
        let late: Vec<(u8, u8)> = learnset(kind).into_iter().filter(|lesson| is_late_move(lesson.1)).collect();
        assert_eq!(late.len(), if species.ty2.is_some() { 4 } else { 3 }, "{}", species.name);
        for (level, id) in late {
            assert!((51..=76).contains(&level), "{} learns {} at {level}", species.name, MOVES[id as usize].name);
            assert!(species.types().contains(&MOVES[id as usize].ty), "{}: {}", species.name, MOVES[id as usize].name);
            learned.insert(id);
        }
        for level in [50, 60, 70, 80] {
            let kin = Kin::new(kind as u16, level);
            assert_eq!(kin.moves.iter().any(|id| is_late_move(*id)), level > 50 && kin.level >= 60, "{}", kin.name());
            assert!(kin.moves.iter().any(|id| MOVES[*id as usize].cost == 0), "{} at {level}", kin.name());
        }
    }
    assert_eq!(learned.len(), late_moves().len(), "somebody learns each of them");
}

/// Wins battles against kin of its own level for as long as there is something to gain.
#[test]
fn a_kin_grows_from_fifty_to_eighty_and_no_further() {
    let mut dice = Rng(11);
    // As it stands in a save from when 50 was the most there was.
    let mut kin = Kin::new(3, 50);
    (kin.xp, kin.train) = (900, [20, 20, 10, 0]);
    let mut at = [0; 81];
    let mut battles = 0;
    while kin.level < 80 {
        battles += 1;
        assert!(battles < 400, "stuck at {} with {}", kin.level, kin.xp);
        let mut foe = Kin::new(67, kin.level);
        foe.hp = 1;
        kin.heal_full();
        let mut battle = Battle::new(&DELUXE, Foe::Keeper(0), vec![kin.clone()], vec![foe]);
        while battle.over.is_none() {
            battle.turn(Action::Move(0), &mut dice);
        }
        assert!(battle.mine[0].level <= kin.level + 1, "two levels at once at {}", kin.level);
        kin = battle.mine[0].clone();
        at[kin.level as usize] += 1;
        assert!(kin.points_left() == kin.level as i32 - 50);
    }
    assert!((60..200).contains(&battles), "{battles} battles");
    assert!(at[51..80].iter().all(|n| (1..=6).contains(n)), "{at:?}");
    // There is nothing left to gain, and enough points to train it fully.
    let mut battle = Battle::new(&DELUXE, Foe::Wild, vec![kin.clone()], vec![Kin::new(6, 5)]);
    while battle.over.is_none() {
        battle.turn(Action::Move(0), &mut dice);
    }
    assert_eq!((battle.mine[0].level, battle.mine[0].xp), (80, kin.xp));
    kin.train = [20; 4];
    assert_eq!(kin.points_left(), 0);
    // It comes back from a save as it was, late moves and all.
    kin.moves = Kin::new(kin.kind, 80).moves;
    kin.heal_full();
    let mut g = Game::new(1, None);
    g.party = vec![kin.clone(), Kin::new(1, 80)];
    g.flags[F_START] = true;
    let h = Game::new(2, Some(&g.to_save()));
    assert!(h.has_save());
    assert_eq!(h.party, g.party);
}

/// An old save says nothing about late moves, and nothing in it has changed its number.
#[test]
fn a_finished_team_from_an_old_save_is_the_same_team() {
    let old = include_str!("old_save.txt").replace("party 66,25,", "party 66,50,");
    assert!(old.contains("party 66,50,0,81,0,23.46.77.50,"));
    let g = resume(&old, 3, 60);
    assert_eq!((g.party[2].kind, g.party[2].level, g.party[2].hp), (66, 50, 81));
    let names: Vec<&str> = g.party[2].moves.iter().map(|id| MOVES[*id as usize].name).collect();
    assert_eq!(names, ["Pebble Toss", "Mudslide", "Crystal Lance", "Stonehide"]);
    assert!(g.party.iter().chain(&g.lodge).all(|kin| !kin.known().iter().any(|id| is_late_move(*id))));
    // A level that no save can have is brought back to the highest there is.
    let mad = old.replace("party 66,50,", "party 66,200,");
    assert_eq!(resume(&mad, 3, 60).party[2].level, MAX_LEVEL);
}

#[test]
fn the_feat_of_level_fifty_stays_done() {
    let mut g = Game::new(5, None);
    g.flags[F_START] = true;
    g.party = vec![Kin::new(3, 50)];
    let save = g.to_save();
    let paid = |save: &str| {
        let mut g = shown(save, 7, 60);
        let coins = g.coins;
        g.show_page("Feats");
        for _ in 0..40 {
            tap(&mut g, Pad::A);
            tap(&mut g, Pad::DOWN);
        }
        (g.coins - coins, g.to_save())
    };
    let (coins, save) = paid(&save);
    assert_eq!(coins, 600, "a kin of level 50 is enough");
    let grown = save.replace("party 3,50,", "party 3,64,");
    assert_ne!(grown, save);
    assert_eq!(paid(&grown).0, 0, "and it is paid for once");
}

/// The longest numbers there can be still fit where they are drawn.
#[test]
fn the_largest_numbers_fit() {
    let mut most = [0; 4];
    for kind in 0..SPECIES.len() {
        let mut kin = Kin::new(kind as u16, MAX_LEVEL);
        (kin.gift, kin.train) = ([15; 4], [20; 4]);
        most[0] = most[0].max(kin.max_hp());
        for stat in 0..3 {
            most[stat + 1] = most[stat + 1].max(kin.stat(stat) * 11 / 10);
        }
    }
    assert!(most.iter().all(|value| *value < 1000), "{most:?}");
    // The small plate of a pair has 40 to the right of the HP bar, and the kin page 80 for a stat and its flame.
    assert!(text_w("888/888") <= 44 && text_w("HP888/888") + 12 <= 80 && text_w("Attack888") + 12 <= 80);
}
