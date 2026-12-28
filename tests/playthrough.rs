//! A bot plays the real game through its buttons only: walking, talking, fighting, to the credits.
mod common;

use common::{moved, resume, BUTTONS};
use lanternkin::{
    battle::*,
    data::*,
    features::skills::*,
    game::*,
    story::{self, DELUXE},
    world::maps::*,
};
use std::collections::{HashMap, VecDeque};

struct Bot {
    g: Game,
    frames: u64,
    log: Vec<String>,
    losses: u32,
    flip: bool,
    used: Vec<usize>,
    lent: usize,
    detour: u64,
}

/// Pick the next button for the battle screen: steer to the strongest affordable move. Like most people, the bot offers
/// a lantern to a tired wild kin while there is room beside it.
fn fight(a: &lanternkin::battle::arena::Arena, lanterns: i32) -> u16 {
    let steer = |cur: usize, to: usize, cols: usize| {
        if cur == to {
            Pad::A
        } else if cur / cols < to / cols && cur % cols > to % cols {
            Pad::LEFT
        } else if cur / cols < to / cols {
            Pad::DOWN
        } else if cur / cols > to / cols {
            Pad::UP
        } else if cur < to {
            Pad::RIGHT
        } else {
            Pad::LEFT
        }
    };
    let place = a.whose();
    let k = a.battle.kin(place);
    let befriend = a.battle.foe == Foe::Wild
        && lanterns > 0
        && a.battle.mine.len() < 4
        && a.battle.kin(1).hp * 2 <= a.battle.kin(1).max_hp();
    match a.screen() {
        // After a fall: on to who is next.
        (6, _) => Pad::B,
        (0, _) => Pad::A,
        (1, c) => steer(c, if befriend { 2 } else { 0 }, 3),
        (4, c) if befriend => {
            if c == LANTERN {
                Pad::A
            } else {
                Pad::DOWN
            }
        }
        (2, c) => {
            let best = (0..k.moves.len())
                .filter(|&i| a.battle.affordable(place, i))
                .max_by_key(|&i| (a.battle.estimate(place, &MOVES[k.moves[i] as usize]) * 10.0) as i32);
            steer(c, best.unwrap(), 2)
        }
        (3, c) => {
            if a.battle.may_step_in(c) {
                Pad::A
            } else {
                Pad::DOWN
            }
        }
        // Whichever of a pair it points at will do.
        (5, _) => Pad::A,
        _ => Pad::B,
    }
}

impl Bot {
    /// The apprentices of the trial in this village, one after another. The puzzles between them have tests of their
    /// own. False if one of them won, or the team wants a rest first.
    fn tapers(&mut self) -> bool {
        let Some(&Entity::Keeper(warden, _)) =
            MAPS[self.g.map].entities.iter().map(|e| &e.2).find(|e| matches!(e, Entity::Keeper(2 | 5 | 8, _)))
        else {
            return true;
        };
        let m = self.g.map;
        for &f in story::tapers(warden) {
            if self.g.flags[f] {
                continue;
            }
            if self.g.party.iter().any(|k| k.hp * 5 < k.max_hp() * 3) {
                return false;
            }
            self.g.duel(f);
            self.settle();
            if !self.g.flags[f] || self.g.map != m {
                return false;
            }
            self.log.push(format!("taper {f} lvl {} t={}m", self.g.party[0].level, self.frames / 3600));
        }
        true
    }

    fn t(&mut self, b: u16) {
        self.g.tick(b);
        self.frames += 1;
        assert!(
            self.frames < 1_500_000,
            "stuck: {:#?}\n{} at {} {},{}",
            self.log,
            self.g.debug(),
            self.g.this_map().name,
            self.g.x,
            self.g.y
        );
    }

    /// Mash A until the overworld is ready for input. In battle that means attacking with the remembered move.
    fn settle(&mut self) {
        let mut party = self.g.party.iter().map(|k| k.level).max().unwrap_or(0);
        while !self.g.idle() {
            self.flip = !self.flip;
            let b = if self.flip { Pad::A } else { 0 };
            let b = if self.g.in_world() && !self.g.debug().starts_with("menus 0") {
                Pad::B
            } else {
                b
            };
            let b = if self.flip {
                self.g.arena().map_or(b, |a| fight(a, self.g.bag[LANTERN]))
            } else {
                0
            };
            self.t(b);
        }
        self.t(0);
        let now = self.g.party.iter().map(|k| k.level).max().unwrap_or(0);
        if now > party {
            party = now;
            self.log.push(format!("lvl {party}"));
        }
    }

    fn path(&self, m: usize, goal: impl Fn(i32, i32) -> bool) -> Option<Vec<u8>> {
        let start = (self.g.x, self.g.y);
        let mut from: HashMap<(i32, i32), ((i32, i32), u8)> = HashMap::new();
        let mut q = VecDeque::from([start]);
        while let Some(p) = q.pop_front() {
            if goal(p.0, p.1) && p != start {
                let (mut v, mut c) = (vec![], p);
                while c != start {
                    let (b, d) = from[&c];
                    v.push(d);
                    c = b;
                }
                v.reverse();
                return Some(v);
            }
            if p != start && matches!(MAPS[m].ent(p.0, p.1), Some(Entity::Warp(..))) {
                continue;
            }
            for d in 0..4u8 {
                let (dx, dy) = delta(d);
                let n = (p.0 + dx, p.1 + dy);
                if n != start && !from.contains_key(&n) && !self.g.blocked(m, n.0, n.1) {
                    from.insert(n, (p, d));
                    q.push_back(n);
                }
            }
        }
        None
    }

    fn step(&mut self, d: u8) {
        let at = (self.g.map, self.g.x, self.g.y);
        for _ in 0..200 {
            self.t(BUTTONS[d as usize] | Pad::B);
            if (self.g.map, self.g.x, self.g.y) != at || !self.g.idle() {
                break;
            }
        }
        self.settle();
    }

