//! Every puzzle room is searched state by state, then solved in the real game through its buttons.
//! `PUZZLE_SHOTS=1 cargo test --test puzzles` also saves pictures of the solving into shots/.
mod common;

use common::{moved, BUTTONS};
use lanternkin::{
    battle::*,
    engine::gfx::has_glyph,
    features::puzzle::*,
    flags::{jungle, river, solmark},
    game::*,
    world::maps::*,
};
use std::collections::{HashMap, HashSet, VecDeque};

type At = (i32, i32);
#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Push(At, u8),
    Turn(usize),
    Light(usize),
}

fn step(p: At, d: u8) -> At {
    (p.0 + delta(d).0, p.1 + delta(d).1)
}

fn walkable(l: &Live, p: At) -> bool {
    let m = &MAPS[l.map];
    !solid(m.tile(p.0, p.1)) && !l.solid(p.0, p.1) && !matches!(m.ent(p.0, p.1), Some(Entity::Warp(..)))
}

fn region(l: &Live, from: At) -> HashSet<At> {
    let (mut seen, mut q) = (HashSet::from([from]), vec![from]);
    while let Some(p) = q.pop() {
        for d in 0..4 {
            let n = step(p, d);
            if walkable(l, n) && seen.insert(n) {
                q.push(n);
            }
        }
    }
    seen
}

/// Flags as they are when a player first stands in room `r`: every earlier room of that map solved.
fn flags_for(r: usize) -> [bool; N_FLAGS] {
    let mut f = [false; N_FLAGS];
    for q in &ROOMS[..r] {
        if q.map == ROOMS[r].map {
            f[q.flag] = true;
        }
    }
    f
}

/// Everything a player could do next from here, and what comes of it.
fn moves(l: &Live, reg: &HashSet<At>) -> Vec<(Do, Live, At)> {
    let mut out = vec![];
    for &b in &l.st.at {
        for d in 0..4u8 {
            let from = step(b, d ^ 1);
            if reg.contains(&from) && l.can_push(b.0, b.1, d) {
                let mut n = l.clone();
                n.push(b.0, b.1, d);
                out.push((Do::Push(b, d), n, b));
            }
        }
    }
    for (i, &(x, y, p)) in l.parts.iter().enumerate() {
        if l.room_at(x, y).is_none_or(|r| l.st.done >> r & 1 == 1) {
            continue;
        }
        for d in 0..4u8 {
            let me = step((x, y), d);
            if !reg.contains(&me) {
                continue;
            }
            let mut n = l.clone();
            match p {
                Piece::Lever(_) => {
                    if n.turn(i, me) {
                        out.push((Do::Turn(i), n, me))
                    }
                }
                Piece::Mirror(..) | Piece::Wheel => {
                    n.turn(i, me);
                    out.push((Do::Turn(i), n, me));
                    break;
                }
                Piece::Bowl(..) if !l.st.lit.contains(&i) => {
                    n.light(i);
                    out.push((Do::Light(i), n, me));
                    break;
                }
                _ => {}
            }
        }
    }
    out
}

type Key = (State, At);
fn tidy(l: &Live) -> State {
    let mut s = l.st.clone();
    s.at.sort();
    s.filled.sort();
    s
}

fn key(l: &Live, reg: &HashSet<At>) -> Key {
    (tidy(l), *reg.iter().min().unwrap())
}

