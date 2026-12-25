//! Captures every screen for visual review: gallery OUT_DIR. Each capture is one 640x480 PPM.
use lanternkin::{
    battle::arena::Arena, battle::*, data::*, engine::gfx::*, game::*, kin, world::maps::*, world::tiles,
};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

struct Out(String);
/// Finds 32px cells holding real detail that only ever changes on even pixels: leftover half-size art.
fn coarse(c: &Canvas) -> usize {
    let mut bad = 0;
    for cy in 0..15 {
        for cx in 0..20 {
            let (mut across, mut down, mut odd) = (0, 0, 0);
            for y in cy * 32 + 1..cy * 32 + 32 {
                for x in cx * 32 + 1..cx * 32 + 32 {
                    let p = c.px[(y * PW + x) as usize];
                    if p != c.px[(y * PW + x - 1) as usize] {
                        if x % 2 == 0 {
                            across += 1
                        } else {
                            odd += 1
                        }
                    }
                    if p != c.px[((y - 1) * PW + x) as usize] {
                        if y % 2 == 0 {
                            down += 1
                        } else {
                            odd += 1
                        }
                    }
                }
            }
            if across > 24 && down > 24 && odd == 0 {
                bad += 1;
            }
        }
    }
    bad
}

impl Out {
    fn s(&self, n: &str, c: &Canvas) {
        let k = coarse(c);
        if k > 0 {
            println!("COARSE {n}: {k} cells");
        }
        save_ppm(c, &format!("{}/{n}.ppm", self.0));
    }
}

fn load(m: usize, x: i32, y: i32, d: u8, flags: &[usize]) -> Game {
    let mut h = Game::new(9, None);
    tap(&mut h, Pad::A);
    run(&mut h, 0, 40);
    h.party = [(3, 18), (10, 8), (7, 14), (17, 20), (13, 16), (19, 11)].map(|(s, l)| Kin::new(s, l)).to_vec();
    h.party[1].hp = 9;
    h.party[2].hp = 0;
    h.party[4].status = Status::Scorch;
    h.lodge = vec![Kin::new(22, 9), Kin::new(18, 12)];
    h.bag = [4, 2, 0, 1, 6, 2, 1, 0, 1, 0, 0, 0, 0, 1];
    h.coins = 2640;
    h.mats = [9, 4, 6, 2];
    h.charms[1] = 1;
    h.charms[8] = 2;
    h.quests[0] = (1, 0);
    h.quests[2] = (1, 6);
    h.quests[4] = (2, 0);
    h.party[0].charm = 3;
    h.party[0].temper = 3;
    h.party[1].gild = true;
    h.party[0].train = [4, 0, 9, 1];
    for f in flags {
        h.flags[*f] = true;
    }
    for i in 0..N_COMMON {
        h.seen[i] = i != 16;
        h.friend[i] = i % 3 != 1;
    }
    let s = h
        .to_save()
        .lines()
        .map(|l| if l.starts_with("pos") { format!("pos {m} {x} {y} {d}") } else { l.into() })
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = Game::new(77, Some(&s));
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    g
}

fn main() {
    let o = Out(std::env::args().nth(1).expect("output directory"));
    std::fs::create_dir_all(&o.0).unwrap();
    // Optional second argument picks one part (0-4), so parts can run side by side.
    let part: Option<usize> = std::env::args().nth(2).and_then(|a| a.parse().ok());
    let on = |p: usize| part.is_none_or(|q| q == p);
    // Every map, tiled in screen-sized steps from walkable spots, unlit and lit.
    for (m, map) in MAPS.iter().enumerate() {
        if !on(m % 3) {
            continue;
        }
        for lit in [false, true] {
            if lit && map.lit_by == F_ALWAYS {
                continue;
            }
            let fl: Vec<usize> = if lit { (0..10).chain([F_START, map.lit_by]).collect() } else { vec![] };
            let (mut i, mut cy) = (0, 7);
            loop {
                let mut cx = 9;
                loop {
                    let spot = (0..map.w() * map.h())
                        .map(|i| (i % map.w(), i / map.w()))
                        .filter(|&(x, y)| !solid(map.tile(x, y)) && map.ent(x, y).is_none())
                        .min_by_key(|&(x, y)| (x - cx).pow(2) + (y - cy).pow(2))
                        .unwrap();
                    o.s(
                        &format!("map{m:02}{}{i}", if lit { "b" } else { "a" }),
                        &load(m, spot.0, spot.1, DOWN, &fl).cv,
                    );
                    i += 1;
                    cx += 18;
                    if cx - 9 >= map.w() - 2 {
                        break;
                    }
                }
                cy += 13;
                if cy - 7 >= map.h() - 2 {
                    break;
                }
            }
        }
    }
    if on(3) {
        menus(&o);
    }
    if on(4) {
        fights(&o);
    }
}