    /// Walk to a tile next to marker `c` and interact, or onto it if it is a warp. False if we were carried off.
    fn visit(&mut self, c: char) -> bool {
        let m = self.g.map;
        let (tx, ty) = MAPS[m].find(c).unwrap();
        let warp = matches!(MAPS[m].ent(tx, ty), Some(Entity::Warp(..)));
        let counter = matches!(MAPS[m].ent(tx, ty), Some(Entity::Shop(_)));
        loop {
            if self.g.map != m {
                return warp;
            }
            let near = |x: i32, y: i32| {
                if warp {
                    MAPS[m].raw(x, y) == c
                } else if counter {
                    (x, y) == (tx, ty + 2)
                } else {
                    (0..4u8).any(|d| {
                        let q = delta(d);
                        MAPS[m].raw(x + q.0, y + q.1) == c
                    })
                }
            };
            if !warp && near(self.g.x, self.g.y) {
                break;
            }
            let p = self.path(m, near).unwrap_or_else(|| {
                panic!("no path to {c} on {} from {},{}\n{:#?}", MAPS[m].name, self.g.x, self.g.y, self.log)
            });
            self.step(p[0]);
        }
        if let Some(Entity::Keeper(k, _)) = MAPS[m].ent(tx, ty) {
            if self.g.here(m, tx, ty).is_none() && !self.g.flags[*k] {
                self.catch_up_with(*k);
                return true;
            }
        }
        let (tx, ty) = if counter {
            (tx, ty)
        } else {
            (0..4u8)
                .map(delta)
                .map(|q| (self.g.x + q.0, self.g.y + q.1))
                .find(|q| MAPS[m].raw(q.0, q.1) == c)
                .unwrap()
        };
        let (dx, dy) = (tx - self.g.x, ty - self.g.y);
        let d = if dy < 0 {
            UP
        } else if dy > 0 {
            DOWN
        } else if dx < 0 {
            LEFT
        } else {
            RIGHT
        };
        for _ in 0..3 {
            if self.g.dir != d {
                self.t(BUTTONS[d as usize]);
                self.settle();
            }
        }
        self.t(0);
        self.t(Pad::A);
        self.settle();
        true
    }

    /// Waits beside the post of a keeper who paces up and down, and speaks to them as soon as they pass.
    fn catch_up_with(&mut self, keeper: usize) {
        let (m, x, y) = (self.g.map, self.g.x, self.g.y);
        for _ in 0..5000 {
            if self.g.flags[keeper] || self.g.map != m {
                return;
            }
            let beside = (0..4u8).find(|&d| {
                let (dx, dy) = delta(d);
                matches!(self.g.here(m, x + dx, y + dy), Some(Entity::Keeper(k, _)) if *k == keeper)
            });
            match beside {
                Some(d) if self.g.dir != d => self.t(BUTTONS[d as usize]),
                Some(_) => self.t(Pad::A),
                None => self.t(0),
            }
            self.settle();
        }
        panic!("{} never came past", KEEPERS[keeper].name);
    }

    /// The way there on foot, or with skills if something is across the road: walks up to it, asks a kin, and goes on.
    /// Returns where to go instead if there is nobody to ask: a hearth for a tired helper, or somebody with one to
    /// spare.
    fn open_road(&mut self, c: char) -> Option<char> {
        let m = self.g.map;
        if self
            .path(m, |x, y| {
                MAPS[m].raw(x, y) == c
                    || (0..4u8).any(|d| {
                        MAPS[m].raw(x + delta(d).0, y + delta(d).1) == c
                            && !matches!(MAPS[m].ent(x + delta(d).0, y + delta(d).1), Some(Entity::Warp(..)))
                    })
            })
            .is_some()
        {
            return None;
        }
        let gap = m == MARSH;
        let skill = if gap {
            SWIM
        } else {
            ROADS
                .iter()
                .find(|r| r.map == m && !self.g.cleared[r.nook])
                .unwrap_or_else(|| panic!("no road to {c} on {}: {:#?}", MAPS[m].name, self.log))
                .skill
        };
        match self.g.helper(skill) {
            Ok(_) => {}
            Err(Some(_)) => {
                self.log.push(format!("resting a helper for {}", SKILLS[skill].name));
                return Some('H');
            }
            Err(None) => {
                self.log.push(format!("fetching a helper for {}", SKILLS[skill].name));
                return Some('?');
            }
        }
        if gap {
            // Up to the last plank, onto the water, and across to the winch.
            let p = self.path(m, |x, y| self.g.wet(m, x, y - 1) && (x, y) == (12, 11)).unwrap_or_default();
            for d in p {
                self.step(d);
                if self.g.map != m {
                    return None;
                }
            }
            assert_eq!((self.g.x, self.g.y), (12, 11));
            let mut n = 0;
            while self.g.y > 8 {
                if self.g.map != m {
                    return None;
                }
                if self.g.dir != UP {
                    self.t(BUTTONS[UP as usize]);
                    self.settle();
                }
                if self.g.afloat() {
                    self.step(UP);
                } else {
                    self.t(0);
                    self.t(Pad::A);
                    self.settle();
                }
                n += 1;
                assert!(n < 60, "never got across: {},{} {}", self.g.x, self.g.y, self.g.debug());
            }
            self.used.push(skill);
            self.visit('M');
            assert!(!self.g.flags[F_GAP]);
        } else {
            self.visit('X');
            assert!(
                ROADS.iter().filter(|r| r.map == m).all(|r| self.g.cleared[r.nook]),
                "{} is still shut",
                MAPS[m].name
            );
            self.used.push(skill);
        }
        self.log.push(format!("{} on {} t={}m", SKILLS[skill].name, MAPS[m].name, self.frames / 3600));
        None
    }

    /// Whether anyone on the team is below this level. Kin that somebody lent are along to swim or shine, and nobody
    /// trains them.
    fn low(&mut self, lvl: u8) -> bool {
        self.g.party.sort_by_key(|k| std::cmp::Reverse(k.level));
        self.g.party.iter().take(self.team()).any(|k| k.level < lvl)
    }

    fn team(&self) -> usize {
        (self.g.party.len() - self.lent.min(self.g.party.len() - 1)).max(1)
    }