/// Visits every state room `r` can be brought into, checking the promises as it goes. Returns the shortest solution.
fn explore(r: usize) -> Vec<Do> {
    let room = &ROOMS[r];
    let fresh = Live::new(room.map, &flags_for(r));
    let start = fresh.start_of(r);
    let home = region(&fresh, start);
    let name = format!("{} room {}", MAPS[room.map].name, room.flag);
    let gate = fresh
        .parts
        .iter()
        .find(|p| matches!(p.2, Piece::Gate(0, _)) && room.holds(p.0, p.1))
        .map(|p| (p.0, p.1))
        .expect("a way on");
    let mut from: HashMap<Key, Option<(Key, Do)>> = HashMap::new();
    let mut back: HashMap<Key, Vec<Key>> = HashMap::new();
    let mut belled = vec![];
    let (mut q, mut answer, mut wins) = (VecDeque::from([(fresh.clone(), start)]), None, 0);
    from.insert(key(&fresh, &home), None);
    while let Some((l, me)) = q.pop_front() {
        assert!(from.len() < 400_000, "{name} is too big to search");
        let reg = region(&l, me);
        let k = key(&l, &reg);
        // A save made anywhere here must reload somewhere with a way out: at the bell, or on ground open from the
        // start.
        for p in &reg {
            assert!(room.holds(p.0, p.1) || home.contains(p), "{name}: {p:?} is cut off after a reload");
        }
        if reg.contains(&start) {
            belled.push(k.clone());
        }
        let mut won = l.clone();
        if won.solve().is_some() {
            let after = region(&won, me);
            assert!(
                after.contains(&start) && after.contains(&gate),
                "{name}: solved, but shut in at {me:?}: {:?}",
                l.st
            );
            // Reloading the solved room must leave the same places open.
            let mut f = flags_for(r);
            f[room.flag] = true;
            let again = Live::new(room.map, &f);
            assert!(after.iter().all(|p| walkable(&again, *p)), "{name}: solved differently after a reload");
            wins += 1;
            if answer.is_none() {
                answer = Some(k);
            }
            continue;
        }
        for (what, n, me) in moves(&l, &reg) {
            let nk = key(&n, &region(&n, me));
            back.entry(nk.clone()).or_default().push(k.clone());
            if let std::collections::hash_map::Entry::Vacant(e) = from.entry(nk) {
                e.insert(Some((k.clone(), what)));
                q.push_back((n, me));
            }
        }
    }

    // Nobody can ever be shut away from the bell for good: a boulder in a doorway can be pushed on through, and a
    // lever pulled can be pulled again. `away` is the most moves it ever takes to stand at the bell.
    let (mut far, mut q, mut away): (HashMap<Key, usize>, VecDeque<Key>, usize) =
        (belled.iter().map(|k| (k.clone(), 0)).collect(), belled.into(), 0);
    while let Some(k) = q.pop_front() {
        let n = far[&k];
        away = away.max(n);
        for p in back.get(&k).into_iter().flatten() {
            if !far.contains_key(p) {
                far.insert(p.clone(), n + 1);
                q.push_back(p.clone());
            }
        }
    }
    for k in from.keys() {
        assert!(far.contains_key(k), "{name}: the bell can never be reached again from {k:?}");
    }
    assert!(away <= 5, "{name}: {away} moves to get back to the bell");
    let mut k = answer.unwrap_or_else(|| panic!("{name} cannot be solved"));
    let mut path = vec![];
    while let Some(Some((p, d))) = from.get(&k) {
        path.push(*d);
        k = p.clone();
    }
    path.reverse();
    eprintln!(
        "{name}: {} states, {wins} solved, shortest answer {} moves, bell never more than {away} away",
        from.len(),
        path.len()
    );
    path
}

#[test]
fn every_room_can_be_solved_and_none_can_trap() {
    let len: Vec<usize> = (0..ROOMS.len()).map(|r| explore(r).len()).collect();
    // Each area begins gently.
    for r in 1..ROOMS.len() {
        if ROOMS[r].map == ROOMS[r - 1].map && ROOMS[r].map < HALL {
            assert!(len[r] > len[r - 1], "{len:?}");
        }
    }
}