fn menus(o: &Out) {
    let g0 = || load(HMOSS, 6, 4, UP, &[F_START, F_BEACON]);
    let mut g = g0();
    tap(&mut g, Pad::START);
    o.s("ui00_main", &g.cv);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 10);
    o.s("ui01_party", &g.cv);
    tap(&mut g, Pad::A);
    o.s("ui02_act", &g.cv);
    {
        let mut g = g0();
        tap(&mut g, Pad::START);
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::DOWN);
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::DOWN);
        o.s("ui24_train", &g.cv);
    }
    {
        let mut g = g0();
        tap(&mut g, Pad::START);
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::DOWN);
        tap(&mut g, Pad::DOWN);
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::DOWN);
        o.s("ui25_charm", &g.cv);
    }
    tap(&mut g, Pad::A);
    o.s("ui03_info", &g.cv);
    for _ in 0..4 {
        tap(&mut g, Pad::DOWN);
    }
    o.s("ui26_trait", &g.cv);
    for _ in 0..4 {
        tap(&mut g, Pad::UP);
    }
    tap(&mut g, Pad::A);
    o.s("ui04_teach", &g.cv);
    for (k, n) in [
        (1, "ui05_bag"),
        (5, "ui06_journal"),
        (6, "ui27_map"),
        (8, "ui07_options"),
        (2, "ui20_craft"),
        (3, "ui28_lessons"),
        (4, "ui21_favours"),
    ] {
        let mut g = g0();
        tap(&mut g, Pad::START);
        for _ in 0..k {
            tap(&mut g, Pad::DOWN);
        }
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::DOWN);
        o.s(n, &g.cv);
        if k == 1 {
            tap(&mut g, Pad::UP);
            tap(&mut g, Pad::A);
            o.s("ui08_use", &g.cv);
        }
        if k == 2 {
            for _ in 0..9 {
                tap(&mut g, Pad::DOWN);
            }
            o.s("ui22_craftcharm", &g.cv);
        }
        if k == 5 {
            for _ in 0..9 {
                tap(&mut g, Pad::RIGHT);
            }
            o.s("ui23_page", &g.cv);
            let mut g = g0();
            tap(&mut g, Pad::START);
            for _ in 0..k {
                tap(&mut g, Pad::DOWN);
            }
            tap(&mut g, Pad::A);
            for _ in 0..16 {
                tap(&mut g, Pad::DOWN);
            }
            o.s("ui09_unknown", &g.cv);
        }
    }
    let mut g = load(HMOSS, 11, 4, UP, &[F_START]);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 80);
    o.s("ui10_talk", &g.cv);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 20);
    o.s("ui11_shop", &g.cv);
    let mut g = load(HMOSS, 5, 3, UP, &[F_START]);
    for i in 0..14 {
        tap(&mut g, Pad::A);
        run(&mut g, 0, 14);
        if i == 6 {
            o.s("ui12_host", &g.cv);
        }
    }
    o.s("ui13_lodge", &g.cv);
    let mut g = load(LODGE, 6, 4, UP, &[]);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    o.s("ui14_starter", &g.cv);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    o.s("ui15_ask", &g.cv);
    for e in [30, 118, 190] {
        let mut g = load(FERN, 10, 14, UP, &[F_START]);
        g.party[0] = Kin::new(10, 16);
        g.debug_event(Ev::Evolve(0, 0, 11, false));
        run(&mut g, 0, e);
        o.s(&format!("ui16_evolve{e:03}"), &g.cv);
    }
    for (i, n) in [120usize, 800, 1500].iter().enumerate() {
        let mut g = load(TALLOW, 7, 8, UP, &[F_START]);
        g.debug_event(Ev::Ending);
        run(&mut g, 0, *n + 40);
        o.s(&format!("ui17_end{i}"), &g.cv);
    }
    let mut g = load(MOSS, 13, 5, UP, &[F_START]);
    g.debug_event(Ev::Light(0, 0));
    run(&mut g, 0, 92);
    o.s("ui18_light", &g.cv);
    let mut g = Game::new(3, None);
    run(&mut g, 0, 50);
    o.s("ui19_title", &g.cv);
}

