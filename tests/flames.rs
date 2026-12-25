//! Reading a kin's flame: by the lantern folder first, by the player later, and never changing a thing.
use lanternkin::{battle::*, data::*, engine::gfx::*, features::flame, game::*, world::maps::*};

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

fn at(m: usize, x: i32, y: i32, flags: &[usize], party: Vec<Kin>) -> Game {
    let mut g = Game::new(5, None);
    g.party = party;
    for f in flags.iter().chain(&[F_START]) {
        g.flags[*f] = true;
    }
    load(&g.to_save().replace("pos 0 6 9 1", &format!("pos {m} {x} {y} 1")))
}

fn two() -> Vec<Kin> {
    let mut r = Rng(12);
    vec![Kin::wild(3, 20, &mut r), Kin::wild(200, 9, &mut r)]
}

#[test]
fn the_lantern_folder_reads_for_anyone_who_has_a_kin() {
    let (x, y) = MAPS[COTTAGE].find('2').unwrap();
    let mut g = at(COTTAGE, x - 1, y, &[], two());
    let before = g.party.clone();
    g.tick(Pad::RIGHT);
    for _ in 0..30 {
        g.tick(0);
    }

    // Pressing A through everything takes the reading and comes out the other side.
    for i in 0..6000 {
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
        if i % 2 == 1 && g.party[0].read && g.idle() {
            break;
        }
    }
    assert!(g.idle() && g.party[0].read && !g.party[1].read && g.flags[flame::F_TOLD], "{}", g.debug());
    assert_eq!(g.party[0], Kin { read: true, ..before[0].clone() });
    assert!(g.save_out.as_ref().unwrap().contains("flames 10 -\n"));
    // Nobody to read: she just talks.
    let mut g = Game::new(5, None);
    g.flags[F_START] = false;
    let mut g = load(&g.to_save().replace("pos 0 6 9 1", &format!("pos {COTTAGE} {} {y} 1", x - 1)));
    g.tick(Pad::RIGHT);
    for i in 0..2000 {
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
        if i > 50 && i % 2 == 1 && g.idle() {
            break;
        }
    }
    assert!(!g.flags[flame::F_TOLD]);
}

#[test]
fn players_read_for_themselves_once_the_kiln_light_burns() {
    // Kin, first, Details, and up past the name and the skills to the temper.
    const TEMPER: [u16; 8] = [Pad::START, Pad::A, Pad::A, Pad::A, Pad::UP, Pad::UP, Pad::UP, Pad::A];
    let mut g = at(WICK, 6, 9, &[F_BEACON], two());
    for b in TEMPER {
        press(&mut g, b);
    }
    assert!(!g.party[0].read);
    let mut g = at(WICK, 6, 9, &[F_BEACON, F_BEACON + 1], two());
    for b in TEMPER {
        press(&mut g, b);
    }
    assert!(g.party[0].read && !g.party[1].read);
    // It stays read through saving, the lodge and blazing up.
    let mut h = load(g.save_out.as_ref().unwrap());
    assert!(h.party[0].read && !h.party[1].read);
    h.debug_event(Ev::Lodge);
    h.tick(0);
    for b in [Pad::A, Pad::B] {
        press(&mut h, b);
    }
    let s = h.to_save();
    assert!(s.contains("flames 0 1\n") && Game::new(1, Some(&s)).to_save() == s);
}

#[test]
fn a_new_friend_can_be_read_while_it_is_named() {
    for able in [false, true] {
        let mut g =
            at(WICK, 6, 9, if able { &[F_BEACON, F_BEACON + 1] } else { &[F_BEACON] }, vec![two()[0].clone(); 6]);
        g.debug_event(Ev::Join(6, 5));
        for i in 0..200 {
            if g.naming_at().is_some() {
                break;
            }
            g.tick(if i % 2 == 0 { 0 } else { Pad::A });
        }
        g.tick(0);
        press(&mut g, Pad::LEFT);
        assert_eq!(g.naming_at().unwrap(), if able { "Its flame" } else { "Rub out" });
        press(&mut g, Pad::A);
        assert_eq!(g.lodge[0].read, able);
        // Out of the reading, then back to the name with nothing lost, and on.
        if able {
            press(&mut g, Pad::A);
            press(&mut g, Pad::A);
        }
        assert!(g.naming_at().is_some());
        press(&mut g, Pad::START);
        assert!(g.idle());
    }
}

#[test]
fn older_saves_read_true_and_nonsense_is_harmless() {
    let mut g = Game::new(5, None);
    g.party = two();
    g.lodge = vec![Kin::new(6, 5)];
    (g.party[1].gift, g.flags[F_START]) = ([0, 15, 8, 9], true);
    let old: String = g.to_save().lines().filter(|l| !l.starts_with("flames")).map(|l| format!("{l}\n")).collect();
    let h = Game::new(1, Some(&old));
    assert_eq!((h.party[1].gift, h.party[1].read), ([0, 15, 8, 9], false));
    assert_eq!(h.party[1].gift.map(flame::grade), [0, 3, 1, 2]);
    assert!(flame::verdict(&h.party[1]).1.contains("Attack"));
    for bad in ["flames", "flames ", "flames 11111111 1111", "flames - 1", "flames x y z"] {
        assert!(Game::new(1, Some(&format!("{old}{bad}\n"))).has_save(), "{bad}");
    }

    // From before gifts were saved at all: an ordinary kin burns steadily.
    let k = Kin::new(3, 20);
    assert_eq!(k.gift.map(flame::grade), [1; 4]);
    assert!(flame::ABLE.chars().all(has_glyph));
}

/// What a flame is worth: noticeable, never decisive.
#[test]
fn gifts_make_a_modest_difference() {
    for lvl in [10u8, 30, 50] {
        for i in 0..4 {
            let all = |g: u8| {
                (0..SPECIES.len())
                    .map(|s| {
                        let mut k = Kin::new(s as _, lvl);
                        k.gift = [g; 4];
                        if i == 0 {
                            k.max_hp()
                        } else {
                            k.stat(i - 1)
                        }
                    })
                    .sum::<i32>() as f32
                    / SPECIES.len() as f32
            };
            let (low, mid, high) = (all(0), all(7), all(15));
            eprintln!(
                "level {lvl} {:<6} {low:.1} / {mid:.1} / {high:.1}: best is {:.1}% over worst",
                ["HP", "Attack", "Guard", "Speed"][i],
                (high / low - 1.0) * 100.0
            );
            assert!((1.03..1.16).contains(&(high / low)));
        }
    }
}
