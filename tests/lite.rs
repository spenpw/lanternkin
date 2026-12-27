//! A bot plays the whole first story as small machines tell it: core/src/tale.rs, reading the files that
//! examples/lite_files/story.rs makes out of the full game's maps. It walks with the buttons and fights with a plain mind.
#[path = "../examples/lite_files/story.rs"]
#[allow(dead_code)]
mod story;
use lanternkin::{battle::*, data::*, engine::pad::Pad, features::skills, world::maps::*};
use lanternkin_core::{
    edition,
    save::Save,
    tale::{self, Cmd, Place, World, F_BEACON, F_END, F_GAP, NEVER, TALE},
};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::LazyLock;
use story::MAPS;

static FILES: LazyLock<HashMap<usize, Vec<u8>>> = LazyLock::new(|| {
    story::LITE
        .map(|i| {
            (i, {
                let mut b = story::front(i, 0);
                b.extend([0; 6]);
                b
            })
        })
        .chain([(TALE, story::tale())])
        .collect()
});
fn file(n: usize) -> Option<&'static [u8]> {
    FILES.get(&n).map(|b| &b[..])
}

struct Bot {
    w: World,
    pad: Pad,
    log: Vec<String>,
    said: BTreeSet<String>,
    losses: u32,
    ended: bool,
    fights: u32,
    steps: u64,
    sold: BTreeSet<usize>,
}
const BTN: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];
impl Bot {
    fn new(seed: u64) -> Bot {
        Bot {
            w: World::new(file, seed).expect("the files are sound"),
            pad: Pad::default(),
            log: vec![],
            said: BTreeSet::new(),
            losses: 0,
            ended: false,
            fights: 0,
            steps: 0,
            sold: BTreeSet::new(),
        }
    }
    fn note(&mut self, s: String) {
        self.log.push(s);
    }
    /// Everything that is waiting to happen, saying yes to it all.
    fn settle(&mut self) {
        while let Some(c) = self.w.next() {
            match c {
                Cmd::Say(s) => {
                    self.said.insert(s);
                }
                Cmd::Ask(s) => {
                    self.said.insert(s);
                    self.w.answer(true);
                }
                Cmd::Fight(foe, theirs) => self.fight(foe, theirs),
                Cmd::Shop(l) => self.sold.extend(l),
                Cmd::Ending => self.ended = true,
                Cmd::Moved => {
                    let s = self.w.land.name;
                    self.log.push(format!("{s} lvl {}", self.w.party.iter().map(|k| k.level).max().unwrap_or(0)));
                }
                Cmd::Changed | Cmd::Light | Cmd::Lodge => {}
            }
        }
        assert!(self.w.idle());
    }
    fn fight(&mut self, foe: Foe, theirs: Vec<Kin>) {
        self.fights += 1;
        let sky = self.w.sky();
        let mut b = Battle::under(&edition::LITE, sky, foe, std::mem::take(&mut self.w.party), theirs);
        for _ in 0..400 {
            if b.over.is_some() {
                break;
            }
            if !b.kin(0).alive() {
                let i = b.mine.iter().position(|k| k.alive()).unwrap();
                b.send_in(i);
                continue;
            }
            let k = b.kin(0);
            let act = if foe == Foe::Wild
                && self.w.bag[LANTERN] > 0
                && b.mine.len() < 4
                && b.kin(1).hp * 2 <= b.kin(1).max_hp()
            {
                self.w.bag[LANTERN] -= 1;
                Action::Item(LANTERN, 0)
            } else if foe != Foe::Wild && k.hp * 3 < k.max_hp() && self.w.bag[HONEY] > 0 {
                self.w.bag[HONEY] -= 1;
                Action::Item(HONEY, b.sides[PLAYER].at)
            } else {
                (0..k.moves.len())
                    .filter(|&i| b.affordable(0, i))
                    .max_by_key(|&i| (b.estimate(0, &MOVES[k.moves[i] as usize]) * 10.0) as i32)
                    .map_or(Action::Brace, Action::Move)
            };
            b.turn(act, &mut self.w.rng);
            b.steps.clear();
        }
        assert!(b.over.is_some(), "an endless battle");
        if b.over == Some(Outcome::Lost) {
            self.losses += 1;
        }
        if let Foe::Keeper(k) = foe {
            let s = format!(
                "{} {:?} lvl {}",
                KEEPERS[k].name,
                b.over.unwrap(),
                b.mine.iter().map(|k| k.level).max().unwrap()
            );
            self.note(s);
        }
        self.w.settle(&mut b);
    }
    fn frame(&mut self, b: u16) {
        self.pad.feed(b);
        let p = self.pad.clone();
        self.w.walk(&p, 4);
        self.steps += 1;
        assert!(self.steps < 3_000_000, "stuck: {:#?}", self.log);
    }
    fn path(&self, goal: impl Fn(i32, i32) -> bool) -> Option<Vec<u8>> {
        let start = self.w.me.at;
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
            if p != start && matches!(MAPS[self.w.land.id].ent(p.0, p.1), Some(Entity::Warp(..))) {
                continue;
            }
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if n != start && !from.contains_key(&n) && !self.w.blocked(n.0, n.1) {
                    from.insert(n, (p, d));
                    q.push_back(n);
                }
            }
        }
        None
    }
    fn step(&mut self, d: u8) {
        let at = (self.w.land.id, self.w.me.at);
        for _ in 0..40 {
            self.frame(BTN[d as usize]);
            if !self.w.idle() || at != (self.w.land.id, self.w.me.at) && !self.w.me.moving() {
                break;
            }
            if self.w.me.moving() {
                while self.w.me.moving() && self.w.idle() {
                    self.frame(0);
                }
                break;
            }
        }
        self.frame(0);
        self.settle();
    }
    /// Walks to a marker and uses it, or onto it if it leads somewhere. False if there is no way, or something came up.
    fn visit(&mut self, c: char) -> bool {
        let id = self.w.land.id;
        let m = &MAPS[id];
        let (tx, ty) = m.find(c).unwrap();
        let warp = matches!(m.ent(tx, ty), Some(Entity::Warp(to, ..)) if story::LITE.contains(to));
        let counter = matches!(m.ent(tx, ty), Some(Entity::Shop(_)));
        let near = |x: i32, y: i32| {
            if warp {
                m.raw(x, y) == c
            } else if counter {
                (x, y) == (tx, ty + 2)
            } else {
                (0..4u8).any(|d| m.raw(x + delta(d).0, y + delta(d).1) == c)
            }
        };
        loop {
            if self.w.land.id != id {
                return warp;
            }
            if !warp && near(self.w.me.at.0, self.w.me.at.1) {
                break;
            }
            let Some(p) = self.path(near) else { return false };
            let was = self.losses;
            self.step(p[0]);
            if self.losses > was {
                return false;
            }
        }
        let at = self.w.me.at;
        let d = if counter {
            UP
        } else {
            (0..4u8).find(|d| m.raw(at.0 + delta(*d).0, at.1 + delta(*d).1) == c).unwrap()
        };
        self.w.me = lanternkin_core::walk::Walker::new(at, d);
        self.frame(0);
        self.frame(Pad::A);
        self.frame(0);
        self.settle();
        true
    }
    /// From door to door until this place is reached. False if a loss got in the way.
    fn travel(&mut self, to: usize) -> bool {
        for _ in 0..40 {
            let id = self.w.land.id;
            if id == to {
                return true;
            }
            // The next door on the shortest way, by places.
            let mut from = HashMap::from([(id, (id, ' '))]);
            let mut q = VecDeque::from([id]);
            while let Some(p) = q.pop_front() {
                for (c, _, e) in MAPS[p].entities {
                    if let Entity::Warp(n, ..) = e {
                        if story::LITE.contains(n) && !from.contains_key(n) {
                            from.insert(*n, (p, *c));
                            q.push_back(*n);
                        }
                    }
                }
            }
            let mut at = to;
            while from[&at].0 != id {
                at = from[&at].0;
            }
            let c = from[&at].1;
            if !self.visit(c) && self.w.land.id == id {
                // Something is across the road, or a loss brought the bot home.
                if id == MARSH && self.w.has(F_GAP) && self.visit('M') {
                    continue;
                }
                if self.path(|x, y| MAPS[id].raw(x, y) == c).is_none()
                    && !(MAPS[id].find('X').is_some() && self.visit('X'))
                {
                    panic!("no way to {} from {} {:?}\n{:#?}", MAPS[to].name, MAPS[id].name, self.w.me.at, self.log);
                }
            }
        }
        false
    }
    fn hurt(&self) -> bool {
        self.w.party.iter().any(|k| k.hp * 5 < k.max_hp() * 2)
    }
    fn train(&mut self, place: usize, lvl: u8, hearth: (usize, char)) {
        while self.w.party.iter().take(3).any(|k| k.level < lvl) {
            if self.hurt() {
                if self.travel(hearth.0) {
                    self.visit(hearth.1);
                }
                continue;
            }
            if !self.travel(place) {
                continue;
            }
            self.w.party.sort_by_key(|k| k.level);
            let id = self.w.land.id;
            if let Some(p) = self.path(|x, y| wild_tile(MAPS[id].tile(x, y))) {
                self.step(p[0]);
            }
        }
        self.w.party.sort_by_key(|k| std::cmp::Reverse(k.level));
    }
    /// Beats whoever stands at a marker, however many tries it takes. The bot rests and learns in between.
    fn beat(&mut self, place: usize, c: char, flag: u8, lvl: u8, grass: usize, hearth: (usize, char)) {
        for t in 0..12 {
            self.train(grass, lvl + t, hearth);
            if self.travel(hearth.0) {
                self.visit(hearth.1);
            }
            // Whoever has nobody that can do what the road needs is given a kin by somebody in the village.
            for l in &skills::LESSONS {
                let able = |k: &Kin| skills::suits(k.kind as usize, l.skill);
                if l.spare.is_none()
                    || !self.w.has(tale::F_SKILL + l.skill as u8)
                    || self.w.party.iter().chain(&self.w.lodge).any(able)
                    || !self.travel(l.map)
                {
                    continue;
                }
                self.visit(l.who);
                assert!(
                    self.w.party.iter().chain(&self.w.lodge).any(able),
                    "nobody to {}",
                    skills::SKILLS[l.skill].name
                );
                self.log.push(format!("given a kin that can {}", skills::SKILLS[l.skill].name));
            }
            if self.travel(place) {
                self.visit(c);
            }
            if self.w.has(flag) {
                return;
            }
        }
        panic!("never won at {c} on {}: {:#?}", MAPS[place].name, self.log);
    }
    /// Closing the game and opening it again changes nothing.
    fn reopen(&mut self) {
        let s = self.w.save();
        // For trying the calculator edition at any point of the story: LK_SAVES is a folder to leave the saves in.
        if let Ok(d) = std::env::var("LK_SAVES") {
            std::fs::write(
                format!(
                    "{d}/{}-{}.bin",
                    self.w.party.first().map_or(9, |k| k.kind),
                    s.flags.iter().map(|b| b.count_ones()).sum::<u32>()
                ),
                s.pack(),
            )
            .unwrap();
        }
        let mut w = World::new(file, 9).unwrap();
        w.load(Save::open(&s.pack()).expect("a sound save"));
        assert_eq!(w.save(), s);
        assert!(w.idle());
        self.w = w;
    }
}