fn fights(o: &Out) {
    // Battles in every setting, at several moments
    let sets = [
        (Biome::Meadow, 3, 8),
        (Biome::Cave, 11, 19),
        (Biome::Shore, 5, 20),
        (Biome::Marsh, 17, 23),
        (Biome::Tower, 1, 24),
        (Biome::Snow, 100, 209),
        (Biome::Ash, 94, 251),
        (Biome::Flats, 88, 252),
        (Biome::Orchard, 52, 253),
        (Biome::Night, 85, 233),
        (Biome::Foundry, 58, 254),
        (Biome::Star, 49, 255),
        (Biome::Forest, 109, 130),
        (Biome::Fell, 67, 48),
    ];
    for (i, (bio, a, b)) in sets.into_iter().enumerate() {
        let mine = vec![Kin::new(a, 20), Kin::new(12, 9)];
        let mut ar = Arena::new(
            Battle::under(
                [
                    Weather::Clear,
                    Weather::Clear,
                    Weather::Rain,
                    Weather::Fog,
                    Weather::Clear,
                    Weather::Clear,
                    Weather::Sun,
                    Weather::Rain,
                    Weather::Sun,
                    Weather::Fog,
                    Weather::Clear,
                    Weather::Clear,
                    Weather::Fog,
                    Weather::Gale,
                ][i],
                if b == 24 { Foe::Boss } else { Foe::Wild },
                mine,
                vec![Kin::new(b, 18)],
            ),
            bio,
            false,
        );
        let (mut p, mut bag, mut r, mut s, mut c) = (
            Pad::default(),
            [3; N_ITEMS],
            Rng(5 + i as u64),
            lanternkin::engine::audio::Synth::new(),
            Canvas::new(),
        );
        let mut go = |ar: &mut Arena, b: u16, n: usize| {
            for k in 0..n {
                p.feed(if k < 2 { b } else { 0 });
                ar.tick(&p, &mut bag, &mut r, &mut s);
            }
        };
        while ar.screen().0 != 1 {
            go(&mut ar, 0, 1);
        }
        ar.draw(&mut c, &[3; N_ITEMS], 9);
        o.s(&format!("bt{i:02}a"), &c);
        go(&mut ar, Pad::A, 6);
        ar.draw(&mut c, &[3; N_ITEMS], 9);
        o.s(&format!("bt{i:02}b"), &c);
        go(&mut ar, Pad::A, 6);
        let mut n = 0;
        while !ar.debug().contains("wait 1 ") && n < 400 {
            go(&mut ar, 0, 1);
            n += 1;
            if ar.striking() {
                go(&mut ar, 0, 8);
                break;
            }
        }
        ar.draw(&mut c, &[3; N_ITEMS], 9);
        o.s(&format!("bt{i:02}c"), &c);
        if i == 0 {
            while ar.screen().0 != 1 {
                go(&mut ar, 0, 1);
            }
            for _ in 0..2 {
                go(&mut ar, Pad::RIGHT, 5);
            }
            go(&mut ar, Pad::A, 6);
            for _ in 0..4 {
                go(&mut ar, Pad::DOWN, 5);
            }
            ar.draw(&mut c, &[3; N_ITEMS], 9);
            o.s("bt5_bag", &c);
            go(&mut ar, Pad::A, 100);
            ar.draw(&mut c, &[3; N_ITEMS], 9);
            o.s("bt6_lantern", &c);
        }
    }

    // Contact sheets at true size
    let mut c = Canvas::new();
    for pg in 0..43 {
        c.clear(0x7fae8a);
        for i in 0..6 {
            let k = pg * 6 + i;
            if k < SPECIES.len() {
                c.blit(&kin::art::render(k, 100), (i % 3) as i32 * 106 + 2, (i / 3) as i32 * 118 + 8, false);
            }
        }
        o.s(&format!("kin{pg:02}"), &c);
    }
    c.clear(0x72b26c);
    for (i, l) in [
        look::HERO,
        look::ELDER,
        look::MOSS,
        look::MINER,
        look::SAILOR,
        look::ROSE,
        look::INDIGO,
        look::KEEPER,
    ]
    .into_iter()
    .enumerate()
    {
        let f = tiles::person(l, i == 0);
        for d in 0..3 {
            for s in 0..3 {
                c.blit(&f[d][s], (i % 2) as i32 * 160 + (d * 3 + s) as i32 * 17 - 2, (i / 2) as i32 * 28 + 4, false);
            }
        }
    }
    for i in 0..26 {
        c.blit(&kin::art::render(i, 24), (i as i32 % 13) * 24 + 2, 122 + (i as i32 / 13) * 28, false);
    }
    c.text(8, 184, "ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789", CREAM);
    c.text(8, 200, "abcdefghijklmnopqrstuvwxyz .,!?'\":;-+=/()%&*><^_~$", AMBER);
    c.text(8, 216, "The quick brown fox jumps over the lazy dog.", CREAM);
    o.s("sheet_people", &c);
}
