//! Field skills: searched over the real maps, and played through the buttons.
mod common;

use common::{boot, moved, resume, run, tap, BUTTONS};
use lanternkin::features::skills::Thing;
use lanternkin::flags;
use lanternkin::{
    battle::{Kin, Rng},
    data::*,
    engine::gfx::{has_glyph, text_w},
    features::skills,
    features::skills::*,
    game::*,
    world::maps::*,
};

use std::collections::{HashSet, VecDeque};

type Spot = (usize, i32, i32);
/// A kin with every skill between them, and one with none.
const ABLE: [u16; 3] = [5, 19, 11];
const DUFFER: u16 = 4;

/// Which way the water takes a swimmer from here, whatever they'd like.
fn carried(g: &Game, m: usize, x: i32, y: i32) -> Option<u8> {
    g.stream(m, x, y).filter(|d| g.wet(m, x + delta(*d).0, y + delta(*d).1))
}

// ------------------------------------------------------------ a model of getting about
/// Every tile that can be got to from Wickhollow. `skills`: which can be used, whatever the story says about it.
/// `wary`: never step in front of a keeper who hasn't been beaten.
fn reach(g: &mut Game, skills: &[usize], wary: bool) -> HashSet<Spot> {
    let snags: Vec<(usize, usize)> = MAPS
        .iter()
        .flat_map(|m| m.entities)
        .filter_map(|e| if let Entity::Nook(i, Thing::Snag(k)) = e.2 { Some((i, k)) } else { None })
        .collect();
    g.cleared = vec![false; N_NOOKS];
    if !skills.is_empty() {
        for m in MAPS.iter() {
            for e in m.entities {
                if let Entity::Nook(i, Thing::Find(_)) = e.2 {
                    g.cleared[i] = true;
                }
            }
        }
    }
    for (i, k) in snags {
        if skills.contains(&k) {
            g.cleared[i] = true;
        }
    }

    // Whoever has lit a beacon has learned what the road on from it needs: tests/roads.rs looks at that road.
    for r in &ROADS {
        g.cleared[r.nook] = g.flags[F_BEACON + taught_by(r.skill)];
    }

    // A treasure in a gap is only in the way until it is picked up.
    for m in MAPS.iter() {
        for e in m.entities {
            if let Entity::Item(i, ..) = e.2 {
                g.flags[item_flag(i)] = true;
            }
        }
    }
    let mut watched: HashSet<Spot> = HashSet::new();
    if wary {
        for (m, map) in MAPS.iter().enumerate() {
            for y in 0..map.h() {
                for x in 0..map.w() {
                    let Some(&Entity::Keeper(k, d)) = map.ent(x, y) else { continue };
                    if g.flags[k] {
                        continue;
                    }
                    for i in 1..=4 {
                        let s = (x + delta(d).0 * i, y + delta(d).1 * i);
                        if g.blocked(m, s.0, s.1) {
                            break;
                        }
                        watched.insert((m, s.0, s.1));
                    }
                }
            }
        }
    }
    let start = (WICK, 6, 9);
    let (mut seen, mut q) = (HashSet::from([start]), VecDeque::from([start]));
    while let Some((m, x, y)) = q.pop_front() {
        let map = &MAPS[m];
        let mut next = vec![];
        if let Some(&Entity::Warp(to, mk, d)) = g.here(m, x, y) {
            let p = MAPS[to].find(mk).unwrap();
            next.push((to, p.0 + delta(d).0, p.1 + delta(d).1));
        }
        // Little Raftering goes to any of its landings, for whoever asks at the tiller.
        for e in map.entities.iter().filter(|_| m == RAFTERING) {
            if let Entity::If(_, '~', &Entity::Warp(to, mk, d)) = e.2 {
                let p = MAPS[to].find(mk).unwrap();
                next.push((to, p.0 + delta(d).0, p.1 + delta(d).1));
            }
        }
        let afloat = g.wet(m, x, y);
        let wade = afloat
            || (skills.contains(&SWIM)
                && (g.flags[map.lit_by] || in_solmark(m) || {
                    let was = (g.map, g.x, g.y);
                    (g.map, g.x, g.y) = (m, x, y);
                    let cut = g.cut_off();
                    (g.map, g.x, g.y) = was;
                    cut
                }));
        let stream = carried(g, m, x, y);
        for d in (0..4).filter(|d| stream.is_none_or(|s| s == *d)) {
            let n = (x + delta(d).0, y + delta(d).1);
            if !g.blocked(m, n.0, n.1) || (wade && g.wet(m, n.0, n.1)) {
                next.push((m, n.0, n.1));
            }
        }
        // Flying lands beside a door already used, from anywhere at all.
        if skills.contains(&FLY) {
            if let Some(l) = landing(m) {
                next.push((m, l.0, l.1));
            }
        }
        for n in next {
            if !watched.contains(&n) && seen.insert(n) {
                q.push_back(n);
            }
        }
    }
    seen
}

const ALL: [usize; N_SKILLS] = [PRUNE, SHINE, CRUMBLE, FLY, SWIM];
/// The stairs above the rope are only for those who are climbing them: all four masters beaten, and the climb itself.
fn up_the_watch(m: usize) -> bool {
    matches!(m, LONGWATCH | LAMPROOM)
}

