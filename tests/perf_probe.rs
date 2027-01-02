//! Temporary: how long a tick with drawing takes in the real world, walking vs standing.
use lanternkin::engine::audio::{Synth, Tune};
use lanternkin::engine::pad::Pad;
use lanternkin::game::Game;
use lanternkin::kin::Kin;
use lanternkin::world::maps::{FERN, MAPS, MOSS, WICK};
use std::time::Instant;

/// Start a game and get out of the title screen and the intro, into a quiet world.
/// `Game::new` opens on the title; ticks before that measure the title screen, not the world.
fn start_world() -> Game {
    let mut g = Game::new(3, None);
    for i in 0..600 {
        if g.idle() {
            break;
        }
        // Press and release alternately: dialogs advance on a fresh press, not a held button.
        g.tick(if i % 2 == 0 { Pad::A } else { 0 });
    }
    assert!(g.idle(), "never reached a quiet world");
    g.flags[0] = true; // past the very first steps so the world is awake
    g
}

fn probe(name: &str, map: usize) {
    let mut g = start_world();
    g.map = map;
    (g.x, g.y) = MAPS[map].find('1').unwrap_or((2, 2));
    g.party = vec![Kin::new(10, 12)];
    let n = 600;
    let start = Instant::now();
    for _ in 0..n {
        g.tick(0);
    }
    let per = start.elapsed() / n;
    println!("{name:>10} ({}x{}): {per:?} per tick standing", MAPS[map].w(), MAPS[map].h());
}

/// Tick cost while the hero actually walks, cycling directions so he keeps moving.
/// The device log shows walking ticks cost ~4x standing ticks there; this finds out if desktop agrees.
fn walk_probe(name: &str, map: usize) {
    use lanternkin::world::maps::solid;
    let mut g = start_world();
    g.map = map;
    // Somewhere with open ground all around, so the hero has room to walk.
    let (w, h) = (MAPS[map].w(), MAPS[map].h());
    let mut spot = (2, 2);
    'find: for y in 2..h - 2 {
        for x in 2..w - 2 {
            if !solid(MAPS[map].tile(x, y))
                && [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().all(|(dx, dy)| !solid(MAPS[map].tile(x + dx, y + dy)))
            {
                spot = (x, y);
                break 'find;
            }
        }
    }
    (g.x, g.y) = spot;
    g.party = vec![Kin::new(10, 12)];
    let dirs = [Pad::DOWN, Pad::RIGHT, Pad::UP, Pad::LEFT];
    let mut dir = 0;
    let mut walked = 0u128;
    let mut stood = 0u128;
    let mut wn = 0u64;
    let mut sn = 0u64;
    let mut wph = [0u128; 8];
    let mut sph = [0u128; 8];
    let n = 1200u64;
    g.ph = [0; 8];
    let mut since = 99u64; // ticks since the hero last arrived on a tile
    for _ in 0..n {
        let (px, py) = (g.x, g.y);
        let start = Instant::now();
        g.tick(dirs[dir]);
        let took = start.elapsed().as_nanos();
        if (g.x, g.y) != (px, py) || g.map != map {
            since = 0;
        } else {
            since += 1;
        }
        // A step glides over 12 ticks (TILE/WALK); all of them are walking, even the
        // eleven where x,y has not changed yet.
        if since <= 12 {
            walked += took;
            wn += 1;
            for i in 0..8 {
                wph[i] += g.ph[i];
            }
        } else {
            stood += took;
            sn += 1;
            for i in 0..8 {
                sph[i] += g.ph[i];
            }
        }
        g.ph = [0; 8];
        // Stuck against something: try another way.
        if since > 20 || g.map != map {
            since = 99;
            dir = (dir + 1) % 4;
            if g.map != map {
                g.map = map;
                (g.x, g.y) = spot;
            }
        }
    }
    let us = |ns: u128| format!("{:.0}us", ns as f64 / 1000.0);
    let ph = |bucket: &[u128; 8], count: u64| -> String {
        let c = count.max(1) as u128;
        format!(
            "logic {} draw {} | gnd {} flr {} fig {} pnt {} lit {} rst {}",
            us(bucket[0] / c),
            us(bucket[1] / c),
            us(bucket[2] / c),
            us(bucket[3] / c),
            us(bucket[4] / c),
            us(bucket[5] / c),
            us(bucket[6] / c),
            us(bucket[7] / c),
        )
    };
    println!(
        "{name:>10} walk  {}: {}",
        us(walked / wn.max(1) as u128),
        ph(&wph, wn),
    );
    println!(
        "{name:>10} stand {}: {}",
        us(stood / sn.max(1) as u128),
        ph(&sph, sn),
    );
}

#[test]
fn probe_everywhere() {
    for (name, map) in [("Wickhollow", WICK), ("Fernway", FERN), ("Mossmere", MOSS)] {
        probe(name, map);
        walk_probe(name, map);
    }
    for tune in [Tune::Town, Tune::Road, Tune::Mossmere, Tune::Hush] {
        let mut s = Synth::new();
        s.play(tune);
        let mut buf = [0i16; 512];
        let n = 20000;
        let start = Instant::now();
        for _ in 0..n {
            s.fill(&mut buf);
        }
        println!("{tune:?} fill: {:?} per 512 samples", start.elapsed() / n);
    }
}