fn play(starter: char, seed: u64) -> Bot {
    let mut b = Bot::new(seed);
    b.settle();
    assert_eq!(b.w.land.id, WICK);
    b.reopen();
    // The fog won't let anyone out before they have a kin.
    assert!(b.path(|x, y| MAPS[WICK].raw(x, y) == '1').is_none());
    assert!(b.travel(LODGE));
    b.visit('2');
    b.visit(starter);
    assert_eq!(b.w.party.len(), 1);
    b.visit('2');
    b.reopen();
    b.beat(MOSS, '4', F_BEACON, 9, FERN, (LODGE, 'h'));
    b.reopen();
    b.beat(KILN, '4', F_BEACON + 1, 15, CAVE, (HMOSS, '2'));
    b.reopen();
    // Home by air, to tell Nana.
    b.w.join(Kin::new(160, 12));
    b.settle();
    if b.travel(KILN) {
        let i = b.w.been().into_iter().find(|i| b.w.villages[*i].0 == WICK).unwrap();
        b.w.fly(i);
        b.settle();
        assert_eq!(b.w.land.id, WICK);
        assert!(b.said.iter().any(|s| s.contains("over the roofs")));
    }
    b.beat(SALT, '4', F_BEACON + 2, 20, SHORE, (HKILN, '2'));
    assert!(b.w.has(F_GAP));
    b.reopen();
    b.visit('6');
    b.beat(TALLOW, '3', F_END, 25, MARSH, (HSALT, '2'));
    assert!(b.ended);
    if b.w.has(F_GAP) {
        assert!(b.travel(MARSH));
        b.visit('M');
    }
    assert!(!b.w.has(F_GAP));
    b.reopen();
    b
}
/// Every person, sign and treasure can be got to in the end, and says something. Nothing blocks the way for good.
fn wander(b: &mut Bot) {
    for id in story::LITE {
        for (c, _, e) in MAPS[id].entities {
            let Some((on, off)) = story::when(e) else { continue };
            if on != NEVER && !b.w.has(on) || off != NEVER && b.w.has(off) || matches!(e, Entity::If(..)) || *c == 'X' {
                continue;
            }
            for t in 0..6 {
                if b.hurt() {
                    for k in &mut b.w.party {
                        k.heal_full();
                    }
                }
                assert!(b.travel(id));
                let said = b.said.len();
                if b.visit(*c) {
                    assert!(
                        b.said.len() > said
                            || !matches!(e, Entity::Npc(..) | Entity::Sign(_))
                            || b.said.iter().any(|s| !s.is_empty())
                    );
                    if off != NEVER {
                        assert!(b.w.has(off), "{c} on {} is still there", MAPS[id].name);
                    }
                    break;
                }
                assert!(t < 5, "{c} on {} is out of reach", MAPS[id].name);
            }
        }
    }
}

