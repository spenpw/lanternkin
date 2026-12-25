//! The small joys on screen: joys OUT_DIR. Names, rivals, gatherings, the gold leaf and flames.
use lanternkin::{battle::*, engine::gfx::*, game::*, world::maps::*};

fn tap(g: &mut Game, b: u16) {
    g.tick(b);
    g.tick(b);
    for _ in 0..4 {
        g.tick(0);
    }
}

fn taps(g: &mut Game, b: &[u16]) {
    for b in b {
        tap(g, *b);
    }
}

fn start(m: usize, x: i32, y: i32, flags: &[usize], more: &str, f: impl Fn(&mut Game)) -> Game {
    let mut h = Game::new(9, None);
    h.party = [(5u8, 18), (10, 8), (7, 14), (17, 20), (13, 16), (19, 11)]
        .map(|(s, l)| Kin::wild(s as _, l, &mut Rng(s as u64 * 977 + 5)))
        .to_vec();
    h.lodge = vec![Kin::new(22, 9), Kin::new(18, 12)];
    h.flags[F_START] = true;
    for f in flags {
        h.flags[*f] = true;
    }
    f(&mut h);
    let s = h
        .to_save()
        .lines()
        .filter(|l| more.is_empty() || l.split(' ').next() != more.split(' ').next())
        .map(|l| if l.starts_with("pos") { format!("pos {m} {x} {y} 0") } else { l.into() })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
        + more;
    let mut g = Game::new(77, Some(&s));
    assert!(g.has_save());
    tap(&mut g, Pad::A);
    for _ in 0..200 {
        g.tick(0);
    }
    g
}

fn main() {
    let dir = std::env::args().nth(1).expect("output directory");
    std::fs::create_dir_all(&dir).unwrap();
    let out = |n: &str, g: &Game| save_ppm(&g.cv, &format!("{dir}/{n}.ppm"));
    let on = |s: &str| std::env::args().nth(2).is_none_or(|a| a == s);
    if on("names") {
        names(&out);
    }
    if on("rivals") {
        rivals(&out);
    }
    if on("gather") {
        gather(&out);
    }
    if on("leaf") {
        leaf(&out);
    }
    if on("flame") {
        flame(&out);
    }
}

fn names(out: &dyn Fn(&str, &Game)) {
    let wide = |g: &mut Game| {
        g.party[1].nick = lanternkin::features::names::clean("Miss Ember");
        g.party[2].nick = lanternkin::features::names::clean("WWWWWWWWWWWWWWWWW");
        g.lodge[0].nick = g.party[2].nick;
    };
    let mut g = start(HMOSS, 6, 4, &[F_BEACON], "", |_| ());
    g.party.pop();
    g.debug_event(Ev::Join(9, 5));
    for i in 0..200 {
        if g.naming_at().is_some() {
            break;
        }
        g.tick(if i % 2 == 0 { 0 } else { Pad::A });
    }
    for _ in 0..12 {
        g.tick(0);
    }
    out("name0", &g);
    let mut g = start(HMOSS, 6, 4, &[F_BEACON], "", wide);
    taps(&mut g, &[Pad::START, Pad::A]);
    out("name1", &g);
    taps(&mut g, &[Pad::DOWN, Pad::A]);
    out("name2", &g);
    taps(&mut g, &[Pad::A]);
    out("name3", &g);
    taps(&mut g, &[Pad::UP]);
    out("name4", &g);
    taps(&mut g, &[Pad::A, Pad::DOWN]);
    out("name5", &g);
    taps(&mut g, &[Pad::B; 14]);
    taps(&mut g, &[Pad::B; 4]);
    g.debug_event(Ev::Lodge);
    taps(&mut g, &[0, Pad::RIGHT]);
    out("name6", &g);
    let mut g = start(FERN, 6, 4, &[F_BEACON], "", |g| {
        wide(g);
        g.party.swap(0, 2);
    });
    let foe = Kin::new(6, 4);
    g.debug_event(Ev::Fight(Foe::Wild, vec![foe]));
    for i in 0..600 {
        if g.arena().is_some_and(|a| a.screen().0 == 1) {
            break;
        }
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
    }
    for _ in 0..30 {
        g.tick(0);
    }
    out("name7", &g);
}

const ALL: [usize; 4] = [F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END];
fn wait(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.tick(0);
    }
}

fn rivals(out: &dyn Fn(&str, &Game)) {
    let past = |g: &mut Game| {
        for k in 0..34 {
            g.flags[k] = true;
            g.embers.beaten(k, 0);
        }
        g.been.fill(true);
        g.village.pass(9000);
    };
    let (x, y) = MAPS[FERN].find('4').unwrap();
    let mut g = start(FERN, x + 1, y, &ALL, "", past);
    out("rival0", &g);
    for b in [Pad::LEFT, Pad::A] {
        tap(&mut g, b);
    }
    wait(&mut g, 300);
    out("rival1", &g);
    for _ in 0..3 {
        tap(&mut g, Pad::A);
        wait(&mut g, 300);
    }
    out("rival2", &g);
    let mut g = start(MOSS, 20, 7, &ALL, "", past);
    taps(&mut g, &[Pad::START, Pad::UP, Pad::UP, Pad::UP, Pad::UP, Pad::A, Pad::DOWN]);
    wait(&mut g, 10);
    out("rival3", &g);
}