#[test]
fn rooms_are_well_made() {
    // Rooms of the new story have no flag: they last until the player leaves.
    let mut flags: Vec<usize> = ROOMS.iter().map(|r| r.flag).filter(|f| *f != F_NONE).collect();
    for (mi, m) in MAPS.iter().enumerate() {
        let l = Live::new(mi, &[false; N_FLAGS]);
        if l.parts.is_empty() {
            continue;
        }
        assert!(l.parts.len() <= 128);
        assert!(m.wild.is_empty(), "{}: wild kin would wander into the puzzles", m.name);
        assert!(lanternkin::engine::gfx::text_w(m.name) < 200);
        for &(x, y, p) in &l.parts {
            match p {
                Piece::Chest(f, _) | Piece::Friend(_, _, f) => flags.push(f),
                _ => assert!(l.room_at(x, y).is_some(), "{} {x},{y}: outside every room", m.name),
            }
            if let Piece::Tablet(s) | Piece::Bowl(_, _, s) = p {
                assert!(s.chars().all(has_glyph), "{s}");
            }
        }
        // Nobody arrives in the middle of a room.
        for other in MAPS.iter() {
            for e in other.all() {
                if let Entity::Warp(to, c, d) = *e {
                    if to == mi {
                        let p = step(m.find(c).unwrap(), d);
                        assert!(l.room_at(p.0, p.1).is_none(), "{}", m.name);
                    }
                }
            }
        }
    }
    for s in BEACON_STONES {
        assert!(s.chars().all(has_glyph));
    }
    for (i, r) in ROOMS.iter().enumerate() {
        let l = Live::new(r.map, &flags_for(i));
        let n = |f: fn(&Piece) -> bool| l.parts.iter().filter(|p| r.holds(p.0, p.1) && f(&p.2)).count();
        assert_eq!(n(|p| matches!(p, Piece::Bell)), 1, "room {i} needs one bell");
        assert_eq!(
            n(|p| matches!(p, Piece::Boulder)),
            n(|p| matches!(p, Piece::Plate | Piece::Pit)),
            "room {i}: boulders, plates and pits"
        );
        let s = l.start_of(i);
        assert!(
            MAPS[r.map].tile(s.0, s.1) == 'o' && walkable(&l, s),
            "room {i}: the bell's doorstep must be clear gravel"
        );
        for q in &ROOMS[..i] {
            assert!(
                q.map != r.map || (r.area[1]..=r.area[3]).all(|y| (r.area[0]..=r.area[2]).all(|x| !q.holds(x, y))),
                "rooms overlap"
            );
        }
        // The mirrors' written answer must be a real one, and the only one.
        let glass: Vec<usize> = (0..l.parts.len())
            .filter(|&j| r.holds(l.parts[j].0, l.parts[j].1) && matches!(l.parts[j].2, Piece::Mirror(..)))
            .collect();
        if glass.is_empty() {
            continue;
        }
        let mut good = vec![];
        for bits in 0..1u32 << glass.len() {
            let mut t = l.clone();
            for (b, g) in glass.iter().enumerate() {
                if bits >> b & 1 == 1 {
                    t.turn(*g, s);
                }
            }
            if t.solve() == Some(i) {
                good.push(bits);
            }
        }
        let want = glass
            .iter()
            .enumerate()
            .map(|(b, g)| match l.parts[*g].2 {
                Piece::Mirror(a, z) => ((a != z) as u32) << b,
                _ => 0,
            })
            .sum::<u32>();
        assert_eq!(good, [want], "room {i}");
    }
    let n = flags.len();
    flags.sort();
    flags.dedup();
    // Tarnholm's ruins, and Solmark's halls, whose rooms stay solved.
    let theirs = [
        150..170,
        solmark::WALK..solmark::WALK + 5,
        river::SLUICE..river::SLUICE + 4,
        jungle::ROPES..jungle::ROPES + 4,
    ];
    assert!(n == flags.len() && flags.iter().all(|f| theirs.iter().any(|range| range.contains(f))), "{flags:?}");
}

// ---------------------------------------------------------------- the real game
struct Bot {
    g: Game,
    shots: bool,
    n: u32,
    frames: u32,
}

impl Bot {
    fn new(map: usize, p: At, flags: &[usize]) -> Bot {
        let mut h = Game::new(3, None);
        h.party = vec![Kin::new(52, 40), Kin::new(67, 40)];
        h.flags[F_START] = true;
        for f in flags {
            h.flags[*f] = true;
        }
        Bot::load(&at(&h.to_save(), map, p))
    }

    fn load(s: &str) -> Bot {
        let mut b = Bot { g: Game::new(8, Some(s)), shots: false, n: 0, frames: 0 };
        b.g.drawing = false;
        for _ in 0..30 {
            b.g.tick(0);
        }
        b.t(Pad::A);
        b.settle();
        b.shots = std::env::var("PUZZLE_SHOTS").is_ok();
        b.g.drawing = b.shots;
        b
    }