#[test]
fn ember() {
    let mut b = play('4', 3);
    eprintln!("{:#?}\n{} losses, {} fights", b.log, b.losses, b.fights);
    wander(&mut b);
    assert!(b.sold.len() > N_BATTLE);
}
#[test]
fn moss() {
    let mut b = play('3', 5);
    wander(&mut b);
}
#[test]
fn tide() {
    let mut b = play('5', 8);
    wander(&mut b);
}

/// The files' words suit the calculator, and scripts end where they should.
#[test]
fn files_are_sound() {
    for i in story::LITE {
        let p = Place::read(i, file(i).unwrap()).unwrap();
        assert_eq!((p.name, p.w, p.h), (MAPS[i].name, MAPS[i].w(), MAPS[i].h()));
        assert!(p.blobs.is_empty() && p.overlays.is_empty());
    }
}

/// One number for each place's file, in the version that was finished on 26 December 2026 and played on a calculator.
#[rustfmt::skip]
const FINISHED: [u32; 17] = [
    0x880d966e, 0x3685d615, 0xd370b1cc, 0x22176270, 0x93201bae, 0x7b935141,
    0x642e5747, 0x568e830c, 0x17d06854, 0x7e6b85c4, 0xec19a701, 0xd58d568f,
    0xbc86ff8a, 0xce218aba, 0x7311bceb, 0x4014eda4, 0xecd68333,
];