/// The ship has sailed, and lies on the far side. The coast and the river have their lights back, so all of it is open as far as the jungle goes.
const CROSSING: [usize; 13] = [
    F_END,
    flags::quay::QUAY_LIT,
    flags::solmark::CAST_OFF,
    flags::solmark::LANDED,
    flags::solmark::ACROSS,
    flags::solmark::BILL,
    flags::solmark::WALK,
    flags::solmark::WALK + 1,
    flags::solmark::WALK + 2,
    flags::solmark::WALK + 3,
    flags::solmark::WALK + 4,
    flags::solmark::COAST_LIT,
    flags::river::RIVER_LIT,
];
/// The great desert is open, and so are the halls in it. Buckets carry people to the top of the Well House: tests/desert.rs
/// rides every one of them.
const DESERT: [usize; 8] = {
    use flags::desert::*;
    [flags::jungle::JUNGLE_LIT, CISTERN, WELLS, WELLS + 1, WELLS + 2, RAKED, RAKED + 1, RAKED + 2]
};
const TOP_OF_THE_WELL: Spot = (WELLHOUSE, 9, 6);
const NIGHT: std::ops::RangeInclusive<usize> = 242..=246;
fn with(flags: &[usize]) -> Game {
    let mut g = Game::new(1, None);
    for f in flags {
        g.flags[*f] = true;
    }
    g
}

/// Every point in the story where something new opens, with every way the three isle wardens can be beaten.
fn stages() -> Vec<Vec<usize>> {
    let story = [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END];
    let mut v: Vec<Vec<usize>> = (0..=story.len()).map(|n| story[..n].to_vec()).collect();
    for n in 4..=5 {
        for bits in 1..8 {
            v.push(
                story[..n]
                    .iter()
                    .copied()
                    .chain([20, 24, 26].into_iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1).map(|(_, f)| f))
                    .collect(),
            );
        }
    }
    v
}

/// Everywhere the road leads once the whole story is over.
fn road() -> HashSet<Spot> {
    let mut g = with(&[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]);
    for k in 0..KEEPERS.len() {
        g.flags[k] = true;
    }
    reach(&mut g, &[], false)
}

fn names(s: &[&Spot]) -> String {
    let mut s = s.to_vec();
    s.sort();
    s.iter()
        .take(8)
        .map(|p| format!("{} {},{}", MAPS[p.0].name, p.1, p.2))
        .collect::<Vec<_>>()
        .join("; ")
}

#[test]
fn no_skill_gets_past_the_story() {
    let road = road();
    for flags in stages() {
        let mut g = with(&flags);
        let foot = reach(&mut g, &[], false);
        // Every skill at once, from the very first step, long before anyone teaches it.
        let far = reach(&mut g, &ALL, false);
        assert!(foot.iter().all(|p| far.contains(p)), "a skill took something away");
        let early: Vec<&Spot> = far.iter().filter(|p| !foot.contains(p) && road.contains(p)).collect();
        assert!(
            early.is_empty(),
            "flags {flags:?}: skills reach {} places the story hasn't opened: {}",
            early.len(),
            names(&early)
        );
        let maps = |s: &HashSet<Spot>| s.iter().map(|p| p.0).collect::<HashSet<_>>();
        assert_eq!(maps(&foot), maps(&far), "flags {flags:?}: a skill leads to another map");
        // No new door, and nobody who matters can be talked to early.
        for &(m, x, y) in &far {
            for d in 0..4 {
                let n = (x + delta(d).0, y + delta(d).1);
                let foot_too = (0..4).any(|e| foot.contains(&(m, n.0 + delta(e).0, n.1 + delta(e).1)));
                // The Long Sound is only for swimmers, and nobody out there matters to the story.
                if !foot_too && m != SOUND {
                    if let Some(
                        Entity::Keeper(..)
                        | Entity::Boss
                        | Entity::Beacon(_)
                        | Entity::Guardian(..)
                        | Entity::Trial
                        | Entity::Item(..)
                        | Entity::Asker(..),
                    ) = MAPS[m].ent(n.0, n.1)
                    {
                        panic!("{flags:?}: skills reach {} {n:?} early", MAPS[m].name);
                    }
                }
            }
        }
    }
}

