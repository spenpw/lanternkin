//! Gatherings: they follow from the save, stay within reach, and do what the villagers say.
use lanternkin::{battle::*, data::*, engine::gfx::*, features::village::DAY, game::*, world::maps::*};

fn go(g: &mut Game) {
    g.drawing = false;
    g.tick(Pad::A);
    for _ in 0..200 {
        g.tick(0);
    }
    assert!(g.idle(), "{}", g.debug());
}

/// Somewhere to walk to and fro, with nothing wild about.
fn game(seed: u64, day: i32, been: &[usize]) -> Game {
    let mut g = Game::new(seed, None);
    g.party = vec![Kin::new(3, 50)];
    g.flags[F_START] = true;
    for m in been {
        g.been[*m] = true;
    }
    g.village.pass(day * DAY);
    let mut g = Game::new(seed + 1, Some(&g.to_save()));
    go(&mut g);
    g
}

#[test]
fn loading_never_rolls_again_and_everyone_gets_their_own() {
    let mut seen = std::collections::HashSet::new();
    for seed in 1..40 {
        let a = game(seed, 5, &[FERN, MOSS, DOWNS, WHISPER]);
        let at = a.gathered().expect("the first days of a round have one");
        assert!([FERN, DOWNS, WHISPER].contains(&at.0) && MAPS[at.0].wild.iter().any(|w| w.0 as usize == at.1));
        seen.insert(at);
        // Another try from the same save, with another seed for everything else.
        assert_eq!(game(seed, 5, &[FERN, MOSS, DOWNS, WHISPER]).gathered(), Some(at));
        let mut b = Game::new(999, Some(&a.to_save()));
        assert_eq!(b.to_save(), a.to_save());
        go(&mut b);
        assert_eq!(b.gathered(), Some(at));
        // Seeing more of the world doesn't move it either.
        b.been.fill(true);
        b.village.pass(DAY * 2);
        go(&mut {
            let mut c = Game::new(5, Some(&b.to_save()));
            go(&mut c);
            assert_eq!(c.gathered(), Some(at));
            c.village.pass(DAY);
            assert_eq!(c.gathered(), None);
            Game::new(5, Some(&c.to_save()))
        });
    }
    assert!(seen.len() > 12, "{seen:?}");
}

#[test]
fn only_places_already_visited_and_never_twice_running() {
    assert_eq!(game(3, 0, &[]).gathered(), None);
    assert_eq!(game(3, 0, &[CAVE, GROTTO, VAULT, MOSS]).gathered(), None);
    let mut g = game(8, 0, &[]);
    let mut last = None;
    for round in 0..60 {
        for m in 0..MAPS.len() {
            g.been[m] = m == WICK || m % 60 <= round && !MAPS[m].wild.is_empty();
        }
        let mut h = Game::new(round as u64, Some(&g.to_save()));
        go(&mut h);
        if let Some((m, sp)) = h.gathered() {
            assert!(h.been[m] && !MAPS[m].dark && MAPS[m].wild.iter().any(|w| w.0 as usize == sp));
            if h.been
                .iter()
                .zip(MAPS.iter())
                .filter(|(b, m)| **b && !m.wild.is_empty() && !m.dark && m.biome != Biome::Deep)
                .count()
                > 1
            {
                assert_ne!(Some(m), last);
            }
            last = Some(m);
            let s = h.gossip().unwrap();
            assert!(
                s.contains(SPECIES[sp].name)
                    && s.contains(MAPS[m].name)
                    && s.chars().all(has_glyph)
                    && wrap(&s, 292).len() <= 3,
                "{s}"
            );
        }
        h.village.pass(5 * DAY);
        g = h;
    }
}

#[test]
fn there_are_more_of_them_there_and_more_of_those_are_gilded() {
    let mut g = game(4, 0, &[FERN]);
    let (m, sp) = g.gathered().unwrap();
    assert_eq!(m, FERN);
    let s = g.to_save().replace(
        "pos 0 6 9 1",
        &format!("pos {FERN} {} {} 1", MAPS[FERN].find('4').unwrap().0 + 1, MAPS[FERN].find('4').unwrap().1),
    );
    g = Game::new(70, Some(&s));
    go(&mut g);
    assert_eq!(g.map, FERN);
    let (mut them, mut gold) = (0, 0);
    let mut r = Rng(5);
    let n = 8000;
    for _ in 0..n {
        let k = g.debug_flock(Kin::wild(MAPS[FERN].wild[0].0, 4, &mut r));
        assert_eq!(k.level, 4);
        if k.kind as usize == sp {
            them += 1;
            gold += k.gild as i32;
            if k.gild {
                assert!(k.gift.iter().all(|g| *g >= 10));
            }
        }
    }
    assert!((n * 55 / 100..n * 85 / 100).contains(&them), "{them}");
    assert!((them / 60..them / 20).contains(&gold), "{gold} of {them}");
    // Anywhere else, and once it is over, the grass is as it always was.
    g.village.pass(3 * DAY);
    for _ in 0..500 {
        let k = Kin::wild(8, 4, &mut r);
        assert_eq!(g.debug_flock(k.clone()), k);
    }
}

#[test]
fn nonsense_in_a_save_is_harmless() {
    let g = game(4, 0, &[FERN]);
    for bad in [
        "gather",
        "gather x",
        "gather 1 999 3",
        "gather 1 2 9999",
        "gather 1 0 6",
        "gather -4 -1 -1",
        "gather 1 4 19",
    ] {
        let s: String = g
            .to_save()
            .lines()
            .map(|l| if l.starts_with("gather") { format!("{bad}\n") } else { format!("{l}\n") })
            .collect();
        let mut h = Game::new(1, Some(&s));
        assert!(h.has_save(), "{bad}");
        go(&mut h);
        if let Some((m, _)) = h.gathered() {
            assert!(!MAPS[m].dark);
        }
    }
}