/// Lite is finished, so what later stories change in the full game stays out of it.
#[test]
fn lite_stays_as_it_is() {
    let sum = |file: Vec<u8>| file.iter().fold(0x811c_9dc5, |s: u32, b| (s ^ *b as u32).wrapping_mul(0x0100_0193));
    let changed: Vec<&str> =
        story::LITE.filter(|&id| sum(story::front(id, 0)) != FINISHED[id]).map(|id| MAPS[id].name).collect();
    assert!(
        changed.is_empty(),
        "{changed:?} came out differently. New people, doors and paths go into the full game as patches, which Lite never \
         sees. Ground that has to change in src/world/home.rs is kept for Lite in KEPT, in examples/lite_files/story.rs. If \
         it is Lite that should change, put the new number in FINISHED."
    );
}

/// A save from a calculator, made near the end of the story by the version of 26 December 2026.
#[test]
fn a_save_from_a_calculator_still_opens() {
    let bytes = include_bytes!("lite_save.bin");
    let save = Save::open(bytes).expect("it opened when it was made");
    assert_eq!(save.pack(), bytes, "and nothing in it is lost");
    let mut world = World::new(file, 1).unwrap();
    world.load(save.clone());
    assert_eq!(world.save(), Save { stamp: 0, ..save });
    assert!(world.has(F_BEACON) && !world.party.is_empty());
}