#[test]
fn no_skill_gets_round_a_keeper() {
    let road = road();
    let beacon = |s: &HashSet<Spot>, n: usize| {
        s.iter().any(|&(m, x, y)| {
            (0..4).any(|d| matches!(MAPS[m].ent(x + delta(d).0, y + delta(d).1), Some(Entity::Beacon(b)) if *b == n))
        })
    };
    // Whoever stands squarely in the road to a beacon has been beaten by the time it is lit, and so has its warden.
    let mut met: Vec<Vec<usize>> = vec![vec![], vec![]];
    for n in 0..3 {
        let mut v = met.last().unwrap().clone();
        for k in 0..KEEPERS.len() {
            let mut g = with(&[F_START, F_BEACON, F_BEACON + 1][..=n]);
            for o in 0..KEEPERS.len() {
                g.flags[o] = o != k;
            }
            if !v.contains(&k) && !beacon(&reach(&mut g, &[], true), n) {
                v.push(k);
            }
        }
        if !v.contains(&[2, 5, 8][n]) {
            v.push([2, 5, 8][n]);
        }
        met.push(v);
    }
    met.push(met[4].clone());
    // The isle wardens open one gate between them, so none and all three are enough here.
    for flags in stages()
        .into_iter()
        .filter(|f| [0, 3].contains(&[20, 24, 26].iter().filter(|k| f.contains(k)).count()))
    {
        let before = &met[(F_START..=F_END).filter(|f| flags.contains(f)).count()];
        // Everybody still waiting for a match, and then each of them alone.
        for alone in std::iter::once(None).chain((0..KEEPERS.len()).map(Some)) {
            if alone.is_some_and(|a| flags.contains(&a) || before.contains(&a)) {
                continue;
            }
            let mut g = with(&flags);
            for k in before {
                g.flags[*k] = true;
            }
            if let Some(a) = alone {
                for k in 0..KEEPERS.len() {
                    if k != a && ![20, 24, 26].contains(&k) {
                        g.flags[k] = true;
                    }
                }
            }
            let (foot, far) = (reach(&mut g, &[], true), reach(&mut g, &ALL, true));
            let round: Vec<&Spot> = far.iter().filter(|p| !foot.contains(p) && road.contains(p)).collect();
            assert!(
                round.is_empty(),
                "flags {flags:?}, met {before:?}, waiting {alone:?}: {} places: {}",
                round.len(),
                names(&round)
            );
        }
    }
}

/// The story, every person, treasure and favour that was there before need nothing but feet.
#[test]
fn nothing_old_needs_a_skill() {
    let road = road();
    for (m, map) in MAPS.iter().enumerate().take(FROGWALK) {
        for y in 0..map.h() {
            for x in 0..map.w() {
                let c = map.raw(x, y);
                if let Some(
                    Entity::Keeper(..)
                    | Entity::Asker(..)
                    | Entity::Item(..)
                    | Entity::Boss
                    | Entity::Trial
                    | Entity::Warp(..)
                    | Entity::Sign(_)
                    | Entity::Npc(..)
                    | Entity::Pastime(..),
                ) = map.ent(x, y)
                {
                    let near = road.contains(&(m, x, y))
                        || (0..4).any(|d| road.contains(&(m, x + delta(d).0, y + delta(d).1)));
                    // Islanders are new, and are the only ones who may be hard to reach.
                    assert!(near || c == 'i' && [MOSS, SHORE, LOW].contains(&m), "{} '{c}' at {x},{y}", map.name);
                }
            }
        }
    }
}

/// The ground as it was before there were skills: every place somebody may have saved is still a place to stand.
#[test]
fn old_ground_is_untouched() {
    let mut maps: Vec<(&str, Vec<&str>)> = vec![];
    for l in include_str!("old_ground.txt").lines() {
        if let Some(n) = l.strip_prefix("= ") {
            maps.push((n, vec![]));
        } else {
            maps.last_mut().unwrap().1.push(l);
        }
    }
    let mut opened = 0;
    for (m, (name, rows)) in maps.iter().enumerate() {
        let map = &MAPS[m];
        assert_eq!(map.name, *name);
        for y in 0..map.h() {
            for x in 0..map.w() {
                let old = rows.get(y as usize).and_then(|r| r.chars().nth(x as usize)).unwrap_or(' ');
                if old != ' ' {
                    // Only what stands across the main road may, and `settle` moves it out of the way of anyone who was
                    // past it.
                    assert!(
                        !matches!(map.ent(x, y), Some(Entity::Nook(i, _)) if !ROADS.iter().any(|r| r.nook == *i)),
                        "{name}: a nook on old ground at {x},{y}"
                    );
                    if old == '.' {
                        assert!(stands(m, x, y) && !solid(map.tile(x, y)), "{name}: {x},{y} used to be open");
                    } else {
                        assert_eq!(map.raw(x, y), old, "{name}: somebody moved at {x},{y}");
                    }
                } else if !solid(map.tile(x, y)) {
                    opened += 1;
                }
            }
        }
    }
    assert!(opened > 80, "{opened}");
}

// ------------------------------------------------------------ in the game itself
fn save_at(h: &Game, p: Spot, d: u8) -> String {
    moved(&h.to_save(), p.0, p.1, p.2, d)
}

fn at(p: Spot, d: u8, team: &[u16], flags: &[usize]) -> Game {
    let mut h = with(flags);
    h.flags[F_START] = true;
    h.party = team.iter().map(|&s| Kin::new(s, 60)).collect();
    ashore(&save_at(&h, p, d))
}

/// Starts from a save. Whoever is on a stream may be a while getting off it.
fn ashore(save: &str) -> Game {
    let mut g = resume(save, 5, 200);
    let t = g.ticks;
    while !g.idle() {
        g.tick(0);
        assert!(g.ticks < t + 1000, "{}", g.debug());
    }
    g
}

