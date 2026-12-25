//! Lantern names, through the real buttons.
use lanternkin::{battle::*, data::*, engine::gfx::*, features::names, game::*, world::maps::*};

fn press(g: &mut Game, b: u16) {
    g.tick(b);
    g.tick(0);
    g.tick(0);
}

fn walk_in(g: Game) -> Game {
    let mut g = Game::new(6, Some(&g.to_save()));
    g.drawing = false;
    press(&mut g, Pad::A);
    for _ in 0..200 {
        g.tick(0);
    }
    assert!(g.idle(), "{}", g.debug());
    g
}

fn world(party: Vec<Kin>) -> Game {
    let mut g = Game::new(5, None);
    g.party = party;
    g.flags[F_START] = true;
    walk_in(g)
}

/// Somebody joins, and the talk is pressed through until the name screen opens.
fn befriend(g: &mut Game) {
    g.debug_event(Ev::Join(6, 5));
    for i in 0..200 {
        if g.naming_at().is_some() {
            return g.tick(0);
        }
        g.tick(if i % 2 == 0 { 0 } else { Pad::A });
    }
    panic!("no name screen: {}", g.debug());
}

/// Moves the cursor over the letters like a player would, then presses A. The sheet is whatever is showing.
fn paint(g: &mut Game, word: &str) {
    const ROWS: [&str; 6] = ["ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ'-.!", "abcdefghij", "klmnopqrst", "uvwxyz'-.!"];
    for ch in word.chars() {
        let (r, c) = if ch == ' ' {
            (3, 2)
        } else {
            let r = ROWS.iter().position(|r| r.contains(ch)).unwrap();
            (r % 3, ROWS[r].find(ch).unwrap())
        };
        // Leave the bottom row by going down onto the first, then across, then down.
        for _ in 0..8 {
            let n = g.naming_at().unwrap();
            if n.len() == 1 && ROWS.iter().step_by(3).any(|r| r.contains(&n)) {
                break;
            }
            press(g, Pad::DOWN);
        }
        for _ in 0..10 {
            let n = g.naming_at().unwrap();
            if ROWS.iter().step_by(3).any(|r| r.find(&n) == Some(c)) {
                break;
            }
            press(g, Pad::RIGHT);
        }
        for _ in 0..r {
            press(g, Pad::DOWN);
        }
        press(g, Pad::A);
    }
}

#[test]
fn a_new_friend_can_be_named_or_skipped_with_one_press() {
    for (skip, full) in [(Pad::A, false), (Pad::B, false), (Pad::START, true)] {
        let mut g = world(vec![Kin::new(0, 12); if full { 6 } else { 1 }]);
        befriend(&mut g);
        assert_eq!(g.naming_at().as_deref(), Some("Done"));
        press(&mut g, skip);
        assert!(g.idle(), "one press moves on: {}", g.debug());
        let k = if full { g.lodge.last() } else { g.party.last() }.unwrap();
        assert_eq!((k.sp as usize, k.nick, k.name()), (6, None, SPECIES[6].name));
    }
    let mut g = world(vec![Kin::new(0, 12); 6]);
    befriend(&mut g);
    paint(&mut g, "Miss Moo");
    press(&mut g, Pad::START);
    assert_eq!((g.lodge[0].name(), g.party[0].name()), ("Miss Moo", SPECIES[0].name));
    assert!(g.save_out.as_ref().unwrap().contains("called 1 0 Miss Moo\n"));
}