    /// Pace about in the grass until the team has reached `lvl`, its weakest in front, resting by hand when hurt.
    fn train(&mut self, lvl: u8) {
        let m = self.g.map;
        while self.low(lvl) && self.g.map == m {
            let n = self.team();
            self.g.party[..n].reverse();
            if self.g.party.iter().any(|k| k.hp * 5 < k.max_hp() * 2) {
                return;
            }
            let p = self
                .path(m, |x, y| wild_tile(MAPS[m].tile(x, y)) && !matches!(MAPS[m].ent(x, y), Some(Entity::Warp(..))));
            self.step(p.expect("grass")[0]);
        }
    }
}

/// A new game up to the first kin and the first word after.
fn play_to_first(starter: char) -> Bot {
    let mut b = Bot {
        g: Game::new(7, None),
        frames: 0,
        log: vec![],
        losses: 0,
        flip: false,
        used: vec![],
        lent: 0,
        detour: 0,
    };
    b.g.drawing = false;
    for _ in 0..30 {
        b.t(0);
    }
    b.t(Pad::A);
    b.settle();
    b.visit('2');
    b.visit(starter);
    b
}

fn play(starter: char, seed: u64) -> Bot {
    let mut b = Bot {
        g: Game::new(seed, None),
        frames: 0,
        log: vec![],
        losses: 0,
        flip: false,
        used: vec![],
        lent: 0,
        detour: 0,
    };
    b.g.drawing = false;
    for _ in 0..30 {
        b.t(0);
    }
    b.t(Pad::A);
    b.settle();
    // World route: (map, marker to use next). The bot replans from wherever it wakes up.
    let route: &[(usize, &[char], char)] = &[(WICK, &[], '2'), (LODGE, &[], starter)];
    for (m, _, c) in route {
        assert_eq!(b.g.map, *m);
        assert!(b.visit(*c));
    }
    assert_eq!(b.g.party.len(), 1);
    assert!(b.visit('1'));
    let (mut last_home, mut target) = (0u32, 0u8);
    while !b.g.flags[F_END] {
        let f = |i: usize| b.g.flags[i];
        let stage = (0..3).filter(|i| f(F_BEACON + i)).count();
        let need = [10u8, 17, 22, 26][stage] + target.min(8);
        b.g.party.sort_by_key(|k| std::cmp::Reverse(k.level));
        let hurt = b.g.party.iter().any(|k| k.hp * 5 < k.max_hp() * 2);
        let low = b.low(need);
        let before = b.g.flags.iter().filter(|x| **x).count();
        let m = b.g.map;
        // Nearest grass route and hearth for each stage of the story.
        let go = match (stage, m) {
            (_, LODGE) => {
                b.visit('2');
                b.g.party.iter_mut().for_each(|k| k.heal_full());
                '1'
            }
            (_, COTTAGE) => '1',
            (_, HMOSS | HKILN | HSALT) => {
                b.visit('2');
                '1'
            }
            (_, WICK) => {
                if hurt {
                    '2'
                } else {
                    '1'
                }
            }
            (0, FERN) => {
                if hurt {
                    '2'
                } else if low {
                    b.train(need);
                    continue;
                } else {
                    '2'
                }
            }
            (0, MOSS) => {
                if hurt {
                    '2'
                } else if low {
                    '1'
                } else {
                    '4'
                }
            }
            (_, FERN) => '2',
            (_, MOSS) => {
                if hurt {
                    '2'
                } else {
                    '3'
                }
            }
            (1, CAVE) => {
                if hurt {
                    '2'
                } else if low {
                    b.train(need);
                    continue;
                } else {
                    '2'
                }
            }
            (1, KILN) => {
                if hurt {
                    '2'
                } else if low {
                    '1'
                } else {
                    '4'
                }
            }
            (_, CAVE) => '2',
            (_, KILN) => {
                if hurt {
                    '2'
                } else {
                    '3'
                }
            }
            (2, SHORE) => {
                if hurt {
                    '2'
                } else if low {
                    b.train(need);
                    continue;
                } else {
                    '2'
                }
            }
            (2, SALT) => {
                if hurt {
                    '2'
                } else if low {
                    '1'
                } else {
                    '4'
                }
            }
            (_, SHORE) => '2',
            (_, SALT) => {
                if hurt {
                    '2'
                } else {
                    '3'
                }
            }
            (_, MARSH) => {
                if hurt {
                    '1'
                } else if low {
                    b.train(need);
                    continue;
                } else {
                    '2'
                }
            }
            (_, TALLOW) => {
                if hurt {
                    '1'
                } else {
                    '3'
                }
            }
            x => panic!("no plan for {x:?}"),
        };
        let (since, used) = (b.frames, b.used.len());
        // Whatever stands across the road is dealt with the way a player would. Its teacher lives in the same village,
        // or the last one, and the way back there is always open.
        let wanted = go;
        let mut go = go;
        if !b.g.flags[F_BEACON] || matches!(m, WICK | LODGE | COTTAGE | HMOSS | HKILN | HSALT) {
        } else {
            match b.open_road(go) {
                None => {}
                Some(need) => {
                    let skill = if m == MARSH { SWIM } else { ROADS.iter().find(|r| r.map == m).unwrap().skill };
                    let l = LESSONS.iter().find(|l| l.skill == skill).unwrap();
                    if l.map != m {
                        let back = MAPS[m]
                            .entities
                            .iter()
                            .find(|e| matches!(e.2, Entity::Warp(to, ..) if to == l.map))
                            .unwrap()
                            .0;
                        b.visit(back);
                    }
                    go = if need == '?' { l.who } else { '2' };
                    if b.g.map != l.map {
                        continue;
                    }
                }
            }
        }
        if b.g.map != m && !MAPS[b.g.map].entities.iter().any(|e| e.0 == go) {
            continue;
        }
        let fetching = go != wanted;
        let (had, on) = (b.g.party.len(), b.g.map);
        if go == '4' && !b.tapers() {
            if b.g.map == on {
                b.visit('2');
                if b.g.map != on {
                    b.settle();
                }
            } else {
                b.losses += 1;
                target = target.saturating_add(1);
                b.log.push(format!("lost to an apprentice at {}", MAPS[on].name));
            }
            continue;
        }
        b.visit(go);
        if LESSONS.iter().any(|l| l.map == on && l.who == go) {
            b.lent += b.g.party.len() - had;
        }
        if fetching || b.used.len() > used {
            b.detour += b.frames - since;
        }
        let after = b.g.flags.iter().filter(|x| **x).count();
        if after > before {
            b.log.push(format!(
                "{} flags at {} lvl {} t={}m",
                after,
                MAPS[m].name,
                b.g.party[0].level,
                b.frames / 3600
            ));
            target = 0;
        } else if "43".contains(go)
            && matches!(m, MOSS | KILN | SALT | TALLOW)
            && b.g.map != m
            && !MAPS[m].entities.iter().any(|e| e.0 == go && matches!(e.2, Entity::Warp(to, ..) if to == b.g.map))
            || last_home > 3
        {
            b.losses += 1;
            target = target.saturating_add(1);
            last_home = 0;
            b.log.push(format!("lost at {}", MAPS[m].name));
        } else {
            last_home = 0;
        }
    }
    b.settle();
    // The way there can't be walked any more: every skill the road asks for was really used.
    assert_eq!(b.used, [PRUNE, SHINE, CRUMBLE, SWIM], "{:#?}", b.log);
    assert!((0..N_SKILLS).all(|k| b.g.knows(k)));
    b
}

