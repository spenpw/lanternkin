//! For the tests that cross the sea: a player who is ready to go, talking to people by their letter on a map, and a search
//! of everywhere that can be got to.
use super::{boot, mark, moved, tap};
use lanternkin::{battle::Kin, flags::quay::QUAY_LIT, game::*, world::maps::*};
use std::collections::{HashSet, VecDeque};

pub type Spot = (usize, i32, i32);

/// The first story is over, and there's a light to steer by. More flags on top of that, if wanted.
pub fn ready(more: &[usize]) -> Game {
    let mut g = Game::new(3, None);
    g.party = [5, 19, 11].map(|kind| Kin::new(kind, 60)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END, QUAY_LIT].iter().chain(more) {
        g.flags[*flag] = true;
    }
    g
}

pub fn at(g: &Game, (map, x, y): Spot, dir: u8) -> Game {
    boot(&moved(&g.to_save(), map, x, y, dir), 5, 200)
}

/// Says yes to everything until there's nothing more to say.
pub fn agree(g: &mut Game) {
    let started = g.ticks;
    while !g.idle() {
        tap(g, Pad::A);
        assert!(g.ticks < started + 40_000, "stuck: {}", g.debug());
    }
}

/// Where a lost battle would take the player, as the save has it.
pub fn home(g: &Game) -> Spot {
    let save = g.to_save();
    let line = save.lines().find_map(|line| line.strip_prefix("home ")).expect("every save knows");
    let numbers: Vec<i32> = line.split(' ').map(|n| n.parse().unwrap()).collect();
    (numbers[0] as usize, numbers[1], numbers[2])
}

/// Walks up to whoever or whatever has this letter, and talks to it.
pub fn talk(g: &mut Game, letter: char) {
    let (x, y) = mark(g.map, letter);
    let from = (0..4).map(|d| (d, (x - delta(d).0, y - delta(d).1))).find(|(_, p)| !g.blocked(g.map, p.0, p.1));
    let (dir, (px, py)) = from.unwrap_or_else(|| panic!("nobody can stand by {letter}"));
    *g = at(g, (g.map, px, py), dir);
    tap(g, Pad::A);
    agree(g);
}

/// Everywhere that can be got to from here without anybody's leave, on foot, and swimming if wanted.
pub fn about(g: &Game, from: Spot, swims: bool) -> HashSet<Spot> {
    let (mut seen, mut queue) = (HashSet::from([from]), VecDeque::from([from]));
    while let Some((m, x, y)) = queue.pop_front() {
        let mut next = vec![];
        if let Some(&Entity::Warp(to, letter, d)) = g.here(m, x, y) {
            let (wx, wy) = mark(to, letter);
            next.push((to, wx + delta(d).0, wy + delta(d).1));
        }
        for (dx, dy) in (0..4).map(delta) {
            let on = (m, x + dx, y + dy);
            if !g.blocked(m, on.1, on.2) || swims && g.wet(m, on.1, on.2) {
                next.push(on);
            }
        }
        queue.extend(next.into_iter().filter(|on| seen.insert(*on)));
    }
    seen
}

pub fn maps_of(spots: &HashSet<Spot>) -> HashSet<usize> {
    spots.iter().map(|spot| spot.0).collect()
}