fn lessons() -> Vec<usize> {
    [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]
        .into_iter()
        .chain((0..N_SKILLS).map(|k| F_SKILL + k))
        .chain([flags::deeps::DIVE, flags::deeps::CALM, flags::quay::KEY])
        .collect()
}

/// Say yes to everything until the world is quiet, winning any battle on the way.
fn agree(g: &mut Game) {
    let t = g.ticks;
    while !g.idle() {
        tap(g, Pad::A);
        assert!(g.ticks < t + 40_000, "stuck: {}", g.debug());
    }
}

fn say_nothing_happens(g: &mut Game) {
    let was = (g.map, g.x, g.y, g.cleared.clone(), g.flags);
    agree(g);
    assert!((g.map, g.x, g.y, g.cleared.clone(), g.flags) == was);
}

/// The shortest way from here to somewhere a door can be walked to, over water and through snags.
fn way_out(g: &Game) -> Option<Vec<u8>> {
    let mut h = with(&[]);
    (h.flags, h.cleared, h.map) = (g.flags, g.cleared.clone(), g.map);
    let (mut seen, mut q) = (HashSet::from([(g.x, g.y)]), VecDeque::from([((g.x, g.y), vec![])]));
    while let Some((p, path)) = q.pop_front() {
        (h.x, h.y) = p;
        let on_land = !h.wet(g.map, p.0, p.1);
        if on_land && !h.cut_off() {
            return Some(path);
        }
        let stream = carried(g, g.map, p.0, p.1);
        for d in (0..4u8).filter(|d| stream.is_none_or(|s| s == *d)) {
            let n = (p.0 + delta(d).0, p.1 + delta(d).1);
            let snag = on_land && matches!(MAPS[g.map].ent(n.0, n.1), Some(Entity::Nook(_, Thing::Snag(_))));
            if (!g.blocked(g.map, n.0, n.1) || h.wet(g.map, n.0, n.1) || snag) && seen.insert(n) {
                let mut v = path.clone();
                v.push(d);
                q.push_back((n, v));
            }
        }
    }
    None
}

/// Walks, swims and pushes out of wherever this is, with nothing but the pad.
fn escape(g: &mut Game) {
    let whence = format!("{} {},{}", g.this_map().name, g.x, g.y);
    let mut tries = 0;
    loop {
        let path = way_out(g).unwrap_or_else(|| panic!("no way out of {whence}"));
        let Some(&d) = path.first() else { return };
        let was = (g.x, g.y);
        // Lean on the pad just long enough to turn, or to set off.
        for _ in 0..12 {
            g.tick(BUTTONS[d as usize]);
            if (g.x, g.y) != was || !g.idle() {
                break;
            }
        }
        for _ in 0..60 {
            g.tick(0);
        }
        if (g.x, g.y) == was {
            assert_eq!(g.dir, d, "{whence}");
            tap(g, Pad::A);
        }
        agree(g);
        tries += 1;
        assert!(tries < 200, "never got out of {whence}: {} {} {}", g.x, g.y, g.debug());
    }
}

#[test]
fn nobody_is_ever_stranded() {
    let mut g = with(&[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]);
    for k in 0..KEEPERS.len() {
        g.flags[k] = true;
    }
    let far = reach(&mut g, &ALL, false);
    let road = road();
    // One tile of every pocket that feet alone can't reach, and a scatter of open water.
    let mut spots: Vec<Spot> = vec![];
    let mut done: HashSet<Spot> = HashSet::new();
    let mut extra: Vec<Spot> = far.iter().filter(|p| !road.contains(p)).copied().collect();
    extra.sort();
    g.cleared = vec![false; N_NOOKS];
    for p in extra {
        if swimmable(p.0, p.1, p.2) {
            if (p.1 * 7 + p.2 * 3) % 19 == 0 {
                spots.push(p);
            }
            continue;
        }
        if g.blocked(p.0, p.1, p.2) || !done.insert(p) {
            continue;
        }
        spots.push(p);
        let mut q = vec![p];
        while let Some(a) = q.pop() {
            for d in 0..4 {
                let n = (a.0, a.1 + delta(d).0, a.2 + delta(d).1);
                if !g.blocked(n.0, n.1, n.2) && done.insert(n) {
                    q.push(n);
                }
            }
        }
    }
    assert!(spots.len() > 40, "{}", spots.len());
    for (i, &p) in spots.iter().enumerate() {
        // Nobody suitable and nothing learned; everybody suitable but worn out; and a story that has hardly begun.
        let mut a = at(p, DOWN, &[DUFFER], &[F_BEACON, F_BEACON + 1, F_BEACON + 2]);
        if carried(&a, p.0, p.1, p.2).is_none() {
            assert_eq!((a.map, a.x, a.y), p, "loaded somewhere else");
        }
        escape(&mut a);
        let mut h = with(&lessons());
        h.party = ABLE
            .iter()
            .map(|&s| {
                let mut k = Kin::new(s, 60);
                k.hp = 0;
                k
            })
            .collect();
        let mut b = ashore(&save_at(&h, p, LEFT));
        escape(&mut b);
        if i % 4 == 0 {
            escape(&mut at(p, UP, &[DUFFER], &[]));
        }
        // Halfway out, save and load, and carry on.
        let mut c = boot(&a.to_save(), 5, 200);
        assert_eq!((c.map, c.x, c.y), (a.map, a.x, a.y));
        escape(&mut c);
        assert!(!c.cut_off());
    }
}

