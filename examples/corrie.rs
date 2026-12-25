//! Every scene with Corrie, page by page: corrie OUT_DIR [first kin]. Then .tools/png.py for a sheet.
use lanternkin::{battle::*, engine::gfx::*, game::*, world::maps::*};

/// Map, where the player stands, the button that sets it off, and the flags so far.
type Scene = (&'static str, usize, (i32, i32), u16, &'static [usize]);
const FAR: &[usize] = &[2, 5, 8, 20, 24, 26, 81, 82, 83, 84, 190, 191, 192, 193, 194, 226, 227, 228];
const SCENES: &[Scene] = &[
    ("1", FERN, (10, 22), Pad::UP, &[]),
    ("1b", LODGE, (6, 7), Pad::UP, &[190]),
    ("2", MOSS, (13, 5), Pad::DOWN, &[2, 81, 190]),
    ("3", KILN, (13, 5), Pad::UP, &[2, 81, 190, 191]),
    ("letter", LOW, (12, 14), Pad::UP, &[2, 5, 8, 81, 82, 83, 84]),
    ("4", SALT, (12, 12), Pad::DOWN, &[2, 5, 8, 81, 82, 83, 190, 191, 192, 226]),
    ("5", FLATS, (6, 11), Pad::RIGHT, &[2, 5, 8, 81, 82, 83, 84, 190, 191, 192, 193, 226]),
    ("6", STAR, (27, 12), Pad::RIGHT, FAR),
    (
        "7",
        TALLOW,
        (6, 4),
        Pad::UP,
        &[2, 5, 8, 20, 24, 26, 81, 82, 83, 84, 190, 191, 192, 193, 194, 195, 226, 227, 228, 232],
    ),
];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let first: u16 = a.get(2).map_or(0, |f| f.parse().unwrap());
    std::fs::create_dir_all(&a[1]).unwrap();
    for (name, map, (x, y), b, flags) in SCENES {
        let mut h = Game::new(9, None);
        // A strong kin and a small one win, without Corrie's levels rising to match.
        h.party = if flags.is_empty() {
            vec![Kin::new(first, 5)]
        } else {
            vec![Kin::new(lanternkin::story::grown(first, 50), 50), Kin::new(6, 5)]
        };
        if !flags.is_empty() {
            let k = &mut h.party[0];
            (k.train, k.gift, k.charm) = ([10, 20, 0, 20], [15; 4], 1);
            k.moves = vec![0, 95];
            k.hp = k.max_hp();
        }
        // The last two bouts take a whole strong gang.
        if flags.len() > 16 {
            let k = h.party[0].clone();
            h.party = vec![k; 6];
        }
        h.friend[first as usize] = true;
        h.flags[F_START] = true;
        for f in *flags {
            h.flags[*f] = true;
        }
        let met = if flags.contains(&190) { "corrie 1\n" } else { "" };
        let s = h
            .to_save()
            .lines()
            .map(|l| {
                if l.starts_with("pos") {
                    format!(
                        "pos {map} {x} {y} {}\nfirst {first}\n{met}",
                        if *b == Pad::UP {
                            0
                        } else if *b == Pad::DOWN {
                            1
                        } else {
                            3
                        }
                    )
                } else {
                    l.into()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut g = Game::new(7, Some(&s));
        for _ in 0..5 {
            g.tick(0)
        }
        g.tick(Pad::A);
        for _ in 0..180 {
            g.tick(0)
        }
        let mut n = 0;
        let mut shot = |g: &Game| {
            save_ppm(&g.canvas, &format!("{}/{name}_{n:02}.ppm", a[1]));
            n += 1;
        };
        if *name == "1b" {
            shot(&g);
            (g.x, g.y, g.dir) = (7, 2, RIGHT);
            g.tick(0);
            g.tick(Pad::A);
        }
        for _ in 0..90 {
            let d = g.debug();
            if !d.contains("events 0") || d.contains("dialog true") {
                break;
            }
            g.tick(*b);
        }
        // Read on, with a picture of every page, of the run, and of the battle.
        let (mut quiet, mut was) = (0, String::new());
        for t in 0..60_000 {
            if g.in_battle() {
                if t % 400 == 399 && quiet < 2 {
                    shot(&g);
                    quiet += 1;
                }
                let c = g.arena().unwrap().screen();
                g.tick(if t % 2 == 1 {
                    0
                } else if c.0 == 3 && !g.arena().unwrap().battle.mine[c.1].alive() {
                    Pad::DOWN
                } else if c.0 > 3 {
                    Pad::B
                } else {
                    Pad::A
                });
                continue;
            }
            if g.idle() {
                break;
            }
            let d = g.debug();
            g.tick(0);
            if d.contains("dialog true") && t % 260 == 259 {
                shot(&g);
                g.tick(Pad::A);
            } else if d.contains("dialog false") && t % 30 == 0 && d != was {
                shot(&g);
                was = d;
            }
        }
        for _ in 0..30 {
            g.tick(0);
        }
        shot(&g);
        eprintln!("{name}: {n} pictures, {}", g.debug());
    }
}