    fn t(&mut self, b: u16) {
        self.g.tick(b);
        self.frames += 1;
        let p = (self.g.x, self.g.y);
        assert!(
            !self.g.blocked(self.g.map, p.0, p.1),
            "standing inside something at {p:?} in {}",
            self.g.this_map().name
        );
        if self.shots && self.frames.is_multiple_of(11) {
            lanternkin::engine::gfx::save_ppm(&self.g.canvas, &format!("shots/p{}_{:04}.ppm", self.g.map, self.n));
            self.n += 1;
        }
    }

    fn settle(&mut self) {
        for i in 0..4000 {
            if self.g.idle() {
                break;
            }
            assert!(!self.g.in_battle());
            self.t(if i % 2 == 0 { Pad::A } else { 0 });
        }
        assert!(self.g.idle(), "{}", self.g.debug());
        for _ in 0..60 {
            self.t(0);
        }
    }

    fn at(&self) -> At {
        (self.g.x, self.g.y)
    }

    fn walk(&mut self, to: impl Fn(At) -> bool) {
        let mut from: HashMap<At, (At, u8)> = HashMap::new();
        let mut q = VecDeque::from([self.at()]);
        let mut goal = None;
        while let Some(p) = q.pop_front() {
            if to(p) {
                goal = Some(p);
                break;
            }
            if matches!(self.g.this_map().ent(p.0, p.1), Some(Entity::Warp(..))) && p != self.at() {
                continue;
            }
            for d in 0..4 {
                let n = step(p, d);
                if n != self.at() && !from.contains_key(&n) && !self.g.blocked(self.g.map, n.0, n.1) {
                    from.insert(n, (p, d));
                    q.push_back(n);
                }
            }
        }
        let mut p = goal.unwrap_or_else(|| panic!("no way there from {:?} in {}", self.at(), self.g.this_map().name));
        let mut dirs = vec![];
        while p != self.at() {
            let (a, d) = from[&p];
            dirs.push(d);
            p = a;
        }
        for d in dirs.into_iter().rev() {
            self.go(d);
        }
    }

    /// Holds a direction until one step is taken, or a boulder has rolled.
    fn go(&mut self, d: u8) {
        let (was, map) = (self.at(), self.g.map);
        for _ in 0..60 {
            self.t(BUTTONS[d as usize]);
            if self.at() != was {
                break;
            }
        }
        for _ in 0..80 {
            if self.g.idle() || self.g.map != map {
                break;
            }
            self.t(0);
        }
        assert!(self.at() != was || self.g.map != map, "could not step {d} from {was:?}");
        if self.g.map != map {
            self.settle();
        }
    }

    fn face(&mut self, p: At) {
        self.walk(|q| (0..4).any(|d| step(q, d) == p));
        let d = (0..4).find(|d| step(self.at(), *d) == p).unwrap();
        for _ in 0..8 {
            if self.g.dir == d {
                break;
            }
            self.t(BUTTONS[d as usize]);
            self.t(0);
        }
        assert_eq!(self.g.dir, d);
    }

    fn touch(&mut self, p: At) {
        self.face(p);
        self.t(0);
        self.t(Pad::A);
        self.settle();
    }

    fn act(&mut self, d: Do) {
        match d {
            Do::Push(b, d) => {
                let from = step(b, d ^ 1);
                self.walk(|q| q == from);
                self.go(d);
                assert_eq!(self.at(), b);
                for _ in 0..60 {
                    self.t(0);
                }
            }
            Do::Turn(i) | Do::Light(i) => {
                let p = self.g.puzzle.parts[i];
                self.touch((p.0, p.1));
            }
        }
    }

    fn part(&self, f: fn(&Piece) -> bool) -> Option<At> {
        self.g.puzzle.parts.iter().find(|p| f(&p.2)).map(|p| (p.0, p.1))
    }
}

fn at(save: &str, map: usize, p: At) -> String {
    moved(save, map, p.0, p.1, 0)
}