#[test]
fn every_nook_can_be_reached_opened_and_kept() {
    let mut g = with(&lessons());
    for k in 0..KEEPERS.len() {
        g.flags[k] = true;
    }

    // Some doors only open once somebody in the story has been beaten.
    for d in lanternkin::story::duels() {
        g.flags[d.flag] = true;
    }

    // Farwick is lit, and a climb of the Long Watch is under way.
    for f in NIGHT.chain([232]).chain(CROSSING).chain(DESERT) {
        g.flags[f] = true;
    }
    let mut far = reach(&mut g, &ALL, false);
    far.extend(common::voyage::about(&g, TOP_OF_THE_WELL, false));
    let mut ids = HashSet::new();
    let mut used = [0; N_SKILLS];
    for (m, map) in MAPS.iter().enumerate() {
        for e in map.entities {
            let Entity::Nook(id, thing) = e.2 else { continue };
            assert!(id < N_NOOKS && ids.insert(id), "nook {id} is used twice");
            assert_eq!(
                map.rows.iter().flat_map(|r| r.chars()).filter(|c| *c == e.0).count() > 1,
                map.name != "Cinder Hollow" && ROADS.iter().any(|r| r.nook == id),
                "{} {}",
                map.name,
                e.0
            );
            let (x, y) = map.find(e.0).unwrap();
            let sides: Vec<u8> = (0..4).filter(|&d| far.contains(&(m, x - delta(d).0, y - delta(d).1))).collect();
            let near = |d: &u8| (m, x - delta(*d).0, y - delta(*d).1);
            let d = *sides
                .iter()
                .find(|d| !swimmable(m, near(d).1, near(d).2))
                .or(sides.first())
                .unwrap_or_else(|| panic!("{} nook {id} can't be reached", map.name));
            // A treasure can be right behind its snag.
            let mut h = with(&lessons());
            for n in 0..3 {
                h.cleared[flags::nooks::skills::TAUGHT + n] = true;
            }
            if up_the_watch(m) {
                for f in NIGHT {
                    h.flags[f] = true;
                }
            }
            h.party = ABLE.iter().map(|&s| Kin::new(s, 60)).collect();
            if let Some(Entity::Nook(i, _)) = map.ent(near(&d).1, near(&d).2) {
                h.cleared[*i] = true;
            }
            let mut a = boot(&save_at(&h, near(&d), d), 5, 200);
            let had = (a.bag, a.charms);
            tap(&mut a, Pad::A);
            agree(&mut a);
            assert!(a.cleared[id], "{} nook {id} stayed shut", map.name);
            match thing {
                Thing::Snag(k) => {
                    used[k] += 1;
                    assert_eq!((a.bag, a.charms), had);
                    assert!(!a.blocked(m, x, y));
                }
                Thing::Find(l) => {
                    for p in l {
                        match *p {
                            Prize::Item(i, n) => {
                                assert!(a.bag[i] >= had.0[i] + n || a.bag[i] >= 99, "{} nook {id}", map.name)
                            }
                            Prize::Charm(c) => assert!(a.charms[c as usize] > had.1[c as usize]),
                        }
                    }
                }
            }
            // Once and for all: it is still open, and pays nothing, after loading.
            let mut b = boot(&a.to_save(), 5, 200);
            assert_eq!(b.cleared, a.cleared);
            tap(&mut b, Pad::A);
            agree(&mut b);
            assert_eq!((b.bag, b.charms), (a.bag, a.charms));
        }
    }
    for k in [PRUNE, SHINE, CRUMBLE] {
        assert!(used[k] >= 3, "{} opens only {}", SKILLS[k].name, used[k]);
    }
}

#[test]
fn obstacles_explain_themselves() {
    // The brambles on Fernway, from the road.
    let (m, x, y) = (FERN, 14, 8);
    assert_eq!(MAPS[m].raw(15, 8), 'd');
    for (team, flags) in [(vec![DUFFER], vec![]), (ABLE.to_vec(), vec![]), (vec![DUFFER], lessons())] {
        let mut g = at((m, x, y), RIGHT, &team, &flags);
        tap(&mut g, Pad::A);
        assert!(g.debug().contains("dialog true"));
        say_nothing_happens(&mut g);
    }

    // Saying no leaves it be.
    let mut g = at((m, x, y), RIGHT, &ABLE, &lessons());
    tap(&mut g, Pad::A);
    for _ in 0..200 {
        tap(&mut g, Pad::B);
        if g.idle() {
            break;
        }
    }
    assert!(g.idle() && !g.cleared[2]);
    // Water says nothing until somebody has taught you, and never while the Hush lies on it.
    let mut g = at((SHORE, 16, 14), DOWN, &ABLE, &[F_BEACON, F_BEACON + 1, F_SKILL + SWIM]);
    assert!(swimmable(SHORE, 16, 15) || !g.blocked(SHORE, 16, 15));
    while !swimmable(g.map, g.x, g.y + 1) {
        let y = g.y;
        run(&mut g, Pad::DOWN, 10);
        run(&mut g, 0, 60);
        assert!(g.y > y);
    }
    tap(&mut g, Pad::A);
    say_nothing_happens(&mut g);
    assert!(!g.afloat());
    g.flags[F_BEACON + 2] = true;
    tap(&mut g, Pad::A);
    agree(&mut g);
    assert!(g.afloat());
}