fn finishes(s: char, seed: u64) {
    let b = play(s, seed);
    eprintln!(
        "starter {s}: {} min, {} losses, {} s at or because of what stood across the road, party {:?}, coins {}",
        b.frames / 3600,
        b.losses,
        b.detour / 60,
        b.g.party.iter().map(|k| (k.name(), k.level)).collect::<Vec<_>>(),
        b.g.coins
    );
    for l in &b.log {
        eprintln!("   {l}");
    }
    assert!(b.g.party.iter().chain(&b.g.lodge).any(|k| k.name() == "Dawnhart"));
    let s = b.g.to_save();
    assert_eq!(Game::new(1, Some(&s)).to_save(), s);
}

#[test]
fn cobbin_can_finish() {
    finishes('3', 40)
}

#[test]
fn crickle_can_finish() {
    finishes('4', 41)
}

#[test]
fn tuffet_can_finish() {
    finishes('5', 42)
}

fn mash(seed: u64) {
    {
        let mut r = Rng(seed * 7919 + 3);
        let mut g = Game::new(seed + 1, None);
        let mut b = 0;
        for i in 0..20_000u32 {
            if i % 7 == 0 {
                b = if r.pct(35) { 0 } else { 1 << r.below(8) }
            }
            if i == 3000 && g.party.is_empty() {
                g.party = vec![Kin::new(0, 12), Kin::new(12, 5)];
                g.flags[F_START] = true;
                for k in 0..6 {
                    g.bag[k] = 9;
                }
            }
            g.tick(b);
        }
    }
}

#[test]
fn mash_0() {
    mash(0)
}

#[test]
fn mash_1() {
    mash(1)
}

#[test]
fn mash_2() {
    mash(2)
}

#[test]
fn mash_3() {
    mash(3)
}

#[test]
fn bad_saves_are_rejected() {
    let good = "lanternkin 1\npos 0 6 9 1\nhome 1 7 7\nparty 0,5,0,20,0,0.23";
    assert!(Game::new(1, None).load(good));
    let nobody = format!("lanternkin 1\nparty {},5,0,9,0,1", SPECIES.len());
    for bad in [
        "",
        "nope",
        "lanternkin 1\npos 99 1 1 1",
        "lanternkin 1\nparty 9999,5,0,9,0,1",
        &nobody,
        "lanternkin 1\nparty 1",
    ] {
        assert!(!Game::new(1, None).load(bad), "{bad:?}");
    }
}

/// A newer version may put a wall or a person where an old save stands. The player steps aside; the save is not lost.
#[test]
fn a_save_inside_a_wall_wakes_up_beside_it() {
    let save = |m: usize, x: i32, y: i32, home: &str| {
        format!("lanternkin 1\npos {m} {x} {y} 1\nhome {home}\nparty 0,5,0,20,0,0.23")
    };
    let load = |s: &str| {
        let mut g = Game::new(1, None);
        assert!(g.load(s), "refused: {s}");
        g
    };
    let mut g = Game::new(1, None);
    // From every solid tile and every person on every map there is today: never stuck, never far.
    for (m, map) in MAPS.iter().enumerate().filter(|m| m.0 < FROGWALK) {
        for y in 0..map.h() {
            for x in 0..map.w() {
                assert!(g.load(&save(m, x, y, "1 7 7")));
                // Out on the water is a place to be too: tests/skills.rs checks the way back to shore.
                if lanternkin::features::skills::swimmable(m, x, y) && (g.x, g.y) == (x, y) {
                    continue;
                }
                assert!(g.map == m && !g.blocked(m, g.x, g.y), "{} {x},{y} wakes up at {},{}", map.name, g.x, g.y);
                if !solid(map.tile(x, y))
                    && !map.ent(x, y).is_some_and(|e| !matches!(e, Entity::Warp(..)))
                    && lanternkin::features::lessons::at(m, x, y, &g.lessons).is_none()
                    && lanternkin::features::bicycle::at(m, x, y, &g.flags).is_none()
                    && g.puzzle.parts.is_empty()
                {
                    assert_eq!((g.x, g.y), (x, y), "an open spot is left alone");
                }
            }
        }
    }
    let g = load(&save(WICK, 4, 6, "1 7 7"));
    assert_eq!((g.x, g.y), (4, 6));
    // Beyond the edge of the map, or a hearth that has been built over.
    let g = load(&save(WICK, 900, -900, "1 7 7"));
    assert!(g.map == WICK && !g.blocked(WICK, g.x, g.y));
    let s = load(&save(WICK, 6, 9, "1 0 0")).to_save();
    let home: Vec<i32> = s
        .lines()
        .find(|l| l.starts_with("home"))
        .unwrap()
        .split(' ')
        .skip(1)
        .map(|v| v.parse().unwrap())
        .collect();
    assert!(home[0] == 1 && !solid(MAPS[1].tile(home[1], home[2])));
}