/// Walks in by a door, and solves every room in turn. `out` is the letter of the way out again.
/// After every single move a save is loaded back, and must stand at the bell of an untouched room.
fn solve_all(door: usize, mark: char, map: usize, out: char, flags: &[usize]) -> Bot {
    let (x, y) = MAPS[door].find(mark).unwrap();
    let mut b = Bot::new(door, step((x, y), DOWN), flags);
    b.g.party.iter_mut().for_each(|k| k.heal_full());
    b.walk(|p| p == (x, y));
    assert_eq!(b.g.map, map);
    let entrance = b.at();
    for r in (0..ROOMS.len()).filter(|&r| ROOMS[r].map == map) {
        let start = b.g.puzzle.start_of(r);
        b.walk(|p| p == start);
        let fresh = tidy(&b.g.puzzle);
        let plan = explore(r);
        for (n, d) in plan.iter().enumerate() {
            assert!(!b.g.flags[ROOMS[r].flag]);
            b.act(*d);
            assert!(!b.g.in_battle() && b.g.map == map);
            if n + 1 < plan.len() {
                // Reload from the save: at the bell, or still on open ground outside, with nothing moved.
                let h = Game::new(4, Some(&b.g.to_save()));
                assert_eq!(tidy(&h.puzzle), fresh);
                assert_eq!((h.map, h.x, h.y), (map, start.0, start.1));
                if n == plan.len() / 2 {
                    // The bell does the same in play, and so does going out and coming back; then the plan so far still
                    // works.
                    let c = Bot::load(&b.g.to_save());
                    assert_eq!((c.at(), tidy(&c.g.puzzle)), (start, fresh.clone()));
                    if region(&b.g.puzzle, b.at()).contains(&start) {
                        let bell = step(start, UP);
                        b.touch(bell);
                        assert_eq!((b.at(), tidy(&b.g.puzzle)), (start, fresh.clone()), "the bell");
                        for d in &plan[..=n / 2] {
                            b.act(*d);
                        }
                        if region(&b.g.puzzle, b.at()).contains(&entrance) {
                            b.walk(|p| MAPS[map].raw(p.0, p.1) == out);
                            assert_eq!(b.g.map, door);
                            b.walk(|p| p == (x, y));
                        } else {
                            b.walk(|p| p == start);
                            b.touch(bell);
                        }
                        assert_eq!(tidy(&b.g.puzzle), fresh, "leaving and coming back");
                        for d in &plan[..=n] {
                            b.act(*d);
                        }
                    }
                }
            }
        }
        assert!(b.g.flags[ROOMS[r].flag], "room {r} not solved by its answer {plan:?}");
        let c = Bot::load(&b.g.to_save());
        assert_eq!((c.at(), c.g.puzzle.st.done), (b.at(), b.g.puzzle.st.done), "solved stays solved");
        assert_eq!(region(&c.g.puzzle, c.at()), region(&b.g.puzzle, b.at()));
    }
    b
}

/// Out again the way we came.
fn leave(b: &mut Bot, door: usize, mark: char, map: usize, out: char) {
    let (x, y) = MAPS[door].find(mark).unwrap();
    b.walk(|p| MAPS[map].raw(p.0, p.1) == out);
    assert_eq!((b.g.map, b.at()), (door, step((x, y), DOWN)));
}

/// One of Tarnholm's ruins: solves it, takes the treasure and walks out again.
fn play(door: usize, mark: char, map: usize) {
    let mut b = solve_all(door, mark, map, '1', &[]);
    let bag = b.g.bag.iter().sum::<i32>() + b.g.charms.iter().sum::<i32>();
    let chest = b.part(|p| matches!(p, Piece::Chest(..))).unwrap();
    b.touch(chest);
    assert!(b.g.bag.iter().sum::<i32>() + b.g.charms.iter().sum::<i32>() >= bag + 3);
    let bag = b.g.bag;
    b.touch(chest);
    assert_eq!(b.g.bag, bag, "a chest gives once");
    if let Some(p) = b.part(|p| matches!(p, Piece::Friend(..))) {
        let Piece::Friend(sp, _, flag) = b.g.puzzle.parts[b.g.puzzle.part_at(p.0, p.1).unwrap()].2 else {
            unreachable!()
        };
        let mut c = Bot::load(&b.g.to_save());
        c.face(p);
        c.t(0);
        c.t(Pad::A);
        for i in 0..2000 {
            if c.g.in_battle() {
                break;
            }
            c.g.tick(if i % 2 == 0 { Pad::A } else { 0 });
        }
        let k = c.g.arena().expect("a meeting").battle.kin(1);
        assert!(k.kind == sp && k.gild);
        // Once befriended it leaves the hall for good.
        b.g.flags[flag] = true;
        b.t(0);
        assert!(!b.g.blocked(map, p.0, p.1));
        b.walk(|q| q == p);
    }
    leave(&mut b, door, mark, map, '1');
}