#[test]
fn a_swimmer_can_save_reload_and_change_kin_on_the_water() {
    let g = at((SHORE, 20, 20), RIGHT, &ABLE, &lessons());
    assert!(g.afloat());
    for team in [vec![DUFFER], vec![11, 5], vec![DUFFER, 11]] {
        let mut h = with(&lessons());
        h.party = team.iter().map(|&s| Kin::new(s, 60)).collect();
        let mut a = boot(&save_at(&h, (SHORE, 20, 20), RIGHT), 5, 200);
        a.drawing = true;
        for b in [Pad::RIGHT, Pad::UP, Pad::DOWN, Pad::LEFT] {
            for _ in 0..10 {
                a.tick(b);
            }
            for _ in 0..30 {
                a.tick(0);
            }
            agree(&mut a);
            assert!(a.afloat());
        }
        let b = boot(&a.to_save(), 5, 200);
        assert_eq!((b.map, b.x, b.y), (a.map, a.x, a.y));
    }
    assert!(!g.drawing);
}

#[test]
fn old_saves_load_where_they_were() {
    let mut h = with(&[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]);
    h.party = vec![Kin::new(DUFFER, 20)];
    let old: String = h.to_save().lines().filter(|l| !l.starts_with("cleared")).map(|l| format!("{l}\n")).collect();
    let text = include_str!("old_ground.txt");
    let (mut m, mut y, mut n) = (0, 0, 0);
    for l in text.lines() {
        if l.starts_with("= ") {
            if n > 0 {
                m += 1;
            }
            y = 0;
            n += 1;
            continue;
        }
        // A puzzle room has always put you back at its door.
        if MAPS[m].entities.iter().any(|e| matches!(e.2, Entity::Piece(_))) {
            continue;
        }
        for (x, c) in l.chars().enumerate() {
            if c == '.' {
                let s = moved(&old, m, x as i32, y as i32, 1);
                if (x + y * 3) % 11 != 0 {
                    continue;
                }
                let g = boot(&s, 5, 200);
                assert_eq!((g.map, g.x, g.y), (m, x as i32, y as i32));
                assert!(!g.cleared[..ROADS[0].nook].iter().any(|c| *c) && !g.knows(PRUNE));
            }
        }
        y += 1;
    }
    assert_eq!(m + 1, n);
}