#[test]
fn a_name_is_changed_from_the_page_and_outlives_evolving_the_lodge_and_saving() {
    let mut g = world(vec![Kin::new(72, 30), Kin::new(6, 9)]);
    // Kin, the first one, Details, then up onto its name.
    for b in [Pad::START, Pad::A, Pad::A, Pad::A, Pad::UP, Pad::A] {
        press(&mut g, b);
    }
    assert_eq!(g.naming_at().as_deref(), Some("A"));
    paint(&mut g, "Ember");
    press(&mut g, Pad::START);
    assert_eq!(g.party[0].name(), "Ember");
    while !g.idle() {
        press(&mut g, Pad::B);
    }

    // Blazing up keeps the name and says what it has become.
    let to = SPECIES[72].alt[0].1;
    g.debug_event(Ev::Evolve(0, 0, to, true));
    for _ in 0..600 {
        g.tick(0);
    }
    assert_eq!((g.party[0].name(), g.party[0].species().name), ("Ember", SPECIES[to as usize].name));
    // In and out of the lodge.
    g.debug_event(Ev::Lodge);
    g.tick(0);
    for b in [Pad::A, Pad::B] {
        press(&mut g, b);
    }
    assert_eq!(g.lodge[0].name(), "Ember");
    let s = g.to_save();
    let mut h = walk_in(g);
    assert_eq!((h.lodge[0].name(), h.party[0].nick), ("Ember", None));
    assert_eq!(Game::new(1, Some(&s)).to_save(), s);
    h.debug_event(Ev::Lodge);
    h.tick(0);
    for b in [Pad::RIGHT, Pad::A, Pad::B] {
        press(&mut h, b);
    }

    // Rubbing it all out goes back to the species.
    for b in [Pad::START, Pad::A, Pad::DOWN, Pad::A, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::A] {
        press(&mut h, b);
    }
    for _ in 0..5 {
        press(&mut h, Pad::B);
    }
    assert!(h.naming_at().is_some());
    press(&mut h, Pad::B);
    assert_eq!((h.naming_at(), h.party[1].nick), (None, None));
}

#[test]
fn any_text_is_safe_to_keep_and_every_name_fits() {
    let mut r = Rng(3);
    let nasty = [
        "",
        "   ",
        "party 0,1",
        "a\nflags 111",
        "\0\0",
        "x\r\ny",
        "#@[]{}|\\`",
        "ÄÖ\u{1F525}",
        "W W W W W W W W W W",
        "%%%%%%%%%%%%%%%%%%%%",
        "called 0 0 x",
        "  Moo  ",
        "0",
    ];
    let mut all: Vec<String> = nasty.iter().map(|s| s.to_string()).collect();
    for _ in 0..400 {
        all.push((0..r.below(30)).map(|_| char::from_u32(r.below(256)).unwrap()).collect());
    }
    for (i, s) in all.iter().enumerate() {
        let Some(n) = names::clean(s) else { continue };
        assert!(
            n.len() <= names::MAX
                && text_w(n) <= names::MAX_W
                && n.chars().all(|c| has_glyph(c) && c != '\n')
                && n.trim() == n,
            "{n:?}"
        );
        assert_eq!(names::clean(n), Some(n));
        let mut g = Game::new(i as u64, None);
        g.party = vec![Kin::new(0, 9), Kin::new(1, 20)];
        g.lodge = vec![Kin::new(6, 9)];
        (g.flags[F_START], g.party[1].nick, g.lodge[0].nick) = (true, Some(n), Some(n));
        let s = g.to_save();
        let h = Game::new(1, Some(&s));
        assert!(h.has_save());
        assert_eq!((h.party[0].nick, h.party[1].nick, h.lodge[0].nick), (None, Some(n), Some(n)));
        assert_eq!(h.to_save(), s);
    }

    // A name is never wider than the species names the screens were laid out for.
    assert!(names::MAX_W <= SPECIES.iter().map(|s| text_w(s.name)).max().unwrap().max(84));
    // Lines about nobody, or with nothing on them, are skipped.
    let mut g = Game::new(1, None);
    g.party = vec![Kin::new(0, 9)];
    let s = g.to_save() + "called 0 7 Bob\ncalled 9 0 Bob\ncalled x\ncalled 0 0 \ncalled 1 0 Bob\n";
    assert!(g.load(&s) && g.party[0].nick.is_none());
}