#[test]
fn the_tumbledown_by_button() {
    play(CAVE, '7', TUMBLE)
}

#[test]
fn glasslight_gallery_by_button() {
    play(GROTTO, '2', GALLERY)
}

#[test]
fn lampwrights_hall_by_button() {
    play(VAULT, '2', HALL)
}

/// Solmark's halls have a Warden at the end, not a chest.
#[test]
fn the_lamplighters_walk_by_button() {
    let mut b = solve_all(DIMHOMES, 'H', LAMPWALK, '0', &[solmark::BILL]);
    let warden = MAPS[LAMPWALK].find('T').unwrap();
    b.walk(|p| step(p, UP) == warden);
    leave(&mut b, DIMHOMES, 'H', LAMPWALK, '0');
}

#[test]
fn the_sluice_house_by_button() {
    let mut b = solve_all(WATERSTAIR, 'D', SLUICES, '0', &[river::BRISA]);
    let warden = MAPS[SLUICES].find('H').unwrap();
    b.walk(|p| step(p, UP) == warden);
    leave(&mut b, WATERSTAIR, 'D', SLUICES, '0');
}

#[test]
fn the_ropewalk_by_button() {
    let mut b = solve_all(BLOOMS, 'H', ROPEWALK, '0', &[jungle::TWINE]);
    let warden = MAPS[ROPEWALK].find('H').unwrap();
    b.walk(|p| step(p, UP) == warden);
    leave(&mut b, BLOOMS, 'H', ROPEWALK, '0');
}

/// A restless player with a follower, pressing everything for a long time, never ends up inside a wall or a stone.
#[test]
fn random_play_never_breaks_a_room() {
    let mut r = Rng(99);
    for (i, room) in ROOMS.iter().enumerate() {
        let f = flags_for(i);
        let flags: Vec<usize> = (0..N_FLAGS).filter(|&i| f[i]).collect();
        let s = Live::new(room.map, &f).start_of(i);
        let mut b = Bot::new(room.map, s, &flags);
        b.shots = false;
        b.g.drawing = false;
        let mut key = 0;
        for n in 0..12_000u32 {
            if n % 13 == 0 {
                key = if r.pct(18) {
                    Pad::A
                } else {
                    BUTTONS[r.below(4) as usize] | if r.pct(20) { Pad::B } else { 0 }
                };
            }
            if b.g.in_battle() {
                break;
            }
            b.t(if key == Pad::A && n % 2 == 0 { 0 } else { key });
            if n % 200 == 0 {
                let back = Game::new(5, Some(&b.g.to_save()));
                let l = &back.puzzle;
                assert!(
                    l.parts.is_empty()
                        || l.room_at(back.x, back.y)
                            .is_none_or(|r| l.st.done >> r & 1 == 1 || (back.x, back.y) == l.start_of(r))
                );
            }
        }
    }
}

/// Saves from before these places existed still load, and a lost battle's trip home forgets the room.
#[test]
fn other_maps_have_no_puzzles() {
    let b = Bot::new(FERN, (10, 14), &[]);
    assert!(b.g.puzzle.parts.is_empty() && !b.g.puzzle.solid(0, 0));
}

#[test]
fn beacon_stones_agree_with_the_bowls() {
    // Salt first, Moss second, Kiln third: the stones say so, and so do the bowls.
    let l = Live::new(HALL, &[false; N_FLAGS]);
    for (name, n) in [("SALT", 0), ("MOSS", 1), ("KILN", 2)] {
        assert!(BEACON_STONES.iter().any(|s| s.contains(name) && s.contains(["FIRST", "SECOND", "THIRD"][n])));
        assert!(l.parts.iter().any(|p| matches!(p.2, Piece::Bowl(k, _, s) if k as usize == n && s.contains(name))));
    }
}