/// Kin numbers went from one byte to two for the legends beyond 256. Every save written before must read exactly the
/// same, and the two new numbers must survive a save too.
#[test]
fn kin_numbers_beyond_a_byte_change_no_old_save() {
    fn fnv(h: &mut u64, s: &str) {
        for b in s.bytes() {
            *h = (*h ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }

    // Written by the version before: six kin, two resting, and every line it knew.
    let old = include_str!("old_save.txt");
    let g = Game::new(1, Some(old));
    assert!(g.has_save());
    let s = g.to_save();
    let same = |s: &str| {
        s.lines()
            .filter(|l| {
                ![
                    "flags",
                    "seen",
                    "friend",
                    "been",
                    "quests",
                    "first",
                    "lessons",
                    "taught",
                    "cleared",
                    "embers",
                    "gathering",
                    "gather",
                    "leaf",
                    "flames",
                    "wheels",
                    "candlewood",
                    "corrie",
                ]
                .iter()
                .any(|k| l.starts_with(k))
            })
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(same(&s), same(old));
    for k in ["flags", "seen", "friend", "been", "quests"] {
        let row = |s: &str| s.lines().find(|l| l.starts_with(k)).unwrap().to_string();
        assert!(
            row(&s).starts_with(&row(old)) && row(&s)[row(old).len()..].chars().all(|c| c == '0' || c == ' '),
            "{k}: only noughts are added"
        );
    }

    // All 256 kin, their numbers, stats, moves, traits and growth, against a sum taken before the change.
    let mut h = 0xcbf29ce484222325u64;
    let mut r = Rng(99);
    for page in 0..32 {
        let mut g = Game::new(3, None);
        let mut some = |range: std::ops::Range<usize>| {
            range
                .map(|i| Kin::wild((page * 8 + i) as u16, 3 + (page + i * 7) as u8 % 48, &mut r))
                .collect::<Vec<_>>()
        };
        (g.party, g.lodge) = (some(0..6), some(6..8));
        g.flags[F_START] = true;
        let b = Game::new(1, Some(&g.to_save()));
        for k in b.party.iter().chain(&b.lodge) {
            fnv(
                &mut h,
                &format!(
                    "{} {} {:?} {:?} {:?} {}",
                    k.name(),
                    k.max_hp(),
                    [k.stat(0), k.stat(1), k.stat(2)],
                    k.moves,
                    k.talent(),
                    k.gild
                ),
            );
        }
    }
    assert_eq!(h, 0xeffa9fc60555e621);
    for sp in [WICKERLORN, STILLWICK] {
        let mut g = Game::new(3, None);
        g.party = vec![Kin::wild(sp, 44, &mut r)];
        (g.seen[sp as usize], g.friend[sp as usize]) = (true, true);
        let b = Game::new(1, Some(&g.to_save()));
        assert!(
            b.party == g.party
                && b.seen == g.seen
                && b.friend == g.friend
                && b.party[0].name() == SPECIES[sp as usize].name
        );
    }
}

/// Which of Nana's three the player chose is remembered, and worked out for saves from before it was.
#[test]
fn the_first_kin_is_remembered() {
    let first = |party: &[(u16, u8)], lodge: &[(u16, u8)], friends: &[usize]| {
        let mut g = Game::new(1, None);
        g.flags[F_START] = true;
        g.party = party.iter().map(|k| Kin::new(k.0, k.1)).collect();
        g.lodge = lodge.iter().map(|k| Kin::new(k.0, k.1)).collect();
        for f in friends {
            g.friend[*f] = true;
        }
        let s: String = g.to_save().lines().filter(|l| !l.starts_with("first")).map(|l| format!("{l}\n")).collect();
        let h = Game::new(1, Some(&s));
        assert_eq!(Game::new(1, Some(&h.to_save())).story, h.story);
        h.story.first
    };
    assert_eq!(first(&[(3, 20), (6, 9)], &[], &[2, 3, 6]), Some(2));
    assert_eq!(first(&[(6, 20)], &[(5, 12)], &[4, 5, 6]), Some(4));
    // A wild Cobbin met much later doesn't fool it.
    assert_eq!(first(&[(3, 40), (0, 12)], &[], &[0, 2, 3]), Some(2));
    assert_eq!(first(&[(6, 20)], &[], &[6]), None);
    // In a new game it is simply noted down.
    let b = play_to_first('5');
    assert_eq!(b.g.story.first, Some(4));
    assert!(b.g.to_save().contains("\nfirst 4\n"));
}

/// The game saves as a scene begins. Whatever the scene has decided must already be in there.
#[test]
fn a_scene_cut_short_has_already_happened() {
    let mut g = Game::new(5, None);
    g.drawing = false;
    g.party = vec![Kin::new(3, 20)];
    g.flags[F_START] = true;
    g.coins = 100;
    let mut g = Game::new(5, Some(&g.to_save()));
    for q in 0..2 {
        g.quests[q] = (1, 0);
    }
    let (bag, charms) = (g.bag, g.charms);
    for e in [
        Event::Say("And then".into()),
        Event::Flag(200),
        Event::Pay(50),
        Event::Give(HONEY, 2),
        Event::Charm(3),
        Event::Light(1, 0),
        Event::Join(25, 25),
        Event::Reward(1),
        Event::Flag(F_END),
        Event::Ask("Really?".into(), vec![Event::Flag(201)]),
    ] {
        g.debug_event(e);
    }
    let h = Game::new(6, Some(&g.to_save()));
    assert!(
        h.flags[200] && h.flags[F_BEACON + 1] && h.flags[F_END] && !h.flags[201],
        "a question isn't an answer"
    );
    assert_eq!((h.coins, h.quests[1].0), (150 + QUESTS[1].coins, 2));
    let extra = |p: &Prize| match *p {
        Prize::Item(i, n) => (n * (i == HONEY) as i32, 0),
        Prize::Charm(c) => (0, (c == 3) as i32),
    };
    assert_eq!(
        (h.bag[HONEY], h.charms[3]),
        (bag[HONEY] + 2 + extra(&QUESTS[1].prize).0, charms[3] + 1 + extra(&QUESTS[1].prize).1)
    );
    assert!(h.party.len() == 2 && h.party[1].kind == 25 && h.friend[25]);
    // Nothing has happened twice in the game that went on.
    assert!(!g.flags[200] && g.coins == 100 && g.party.len() == 1);
}

/// The twenty maps of the new story: either still empty and out of reach, or joined up with a way back.
#[test]
fn story_maps_are_closed_until_their_chunk_lands() {
    let doors = |m: usize| {
        MAPS[m]
            .all()
            .filter_map(|e| if let Entity::Warp(to, ..) = e { Some(*to) } else { None })
            .collect::<Vec<_>>()
    };
    let reach = |from: usize| {
        let (mut seen, mut q) = (vec![from], vec![from]);
        while let Some(m) = q.pop() {
            for t in doors(m) {
                if !seen.contains(&t) {
                    seen.push(t);
                    q.push(t);
                }
            }
        }
        seen
    };
    let world = reach(WICK);
    assert!((0..FROGWALK).all(|m| world.contains(&m)));
    for m in FROGWALK..=LAMPROOM {
        if world.contains(&m) {
            assert!(reach(m).contains(&WICK), "no way back from {}", MAPS[m].name);
        } else {
            assert!(MAPS[m].entities.is_empty() || !doors(m).is_empty(), "{} has people but no door", MAPS[m].name);
        }
    }
}

/// Closing the game right after beating a Warden must not leave the beacon dark and the road shut.
#[test]
fn a_beaten_warden_always_means_a_lit_beacon() {
    let wardens: Vec<_> = KEEPERS.iter().enumerate().filter_map(|(k, kp)| kp.beacon.map(|n| (k, n))).collect();
    assert_eq!(wardens.len(), 3);
    for (k, n) in wardens {
        let mut g = Game::new(1, None);
        g.party = vec![Kin::new(0, 20)];
        (g.flags[F_START], g.flags[k]) = (true, true);
        let mut h = Game::new(2, None);
        assert!(h.load(&g.to_save()));
        for other in 0..3 {
            assert_eq!(h.flags[F_BEACON + other], other == n, "{}", KEEPERS[k].name);
        }
    }
}

#[test]
fn lanterns_befriend_and_types_are_consistent() {
    let mut r = Rng(9);
    let mut hits = 0;
    for _ in 0..300 {
        let mut foe = Kin::new(6, 4);
        foe.hp = 2;
        let mut b = Battle::new(&DELUXE, Foe::Wild, vec![Kin::new(0, 6)], vec![foe]);
        b.turn(Action::Item(LANTERN, 0), &mut r);
        hits += (b.over == Some(Outcome::Caught)) as u32;
    }
    assert!(hits > 200, "{hits}");
    assert!(Ty::Tide.against(Ty::Ember) > 1.0 && Ty::Ember.against(Ty::Tide) < 1.0);
    for i in 0..SPECIES.len() {
        for l in [1u8, 5, 20, 50] {
            let k = Kin::new(i as u16, l);
            assert!(
                (1..=4).contains(&k.moves.len())
                    && k.moves.iter().any(|&m| MOVES[m as usize].cost == 0 && MOVES[m as usize].power > 0),
                "{} {l}",
                k.name()
            );
        }
    }
}

#[test]
fn all_text_is_printable() {
    for m in MAPS.iter() {
        for e in m.all() {
            match e {
                Entity::Npc(_, _, t) => {
                    for (_, s) in t.iter() {
                        assert!(s.chars().all(lanternkin::engine::gfx::has_glyph), "{s}")
                    }
                }
                Entity::Sign(s) | Entity::Mist(_, s) => {
                    assert!(s.chars().all(lanternkin::engine::gfx::has_glyph), "{s}")
                }
                _ => {}
            }
        }
    }
    for s in SPECIES.iter() {
        assert!(
            s.name.chars().chain(s.note.chars()).all(lanternkin::engine::gfx::has_glyph),
            "{} {}",
            s.name,
            s.note
        );
        assert!(lanternkin::engine::gfx::text_w(s.name) <= 88, "{} is too wide", s.name);
    }
    for q in QUESTS {
        for t in [q.name, q.ask, q.done, q.place] {
            assert!(t.chars().all(lanternkin::engine::gfx::has_glyph), "{t}");
        }
        assert!(MAPS.iter().any(|m| m.name == q.place), "{}", q.place);
    }
    for m in MOVES {
        assert!(
            lanternkin::engine::gfx::text_w(m.desc) <= 250,
            "{} is too wide: {}",
            m.desc,
            lanternkin::engine::gfx::text_w(m.desc)
        );
    }
    for t in CHARMS.iter().map(|c| c.desc).chain(ITEMS.iter().map(|i| i.desc)) {
        assert!(t.chars().all(lanternkin::engine::gfx::has_glyph), "{t}");
    }
    for k in KEEPERS.iter().chain(story::duels().map(|d| &d.who)) {
        for s in [k.name, k.intro, k.beaten, k.after] {
            assert!(s.chars().all(lanternkin::engine::gfx::has_glyph), "{s}")
        }
    }
}

/// Saves from before the big update load, and everything old in them survives.
#[test]
fn old_saves_still_load() {
    let old = format!(
        "lanternkin 1\n\
        pos 9 7 10 0\n\
        home 12 6 4\n\
        coins 1234\n\
        bag 3 2 1 4 5 6\n\
        flags {}\n\
        seen {}\n\
        friend {}\n\
        opts 7 8 1\n\
        party 3,24,40,50,0,15.16.18.17\n\
        party 10,9,3,0,2,5.7\n\
        lodge 25,25,0,70,0,34.35\n",
        "1".repeat(14) + &"0".repeat(66) + "11110" + &"0".repeat(6) + "1" + &"0".repeat(4),
        "1".repeat(26),
        "10".repeat(13)
    );
    let g = Game::new(1, Some(&old));
    assert_eq!((g.map, g.x, g.y, g.coins), (TALLOW, 7, 10, 1234));
    assert_eq!(g.bag[..7], [3, 2, 1, 4, 5, 6, 0]);
    assert!(g.flags[13] && !g.flags[14] && g.flags[F_BEACON + 2] && !g.flags[F_END]);
    assert_eq!(
        g.party
            .iter()
            .chain(&g.lodge)
            .map(|k| (k.kind, k.level, k.temper, k.charm, k.gild))
            .collect::<Vec<_>>(),
        [(3, 24, 0, 0, false), (10, 9, 0, 0, false), (25, 25, 0, 0, false)]
    );
    assert_eq!(g.party[0].moves, [15, 16, 18, 17]);
    assert_eq!(g.party[0].gift, [7; 4]);
    assert_eq!(g.friend.iter().filter(|f| **f).count(), 13);
    assert_eq!(g.difficulty, 1);
}

#[test]
fn new_saves_round_trip() {
    let mut g = Game::new(3, None);
    let mut k = Kin::wild(200, 31, &mut Rng(8));
    (k.charm, k.gild, k.train) = (7, true, [3, 20, 0, 8]);
    k.hp = k.max_hp();
    g.party = vec![k.clone()];
    g.lodge = vec![Kin::wild(255, 45, &mut Rng(4))];
    g.bag[13] = 2;
    g.charms[12] = 3;
    g.mats = [1, 2, 3, 4];
    g.quests[9] = (1, 17);
    g.trial = 12;
    g.difficulty = 2;
    g.flags[250] = true;
    let s = g.to_save();
    let h = Game::new(1, Some(&s));
    assert_eq!(h.to_save(), s);
    assert_eq!(h.party[0], k);
}

fn duel(sky: Weather, a: Kin, b: Kin) -> Battle {
    Battle::under(&DELUXE, sky, Foe::Wild, vec![a], vec![b])
}

#[test]
fn weather_types_traits_and_reactions_change_damage() {
    let mv = |n: &str| MOVES.iter().find(|m| m.name == n).unwrap_or_else(|| panic!("{n}"));
    let ember = MOVES.iter().find(|m| m.ty == Ty::Ember && m.power > 0).unwrap();
    let gale = MOVES.iter().find(|m| m.ty == Ty::Gale && m.power > 0).unwrap();
    let _ = mv;
    let foe = || Kin::new(50, 20);
    let base = duel(Weather::Clear, Kin::new(56, 20), foe()).estimate(0, ember);
    assert!(duel(Weather::Sun, Kin::new(56, 20), foe()).estimate(0, ember) > base * 1.2);
    assert!(duel(Weather::Rain, Kin::new(56, 20), foe()).estimate(0, ember) < base * 0.8);
    let mut hot = foe();
    hot.status = Status::Scorch;
    assert!(
        duel(Weather::Clear, Kin::new(56, 20), hot).estimate(0, gale)
            > duel(Weather::Clear, Kin::new(56, 20), foe()).estimate(0, gale) * 1.3
    );
    let mut held = Kin::new(56, 20);
    held.charm = WHETSTONE;
    assert!(duel(Weather::Clear, held, foe()).estimate(0, ember) > base * 1.1);
    let mut fit = Kin::new(56, 20);
    fit.train[1] = 20;
    assert!(duel(Weather::Clear, fit, foe()).estimate(0, ember) > base * 1.1);
    // Two types multiply: Moss and Gale both fear Ember.
    let both = SPECIES.iter().find(|s| s.types() == [Ty::Moss, Ty::Gale]).unwrap();
    assert!(both.takes(Ty::Ember) > 1.9);
}

/// Every trait, charm and weather, in hundreds of random battles that must all end.
#[test]
fn random_battles_always_end() {
    let mut r = Rng(4242);
    for n in 0..1500u32 {
        let mut team = |c: u32| {
            (0..c)
                .map(|_| {
                    let sp = r.below(SPECIES.len() as u32) as u16;
                    let l = 3 + r.below(48) as u8;
                    let mut k = Kin::wild(sp, l, &mut r);
                    k.charm = r.below(13) as u8;
                    k.hp = k.max_hp();
                    k
                })
                .collect::<Vec<_>>()
        };
        let (a, b) = (team(1 + n % 4), team(1 + n % 3));
        let sky = [Weather::Clear, Weather::Sun, Weather::Rain, Weather::Gale, Weather::Fog][n as usize % 5];
        let mut b = Battle::under(
            &DELUXE,
            sky,
            [Foe::Wild, Foe::Trial(9), Foe::Keeper(8), Foe::Rare(94)][n as usize % 4],
            a,
            b,
        );
        let mut turns = 0;
        while b.over.is_none() {
            turns += 1;
            assert!(turns < 600, "battle {n} never ends: {:?} vs {:?}", b.kin(0), b.kin(1));
            if b.need_swap {
                let i = b.mine.iter().position(|k| k.alive()).unwrap();
                b.send_in(i);
                continue;
            }
            let act = if r.pct(10) {
                Action::Brace
            } else {
                (0..b.kin(0).moves.len())
                    .filter(|&i| b.affordable(0, i))
                    .max_by_key(|_| r.below(99))
                    .map_or(Action::Brace, Action::Move)
            };
            b.turn(act, &mut r);
            for s in 0..2 {
                let k = b.kin(s);
                assert!((0..=k.max_hp()).contains(&k.hp), "{k:?}");
            }
            b.steps.clear();
        }
    }
}

/// Drives the real menus: heartstones, training, charms, crafting.
#[test]
fn menus_change_kin_as_promised() {
    let press = |g: &mut Game, b: u16| {
        g.tick(b);
        g.tick(0);
        g.tick(0);
    };
    let mut g = Game::new(5, None);
    g.drawing = false;
    g.party = vec![Kin::new(72, 30)];
    g.flags[F_START] = true;
    g.bag = [0; N_ITEMS];
    g.bag[COALHEART] = 1;
    g.charms[WARM_STONE as usize] = 1;
    g.mats = [9; 4];
    let s = g.to_save();
    let mut g = resume(&s, 6, 200);
    assert!(g.idle());
    // Train: one point into Attack.
    let atk = g.party[0].stat(0);
    for b in [Pad::START, Pad::A, Pad::A, Pad::DOWN, Pad::A, Pad::DOWN] {
        press(&mut g, b);
    }
    for _ in 0..12 {
        press(&mut g, Pad::RIGHT);
    }
    assert_eq!(g.party[0].train, [0, 12, 0, 0]);
    assert!(g.party[0].stat(0) > atk);
    press(&mut g, Pad::LEFT);
    assert_eq!(g.party[0].train[1], 11);
    press(&mut g, Pad::B);
    // Charm.
    for b in [Pad::A, Pad::DOWN, Pad::DOWN, Pad::A, Pad::DOWN, Pad::A] {
        press(&mut g, b);
    }
    assert_eq!((g.party[0].charm, g.charms[1]), (WARM_STONE, 0));
    // Craft two dewdrops.
    for b in [Pad::B, Pad::B, Pad::START, Pad::DOWN, Pad::DOWN, Pad::A, Pad::A] {
        press(&mut g, b);
    }
    assert_eq!((g.bag[DEW], g.mats), (2, [7, 9, 8, 9]), "{}", g.debug());
    // Heartstone from the bag, where they come after the wicks.
    for b in [Pad::B, Pad::B, Pad::START, Pad::DOWN, Pad::A] {
        press(&mut g, b);
    }
    for _ in 0..COALHEART + lanternkin::features::wicks::N {
        press(&mut g, Pad::DOWN);
    }
    press(&mut g, Pad::A);
    press(&mut g, Pad::A);
    for _ in 0..600 {
        g.tick(0);
    }
    assert_eq!((g.party[0].name(), g.bag[COALHEART]), ("Cracklynx", 0));
    assert_eq!(g.party[0].charm, WARM_STONE);
}

/// Sails to every isle and side area, on foot, meeting every keeper, guardian, favour-asker and treasure there.
#[test]
fn everything_beyond_the_story_can_be_reached() {
    let mut h = Game::new(3, None);
    h.party = [52u16, 67, 94, 58, 91, 79].iter().map(|&s| Kin::new(s, 50)).collect();
    for f in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9] {
        h.flags[f] = true;
    }
    story::open_gates(&mut h.flags);
    h.mats = [50; 4];
    h.friend.iter_mut().for_each(|f| *f = true);
    let s = h.to_save().replace("pos 0 6 9 1", &format!("pos {SALT} 12 9 1"));
    let mut b = Bot {
        g: Game::new(8, Some(&s)),
        frames: 0,
        log: vec![],
        losses: 0,
        flip: false,
        used: vec![],
        lent: 0,
        detour: 0,
    };
    b.g.drawing = false;
    for _ in 0..30 {
        b.t(0);
    }
    b.t(Pad::A);
    b.settle();
    assert_eq!(b.g.map, SALT);
    // Walk the whole world, one map at a time, always toward the nearest place with something left to do.
    let mut done: std::collections::HashSet<(usize, char)> = Default::default();
    loop {
        b.g.party.iter_mut().for_each(|k| k.heal_full());
        let m = b.g.map;
        let todo = |m: usize, done: &std::collections::HashSet<(usize, char)>| {
            if m >= FROGWALK {
                None
            } else {
                MAPS[m]
                    .entities
                    .iter()
                    .find(|e| {
                        !done.contains(&(m, e.0))
                            && match e.2.core() {
                                Entity::Keeper(k, _) => *k < KEEPERS.len(),
                                Entity::Guardian(..) | Entity::Asker(..) | Entity::Item(..) => true,
                                _ => false,
                            }
                    })
                    .map(|e| e.0)
            }
        };
        if let Some(c) = todo(m, &done) {
            let home = |g: &Game| g.map;
            let ent = *MAPS[m].entities.iter().find(|e| e.0 == c).unwrap().2.core();
            // Treasures vanish when taken, so ask first whether it is still there.
            if let Entity::Item(i, ..) = ent {
                if b.g.flags[item_flag(i)] {
                    done.insert((m, c));
                    continue;
                }
            }
            b.visit(c);
            if let Entity::Asker(..) = ent {
                b.visit(c);
            }
            assert_eq!(home(&b.g), m, "lost a battle on {}", MAPS[m].name);
            done.insert((m, c));
            continue;
        }
        let mut from: HashMap<usize, (usize, char)> = HashMap::new();
        let mut q = VecDeque::from([m]);
        let mut goal = None;
        while let Some(x) = q.pop_front() {
            if todo(x, &done).is_some() {
                goal = Some(x);
                break;
            }
            for e in MAPS[x].entities {
                if let Entity::Warp(to, ..) = e.2 {
                    if to >= FROGWALK || to == STAR && ![20, 24, 26].iter().all(|k| b.g.flags[*k]) {
                        continue;
                    }
                    if to != m && !from.contains_key(&to) {
                        from.insert(to, (x, e.0));
                        q.push_back(to);
                    }
                }
            }
        }
        let Some(mut x) = goal else { break };
        let mut step = ' ';
        while x != m {
            (x, step) = from[&x];
        }
        b.visit(step);
    }
    let g = &b.g;
    for k in 0..KEEPERS.len() {
        assert!(g.flags[k], "never met {}", KEEPERS[k].name);
    }
    for i in 0..50 {
        assert!(g.flags[item_flag(i)], "treasure {i} was never taken");
    }
    // The ten at home. The favours across the sea are asked for in tests/river.rs.
    assert!(g.quests[..10].iter().all(|q| q.0 > 0), "{:?}", g.quests);
    assert!(g.quests.iter().filter(|q| q.0 == 2).count() >= 5, "{:?}", g.quests);
    // And the trial: four rounds or more with this party.
    let s = moved(&b.g.to_save(), TALLOW, 7, 10, 0);
    b.g = Game::new(9, Some(&s));
    b.g.drawing = false;
    for _ in 0..30 {
        b.t(0);
    }
    b.t(Pad::A);
    b.settle();
    let coins = b.g.coins;
    b.visit('4');
    eprintln!("trial best {} coins +{} after {} min", b.g.trial, b.g.coins - coins, b.frames / 3600);
    assert!(b.g.trial >= 4 && b.g.map == TALLOW && b.g.coins > coins);
}

#[test]
fn a_or_an() {
    assert_eq!(
        (a("Oak Button"), a("Emberseed"), a("Paper Lantern"), a("Ember")),
        ("an Oak Button".into(), "an Emberseed".into(), "a Paper Lantern".into(), "an Ember".into())
    );
}