// ------------------------------------------------------------ flying
#[test]
fn flying_only_goes_where_you_have_been() {
    for (m, _) in VILLAGES {
        let l = landing(m).unwrap();
        // The landing is by the hearth, on open ground, and never beyond where feet had been on arriving there.
        for flags in stages() {
            let mut g = with(&flags);
            let foot = reach(&mut g, &[], false);
            if foot.iter().any(|p| p.0 == m) {
                assert!(foot.contains(&(m, l.0, l.1)), "{}: {flags:?}", MAPS[m].name);
            }
        }
        assert!(MAPS[m].ent(l.0, l.1).is_none() && open_sky(m));
    }
    let fly = |from: Spot, team: &[u16], flags: &[usize], to: usize, been: bool| -> bool {
        let mut g = at(from, DOWN, team, flags);
        g.been = vec![false; MAPS.len()];
        g.been[to] = been;
        g.fly_to(to);
        agree(&mut g);
        if g.map == to && to != from.0 {
            let l = landing(to).unwrap();
            assert_eq!((g.x, g.y), l);
            assert!(!g.cut_off());
            let b = boot(&g.to_save(), 5, 200);
            assert_eq!((b.map, b.x, b.y), (to, l.0, l.1));
            return true;
        }
        assert_eq!((g.map, g.x, g.y), from);
        false
    };
    let all = lessons();
    let field = (DOWNS, 10, 10);
    let field = (0..200)
        .map(|i| (field.0, 3 + i % 20, 3 + i / 20))
        .find(|p| {
            !with(&all).blocked(p.0, p.1, p.2) && MAPS[p.0].tile(p.1, p.2) == '.' && MAPS[p.0].ent(p.1, p.2).is_none()
        })
        .unwrap();
    for (m, _) in VILLAGES {
        assert_eq!(fly(field, &ABLE, &all, m, true), !overseas(field.0, m), "{}", MAPS[m].name);
        assert!(!fly(field, &ABLE, &all, m, false));
    }
    assert!(!fly(field, &[DUFFER], &all, MOSS, true), "nobody to carry you");
    assert!(!fly(field, &ABLE, &[F_BEACON, F_BEACON + 1], MOSS, true), "not learned");
    assert!(!fly((SHORE, 20, 20), &ABLE, &all, MOSS, true), "from the water");
    for (m, map) in MAPS.iter().enumerate() {
        if !VILLAGES.iter().any(|v| v.0 == m) {
            assert!(!fly(field, &ABLE, &all, m, true) || m == field.0, "landed on {}", map.name);
        }
        let roofed = matches!(map.biome, Biome::Indoor | Biome::Cave | Biome::Buried | Biome::Deep | Biome::Tower)
            || map.entities.iter().any(|e| matches!(e.2, Entity::Piece(_)));
        assert_eq!(open_sky(m), !roofed);
        let g = with(&all);
        // Whoever loads a game deep inside a legend's lair wakes up by its door.
        let moved = |x, y| {
            lanternkin::story::legends_a::legends()
                .any(|l| l.lair == m && (l.room[0]..=l.room[2]).contains(&x) && (l.room[1]..=l.room[3]).contains(&y))
        };
        let Some(p) = (0..map.h())
            .flat_map(|y| (0..map.w()).map(move |x| (m, x, y)))
            .find(|p| !g.blocked(p.0, p.1, p.2) && map.ent(p.1, p.2).is_none() && !moved(p.1, p.2))
        else {
            continue;
        };
        if m == MOSS {
            continue;
        }
        // Look out for keepers: an old one may want a match first.
        let mut flags = all.clone();
        flags.extend(0..KEEPERS.len());
        if up_the_watch(m) {
            flags.extend(NIGHT);
        }
        // Not over the sea either, and not from the middle of the rigging.
        let free = !roofed && !overseas(m, MOSS) && m != CANDLE;
        assert_eq!(fly(p, &ABLE, &flags, MOSS, true), free, "taking off from {}", map.name);
        if in_solmark(m) {
            assert_eq!(fly(p, &ABLE, &flags, DIMHAVEN, true), !roofed && m != DIMHAVEN, "home from {}", map.name);
        }
    }

    // A worn-out flyer stays put.
    let mut g = at(field, DOWN, &[11, DUFFER], &all);
    g.been = vec![true; MAPS.len()];
    g.party[0].hp = 0;
    g.fly_to(MOSS);
    agree(&mut g);
    assert_eq!(g.map, field.0);
}

#[test]
fn a_flight_from_the_pad_and_a_reload_in_the_air() {
    let mut g = at((FELL, 5, 15), DOWN, &ABLE, &lessons());
    g.been = vec![true; MAPS.len()];
    g.drawing = true;
    let before = g.to_save();
    tap(&mut g, Pad::START);
    for _ in 0..6 {
        tap(&mut g, Pad::DOWN);
    }
    tap(&mut g, Pad::A);
    run(&mut g, 0, 10);
    tap(&mut g, Pad::LEFT);
    run(&mut g, 0, 20);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 90);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 40);
    // In the air nothing has moved yet, so closing the game here loses nothing.
    assert_eq!(g.map, FELL);
    assert_eq!(boot(&g.to_save(), 5, 200).map, FELL);
    run(&mut g, 0, 400);
    assert!(g.idle() && g.map == KILN, "{}", g.debug());
    assert_eq!(
        g.to_save().lines().filter(|l| l.starts_with("party")).collect::<Vec<_>>(),
        before.lines().filter(|l| l.starts_with("party")).collect::<Vec<_>>(),
        "a skill cost a kin something"
    );
}

// ------------------------------------------------------------ lessons and suitability
#[test]
fn every_lesson_is_given_once_and_never_too_late() {
    for l in &LESSONS {
        assert!(matches!(
            MAPS[l.map].ent(MAPS[l.map].find(l.who).unwrap().0, MAPS[l.map].find(l.who).unwrap().1),
            Some(Entity::Npc(..))
        ));
        let (x, y) = MAPS[l.map].find(l.who).unwrap();
        let h = with(&[F_START]);
        let d = (0..4).find(|&d| !h.blocked(l.map, x - delta(d).0, y - delta(d).1)).unwrap();
        let p = (l.map, x - delta(d).0, y - delta(d).1);
        // Just after the beacon, and long after the end.
        for flags in [vec![l.after], vec![F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]] {
            let mut g = at(p, d, &[DUFFER], &flags);
            tap(&mut g, Pad::A);
            agree(&mut g);
            assert!(g.knows(l.skill) && boot(&g.to_save(), 5, 200).knows(l.skill));
            tap(&mut g, Pad::A);
            say_nothing_happens(&mut g);
        }
        let mut g = at(p, d, &[DUFFER], &[]);
        tap(&mut g, Pad::A);
        agree(&mut g);
        assert!(!g.knows(l.skill), "taught before the beacon");
    }
}