fn gather(out: &dyn Fn(&str, &Game)) {
    for (i, (m, sp)) in [(FERN, 53), (DOWNS, 158), (RIME, 206), (NIGHT, 84)].into_iter().enumerate() {
        let (x, y) = {
            let r = &MAPS[m];
            (0..r.w() * r.h())
                .map(|i| (i % r.w(), i / r.w()))
                .filter(|&(x, y)| !solid(r.tile(x, y)) && !wild_tile(r.tile(x, y)) && r.ent(x, y).is_none())
                .max_by_key(|&(x, y)| {
                    (-5..=5)
                        .flat_map(|b| (-7..=7).map(move |a| (a, b)))
                        .filter(|(a, b)| wild_tile(r.tile(x + a, y + b)))
                        .count()
                })
                .unwrap()
        };
        let mut g = start(m, x, y, &ALL, &format!("gather 1 {m} {sp}\n"), |g| g.been.fill(true));
        out(&format!("gather{i}"), &g);
        if i == 0 {
            wait(&mut g, 70);
            taps(&mut g, &[Pad::START, Pad::UP, Pad::UP, Pad::UP, Pad::UP, Pad::A]);
            out("gather4", &g);
            taps(&mut g, &[Pad::DOWN]);
            wait(&mut g, 10);
            out("gather5", &g);
        }
    }
}

fn leaf(out: &dyn Fn(&str, &Game)) {
    for (i, n) in [(0, 60), (1, 256)] {
        let mut g = start(WICK, 6, 9, &ALL, "", |g| {
            for j in 0..n {
                (g.friend[j], g.seen[j]) = (true, true);
            }
            if i == 0 {
                g.leaf[0] = true;
            }
        });
        taps(&mut g, &[Pad::START]);
        if i == 0 {
            out("leaf0", &g);
        }
        taps(&mut g, &[Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::DOWN, Pad::A]);
        if i == 0 {
            out("leaf1", &g);
        }
        taps(&mut g, &[Pad::A]);
        out(if i == 0 { "leaf2" } else { "leaf3" }, &g);
        if i == 0 {
            continue;
        }
        taps(&mut g, &[Pad::UP, Pad::A]);
        wait(&mut g, 200);
        out("leaf4", &g);
        for _ in 0..12 {
            tap(&mut g, Pad::A);
            wait(&mut g, 60);
        }
        taps(&mut g, &[Pad::B, Pad::B, Pad::B, Pad::START, Pad::A, Pad::A, Pad::UP, Pad::UP]);
        out("leaf5", &g);
        taps(&mut g, &[Pad::A, Pad::A, Pad::A]);
        out("leaf6", &g);
    }
}

fn flame(out: &dyn Fn(&str, &Game)) {
    let (x, y) = MAPS[COTTAGE].find('2').unwrap();
    let mut g = start(COTTAGE, x - 1, y, &[], "", |g| {
        g.party[0].gift = [2, 7, 11, 15];
        g.party[1].gift = [1, 0, 3, 2];
        g.party[1].nick = lanternkin::features::names::clean("Miss Ember");
    });
    tap(&mut g, Pad::RIGHT);
    tap(&mut g, Pad::A);
    for i in 0..5000 {
        if g.debug().starts_with("menus 1") {
            break;
        }
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
    }
    wait(&mut g, 3);
    out("flame0", &g);
    tap(&mut g, Pad::A);
    wait(&mut g, 70);
    out("flame1", &g);
    wait(&mut g, 130);
    out("flame2", &g);
    taps(&mut g, &[Pad::A, Pad::START, Pad::A, Pad::A, Pad::A]);
    out("flame3", &g);
    taps(&mut g, &[Pad::UP, Pad::UP, Pad::UP]);
    out("flame4", &g);
    let mut g = start(HMOSS, 6, 4, &[F_BEACON, F_BEACON + 1], "", |g| {
        g.party[1].gift = [1, 0, 3, 2];
        g.party[0].gift = [9; 4];
    });
    taps(&mut g, &[Pad::START, Pad::A, Pad::DOWN, Pad::A, Pad::A, Pad::UP, Pad::UP, Pad::UP, Pad::A]);
    wait(&mut g, 200);
    out("flame5", &g);
    taps(&mut g, &[Pad::A, Pad::B, Pad::B, Pad::B]);
    g.party.pop();
    g.debug_event(Ev::Join(9, 5));
    for i in 0..200 {
        if g.naming_at().is_some() {
            break;
        }
        g.tick(if i % 2 == 0 { 0 } else { Pad::A });
    }
    taps(&mut g, &[0, Pad::LEFT]);
    out("flame6", &g);
}