#[test]
fn skills_suit_the_kin_that_have_them() {
    let share = |k: usize| (0..SPECIES.len()).filter(|&s| suits(s, k)).count() * 100 / SPECIES.len();
    for k in ALL {
        assert!((15..60).contains(&share(k)), "{}: {}%", SKILLS[k].name, share(k));
    }
    for (s, sp) in SPECIES.iter().enumerate() {
        let is = |t| sp.types().contains(&t);
        assert!(!is(Ty::Moss) || suits(s, PRUNE), "{}", sp.name);
        assert!(!is(Ty::Stone) || suits(s, CRUMBLE), "{}", sp.name);
        assert!(!is(Ty::Glow) || suits(s, SHINE), "{}", sp.name);
        assert!(!is(Ty::Tide) || is(Ty::Ember) || suits(s, SWIM), "{}", sp.name);
        // These two are fish first and flames second.
        assert!(
            !is(Ty::Ember) || !suits(s, SWIM) || ["Firefry", "Lanternfin"].contains(&sp.name),
            "{} would go out",
            sp.name
        );
    }
    let of = |n: &str| skills_of(SPECIES.iter().position(|s| s.name == n).unwrap());
    assert_eq!(of("Galemantle"), [FLY, SWIM]);
    assert_eq!(of("Calderwyrm"), [SHINE, CRUMBLE]);
    assert_eq!(of("Otterly"), [CRUMBLE, SWIM]);
    assert!(skills_of(DUFFER as usize).is_empty());
    assert!(ALL.iter().all(|&k| ABLE.iter().any(|&s| suits(s as usize, k))));
}

#[test]
fn water_is_home_to_water_kin() {
    for (i, w) in WATERS.iter().enumerate() {
        let map = &MAPS[w.0];
        assert!(!WATERS[..i].iter().any(|o| o.0 == w.0) && map.rows.iter().any(|r| r.contains('~')), "{}", map.name);
        if w.1.is_empty() {
            continue;
        }
        let (lo, hi) = map.lvls;
        assert!(lo > 0);
        for &(sp, n) in w.1 {
            assert!(n > 0 && suits(sp, SWIM), "{} can't swim", SPECIES[sp].name);
            // Nobody met here should still be a youngster by rights.
            for s in SPECIES.iter() {
                if let Some((l, to)) = s.evo {
                    if to as usize == sp {
                        assert!(hi + 3 >= l, "{} at {hi} on {}, but it grows up at {l}", SPECIES[sp].name, map.name);
                    }
                }
            }
        }
    }

    // They do turn up, one at a time, as strong as the kin ashore.
    let mut g = at((SHORE, 20, 20), RIGHT, &ABLE, &lessons());
    let mut met = 0;
    for i in 0..600 {
        run(&mut g, if i % 2 == 0 { Pad::LEFT } else { Pad::RIGHT }, 14);
        run(&mut g, 0, 40);
        if let Some(a) = g.arena() {
            met += 1;
            let _ = a;
        }
        agree(&mut g);
        if met == 4 {
            break;
        }
    }
    assert_eq!(met, 4);
}

#[test]
fn words_fit_and_can_be_printed() {
    let ok = |s: &str| assert!(s.chars().all(|c| c == '\n' || has_glyph(c)), "{s}");
    for s in &SKILLS {
        ok(s.name);
        ok(s.who);
        ok(s.how);
    }
    for l in &LESSONS {
        ok(l.says);
    }
    let known = with(&lessons());
    for s in 0..SPECIES.len() {
        let row = skills_of(s).iter().map(|&k| SKILLS[k].name).collect::<Vec<_>>().join(", ");
        assert!(text_w(&row) <= 133, "{}: {row}", SPECIES[s].name);
        for g in [&known, &with(&[])] {
            let (a, b) = skills::art::about(s, &g.flags);
            ok(a);
            ok(b);
            assert!(text_w(a) <= 284 && text_w(b) <= 284, "{a} / {b}");
        }
        for (m, _) in VILLAGES {
            assert!(text_w(&format!("{} carries you to {}.", SPECIES[s].name, MAPS[m].name)) <= 296);
        }
    }
}

/// Random buttons with every skill to hand never end up inside a hedge or anywhere without a way out.
#[test]
fn mashing_about_stays_on_solid_ground() {
    for (i, w) in WATERS.iter().enumerate() {
        let mut flags = lessons();
        flags.extend(0..KEEPERS.len());
        flags.extend(CROSSING.into_iter().chain(DESERT));
        let mut g = with(&flags);
        let far = reach(&mut g, &ALL, false);
        let mut p: Vec<Spot> = far.into_iter().filter(|p| p.0 == w.0 && swimmable(p.0, p.1, p.2)).collect();
        p.sort();
        let mut g = at(p[p.len() / 2], DOWN, &ABLE, &flags);
        g.been = vec![true; MAPS.len()];
        let mut r = Rng(77 + i as u64);
        for n in 0..1500 {
            let b =
                [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::A, Pad::A, Pad::B, Pad::START][r.below(8) as usize];
            g.drawing = n % 40 == 0;
            run(&mut g, b, 1 + r.below(30) as usize);
            run(&mut g, 0, 1 + r.below(8) as usize);
            if g.idle() {
                assert!(stands(g.map, g.x, g.y), "{} {},{}", g.this_map().name, g.x, g.y);
                if n % 10 == 0 {
                    assert!(way_out(&g).is_some(), "{} {},{}", g.this_map().name, g.x, g.y);
                }
            }
        }
    }
}
