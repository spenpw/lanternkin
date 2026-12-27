//! The safety net: plays fixed button sequences through the whole game and compares what comes out (pictures, sound,
//! saves) with the fingerprints in tests/golden.txt. Use it when a change should make no difference to the player.
//!
//! When a difference is wanted, look at it first (see CONTRIBUTING.md), then record the new fingerprints:
//!
//!     GOLDEN=record cargo test --test golden
use lanternkin::{
    battle::*,
    data::*,
    features::candlewood,
    features::puzzle,
    features::skills,
    features::village,
    game::*,
    kin,
    story::{self, keeper},
    world::maps::*,
};

use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden.txt");
const BUTTONS: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];
/// One frame of sound at 32 kHz.
const SAMPLES: usize = 534;

/// A running fingerprint: the same numbers in the same order always give the same result.
struct Print(u64);
impl Print {
    fn new() -> Self {
        Print(0xcbf29ce484222325)
    }

    fn add(&mut self, n: u64) {
        self.0 = (self.0 ^ n).wrapping_mul(0x9e3779b97f4a7c15).rotate_left(23);
    }

    fn text(&mut self, s: &str) {
        for b in s.bytes() {
            self.add(b as u64);
        }
        self.add(s.len() as u64);
    }
}

/// How far a save has come.
#[derive(Clone, Copy)]
enum Stage {
    SettingOut,
    /// Two beacons lit, most skills learnt.
    HalfWay,
    /// The first story is over and everybody in it is beaten.
    Finished,
    /// Every flag set or not by the toss of a coin. No real save looks like this, but it opens doors the others don't.
    Tangled(u64),
}

/// Plays one scenario and fingerprints everything the player would see, hear or keep.
struct Player {
    game: Game,
    dice: Rng,
    /// Draws, and fingerprints the picture, on one frame in this many.
    every: u64,
    frames: usize,
    pictures: Print,
    sound: Print,
    saves: Print,
}

impl Player {
    fn new(game: Game, seed: u64) -> Self {
        let dice = Rng(seed.wrapping_mul(0x9e3779b97f4a7c15) | 1);
        Player {
            game,
            dice,
            every: 12,
            frames: 0,
            pictures: Print::new(),
            sound: Print::new(),
            saves: Print::new(),
        }
    }

    /// Continues a save from the title screen.
    fn load(save: &str, seed: u64) -> Self {
        let mut p = Player::new(Game::new(seed, Some(save)), seed);
        assert!(p.game.has_save(), "a scenario's save must load:\n{save}");
        p.hold(0, 4);
        p.tap(Pad::A);
        p.hold(0, 40);
        p
    }

    /// Stands at a spot, at some point in the story.
    fn at(stage: Stage, map: usize, spot: (i32, i32), facing: u8) -> Self {
        let mut p = Player::load(&placed(&rich(stage).to_save(), map, spot, facing), map as u64 + 1);
        p.every = 41;
        p
    }

    fn frame(&mut self, buttons: u16) {
        self.game.drawing = self.game.ticks.is_multiple_of(self.every);
        self.game.tick(buttons);
        self.frames += 1;
        if self.game.drawing {
            for pair in self.game.canvas.px.as_chunks::<2>().0 {
                self.pictures.add((pair[0] as u64) << 32 | pair[1] as u64);
            }
        }
        let mut heard = [0i16; SAMPLES];
        self.game.synth.fill(&mut heard);
        for s in heard.as_chunks::<4>().0 {
            self.sound.add(s.iter().fold(0, |n, s| n << 16 | *s as u16 as u64));
        }
        if let Some(s) = self.game.save_out.take() {
            self.saves.text(&s);
            self.game.save_done(Ok(()));
        }
    }

    fn hold(&mut self, buttons: u16, frames: usize) {
        for _ in 0..frames {
            self.frame(buttons);
        }
    }

    fn tap(&mut self, button: u16) {
        self.hold(button, 2);
        self.hold(0, 4);
    }

    fn taps(&mut self, button: u16, times: usize) {
        for _ in 0..times {
            self.tap(button);
        }
    }

    fn random(&mut self, buttons: &[u16]) -> u16 {
        buttons[self.dice.below(buttons.len() as u32) as usize]
    }

    /// Wanders, talks, fights and pokes at menus for about this many frames.
    fn wander(&mut self, frames: usize) {
        let end = self.frames + frames;
        while self.frames < end {
            let direction = self.random(&BUTTONS);
            match self.dice.below(16) {
                0..=6 => {
                    let running = self.random(&[0, 0, Pad::B]);
                    let steps = 8 + self.dice.below(50) as usize;
                    self.hold(direction | running, steps);
                }
                7..=12 => self.tap(Pad::A),
                13 => self.tap(direction),
                14 => self.tap(Pad::B),
                _ => {
                    let rare = self.random(&[Pad::START, Pad::B, Pad::A, Pad::A]);
                    self.tap(rare);
                }
            }
        }
    }

    /// Gets back to where the player can walk. False if this takes too long.
    fn free(&mut self) -> bool {
        for _ in 0..60 {
            if self.game.idle() {
                return true;
            }
            let button = self.random(&[Pad::A, Pad::A, Pad::B, Pad::B, Pad::DOWN]);
            self.tap(button);
        }
        self.game.idle()
    }

    fn jump(&mut self, map: usize, (x, y): (i32, i32), facing: u8) {
        self.game.debug_event(Event::Go(map, x, y, facing));
        self.hold(0, 40);
    }

    fn finish(mut self) -> String {
        self.saves.text(&self.game.to_save());
        // Numbers only: what a field or a menu is called may change.
        let state = self.game.debug();
        self.saves.text(
            &state
                .split(' ')
                .filter(|word| word.contains(|c: char| c.is_ascii_digit()))
                .collect::<Vec<_>>()
                .join(" "),
        );
        format!("{} {:016x} {:016x} {:016x}", self.frames, self.pictures.0, self.sound.0, self.saves.0)
    }
}

/// A save with a bit of everything in it.
fn rich(stage: Stage) -> Game {
    let mut g = Game::new(9, None);
    let level = match stage {
        Stage::SettingOut => 0,
        Stage::HalfWay | Stage::Tangled(_) => 15,
        Stage::Finished => 30,
    };
    g.party = [(3, 18), (10, 8), (7, 14), (17, 20), (13, 16)].map(|(kin, l)| Kin::new(kin, l + level)).to_vec();
    (g.party[1].hp, g.party[2].hp, g.party[4].status) = (9, 0, Status::Scorch);
    (g.party[0].charm, g.party[0].temper, g.party[0].train, g.party[1].gild) = (3, 3, [4, 0, 9, 1], true);
    g.lodge = vec![Kin::new(22, 9), Kin::new(18, 12), Kin::new(100, 40)];
    for (i, n) in g.bag.iter_mut().enumerate() {
        *n = [4, 2, 0, 1, 6][i % 5];
    }
    (g.coins, g.mats, g.difficulty) = (2640, [9, 14, 26, 12], 1);
    (g.charms[1], g.charms[8]) = (1, 2);
    (g.quests[0], g.quests[2], g.quests[4]) = ((1, 0), (1, 6), (2, 0));
    for i in 0..N_COMMON {
        (g.seen[i], g.friend[i]) = (i != 16, i % 3 != 1);
    }
    g.flags[F_START] = true;
    let mut set = |flags: &mut dyn Iterator<Item = usize>| flags.for_each(|f| g.flags[f] = true);
    match stage {
        Stage::SettingOut => {}
        Stage::HalfWay => {
            set(&mut (0..14).chain([F_BEACON, F_BEACON + 1]));
            set(&mut (0..4).map(|k| skills::F_SKILL + k));
        }
        Stage::Finished => {
            set(&mut (0..KEEPERS.len()).chain([F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]));
            set(&mut (0..skills::N_SKILLS).map(|k| skills::F_SKILL + k));
            set(&mut [lanternkin::features::bicycle::F_BIKE].into_iter());
            g.been.fill(true);
        }
        Stage::Tangled(seed) => {
            let mut dice = Rng(seed * 7919 + 1);
            for f in (0..N_FLAGS).filter(|f| *f != F_START) {
                g.flags[f] = dice.pct(50);
            }
        }
    }
    g
}

/// The same save, standing somewhere else.
fn placed(save: &str, map: usize, (x, y): (i32, i32), facing: u8) -> String {
    let line = |l: &str| {
        if l.starts_with("pos ") {
            format!("pos {map} {x} {y} {facing}\n")
        } else {
            format!("{l}\n")
        }
    };
    save.lines().map(line).collect::<String>() + "corrie 1\n"
}

/// A free tile beside this one, and which way to face from there.
fn beside(g: &Game, map: usize, (x, y): (i32, i32)) -> Option<((i32, i32), u8)> {
    [DOWN, UP, LEFT, RIGHT].into_iter().find_map(|d| {
        let (dx, dy) = delta(d);
        let spot = (x + dx, y + dy);
        (!g.blocked(map, spot.0, spot.1) && MAPS[map].ent(spot.0, spot.1).is_none()).then_some((spot, d ^ 1))
    })
}

fn walkable(map: usize) -> (i32, i32) {
    let m = &MAPS[map];
    let (w, h) = (m.w(), m.h());
    let open = |&(x, y): &(i32, i32)| !solid(m.tile(x, y)) && m.ent(x, y).is_none();
    let far = |&(x, y): &(i32, i32)| (x - w / 2).pow(2) + (y - h / 2).pow(2);
    (0..w * h)
        .map(|i| (i % w, i / w))
        .filter(open)
        .min_by_key(far)
        .expect("every map has room to stand")
}

// ---------------------------------------------------------------- scenarios
/// Walks up to everybody and everything on a map and presses A.
fn touch(map: usize, stage: Stage) -> String {
    let start = walkable(map);
    let mut p = Player::at(stage, map, start, DOWN);
    for (mark, ..) in MAPS[map].entities {
        let Some(target) = MAPS[map].find(*mark) else { continue };
        let Some((spot, facing)) = beside(&p.game, map, target) else { continue };
        if !p.free() {
            p.saves.text(&p.game.to_save());
            let (pictures, sound, saves, frames) = (p.pictures, p.sound, p.saves, p.frames);
            p = Player::at(stage, map, start, DOWN);
            (p.pictures.0, p.sound.0, p.saves.0) =
                (p.pictures.0 ^ pictures.0, p.sound.0 ^ sound.0, p.saves.0 ^ saves.0);
            p.frames += frames;
        }
        p.jump(map, spot, facing);
        // Walks into it, for doors and things that lie flat, and then talks.
        p.hold(BUTTONS[facing as usize], 9);
        p.taps(Pad::A, 28);
    }
    p.finish()
}

fn explore(map: usize, stage: Stage, frames: usize) -> String {
    let mut p = Player::at(stage, map, walkable(map), DOWN);
    p.wander(frames);
    p.finish()
}

/// The title screen, a new game, Nana's words, the first kin and the first steps.
fn begin(seed: u64) -> String {
    let mut p = Player::new(Game::new(seed, None), seed);
    p.every = 6;
    p.hold(0, 90);
    p.game.host.set_notice("A note from the shell.");
    p.hold(0, 20);
    p.tap(Pad::A);
    p.hold(0, 60);
    p.taps(Pad::A, 60);
    let kin = MAPS[LODGE].find(['3', '4', '5'][seed as usize % 3]).expect("three kin wait by the hearth");
    let (spot, facing) = beside(&p.game, LODGE, kin).expect("they can be reached");
    p.jump(LODGE, spot, facing);
    p.taps(Pad::A, 60);
    p.free();
    p.jump(FERN, walkable(FERN), UP);
    p.wander(2500);
    p.finish()
}

/// Opens an entry of the main menu and presses things there.
fn menu(entry: usize, stage: Stage) -> String {
    let mut p = Player::at(stage, HMOSS, (6, 4), UP);
    p.every = 5;
    for pass in 0..3 {
        p.free();
        p.tap(Pad::START);
        p.taps(Pad::DOWN, entry);
        p.tap(Pad::A);
        p.taps(Pad::DOWN, pass);
        for _ in 0..70 {
            let button = p.random(&[Pad::A, Pad::A, Pad::UP, Pad::DOWN, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::B]);
            p.tap(button);
        }
        p.taps(Pad::B, 4);
    }
    p.finish()
}

/// Each page about a kin in turn, and each row of it.
fn kin_pages(action: usize) -> String {
    let mut p = Player::at(Stage::Finished, HMOSS, (6, 4), UP);
    p.every = 3;
    p.game.leaf.fill(true);
    p.tap(Pad::START);
    p.tap(Pad::A);
    p.tap(Pad::A);
    p.taps(Pad::DOWN, action);
    p.tap(Pad::A);
    for _ in 0..10 {
        p.tap(Pad::DOWN);
        p.tap(Pad::RIGHT);
        p.tap(Pad::A);
        p.tap(Pad::B);
    }
    p.finish()
}

/// Something that happens in a scene, by itself.
fn event(make: fn() -> Event) -> String {
    let mut p = Player::at(Stage::HalfWay, HMOSS, (6, 4), UP);
    p.every = 5;
    p.game.debug_event(make());
    p.hold(0, 250);
    for _ in 0..80 {
        let button = p.random(&[Pad::A, Pad::A, Pad::A, Pad::DOWN, Pad::UP, Pad::RIGHT, Pad::LEFT, Pad::B]);
        p.tap(button);
    }
    p.finish()
}

fn scene(make: fn() -> Event, frames: usize) -> String {
    let mut p = Player::at(Stage::Finished, TALLOW, walkable(TALLOW), UP);
    p.every = 24;
    p.game.debug_event(make());
    p.hold(0, frames);
    p.finish()
}

/// Fights with random but sensible buttons until it is over, and a little beyond.
fn battle(p: &mut Player) {
    p.every = 61;
    for _ in 0..40 {
        if p.game.in_battle() {
            break;
        }
        p.tap(Pad::A);
    }
    for _ in 0..500 {
        if !p.game.in_battle() {
            break;
        }
        let button = p.random(&[Pad::A, Pad::A, Pad::A, Pad::A, Pad::DOWN, Pad::RIGHT, Pad::LEFT, Pad::B]);
        p.tap(button);
    }
    p.taps(Pad::A, 40);
}

fn duel(flag: usize) -> String {
    let mut p = Player::at(Stage::HalfWay, FERN, walkable(FERN), UP);
    p.game.duel(flag);
    battle(&mut p);
    p.finish()
}

fn foe(foe: Foe, kin: u16, map: usize) -> String {
    let mut p = Player::at(Stage::HalfWay, map, walkable(map), UP);
    p.game.debug_event(Event::Fight(foe, vec![Kin::new(kin, 30)]));
    battle(&mut p);
    p.finish()
}

fn pastime(which: usize) -> String {
    let map = [WICK, MOSS, CKILN, WICK, WICK, WICK][which];
    let mut p = Player::at(Stage::HalfWay, map, walkable(map), UP);
    p.every = 10;
    p.game.party[2].heal_full();
    p.game.debug_event(Event::Play(which));
    p.hold(0, 60);
    for i in 0..3600 {
        let wild = if i % 7 == 0 { p.random(&BUTTONS) } else { 0 };
        let coach = p.game.pastime().map_or(0, |play| play.coach());
        p.frame(if i % 900 > 700 { wild } else { coach });
    }
    for _ in 0..12 {
        p.tap(Pad::B);
        p.taps(Pad::DOWN, 1);
        p.tap(Pad::A);
    }
    p.finish()
}

/// A visit to Candlewood, guided by its own coach, with a clumsy spell now and then.
fn wood(line: &str, clumsy: bool) -> String {
    let (x, y) = MAPS[CANDLEWOOD].find('K').expect("the keeper waits at the gate");
    let save = placed(&rich(Stage::HalfWay).to_save(), CANDLEWOOD, (x - 1, y), RIGHT);
    let save: String = save
        .lines()
        .map(|l| {
            if l.starts_with("candlewood ") {
                format!("{line}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let mut p = Player::load(&save, 5);
    for i in 0..5200 {
        let coach = match p.game.in_wood() {
            Some(candlewood::Inside::Walk(visit)) => visit.coach(),
            _ if i % 6 < 3 => Pad::A,
            _ => 0,
        };
        let astray = clumsy && i % 400 > 330;
        let button = if astray {
            [Pad::RIGHT, Pad::A, Pad::START, Pad::LEFT][i / 20 % 4]
        } else {
            coach
        };
        p.frame(button);
    }
    p.finish()
}

fn candlewood_book() -> String {
    let (x, y) = MAPS[CANDLEWOOD].find('B').expect("the book lies at the gate");
    let save = placed(&rich(Stage::HalfWay).to_save(), CANDLEWOOD, (x - 1, y), RIGHT);
    let save: String = save
        .lines()
        .map(|l| {
            if l.starts_with("candlewood ") {
                "candlewood 9 7 2047 1365 1911\n".into()
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let mut p = Player::load(&save, 5);
    p.taps(Pad::A, 20);
    for _ in 0..60 {
        let button = p.random(&BUTTONS);
        p.tap(button);
    }
    p.finish()
}

/// Up and down a road on the bicycle.
fn bicycle(map: usize) -> String {
    let mut p = Player::at(Stage::Finished, map, walkable(map), DOWN);
    p.every = 9;
    p.tap(Pad::B);
    for _ in 0..60 {
        let direction = p.random(&BUTTONS);
        let frames = 10 + p.dice.below(50) as usize;
        p.hold(direction, frames);
        if p.dice.pct(10) {
            p.tap(Pad::B);
        }
        if p.game.in_battle() || p.dice.pct(20) {
            p.free();
        }
    }
    p.finish()
}

/// A save from long ago, and what becomes of it.
fn old_save() -> String {
    let mut p = Player::load(include_str!("old_save.txt"), 3);
    p.wander(600);
    p.finish()
}

/// What the shell sees when it can't save, and the game's list of controls.
fn shell() -> String {
    let mut p = Player::new(Game::new(4, None), 4);
    p.every = 4;
    p.game.host.controls = vec![("Move".into(), "Arrows".into()), ("Talk".into(), "Z".into())];
    p.game.host.open = true;
    p.hold(0, 10);
    p.tap(Pad::A);
    p.tap(Pad::A);
    p.taps(Pad::A, 30);
    p.game.save_done(Err("The disk is full.".into()));
    p.hold(0, 60);
    p.taps(Pad::A, 5);
    p.finish()
}

/// Beaten keepers who want a rematch: their marks on the maps, and the word about them.
fn rekindled(map: usize) -> String {
    let mut game = rich(Stage::Finished);
    let days = |n: i32, save: String| -> String {
        let mut g = Game::new(3, Some(&save));
        g.village.pass(n * village::DAY);
        g.to_save()
    };
    game.village.pass(village::DAY);
    let save = placed(&days(30, days(1, game.to_save())), map, walkable(map), DOWN);
    let mut p = Player::load(&save, 11);
    p.every = 7;
    for (mark, _, who) in MAPS[map].entities {
        let Entity::Keeper(..) = who else { continue };
        let Some((spot, facing)) = MAPS[map].find(*mark).and_then(|at| beside(&p.game, map, at)) else {
            continue;
        };
        if !p.free() {
            break;
        }
        p.jump(map, spot, facing);
        p.hold(0, 60);
        p.taps(Pad::A, 30);
    }
    p.finish()
}

/// A slice of the species: how each grows, and its portrait. Solmark's kin are a slice of their own, after the others.
fn species(part: usize) -> String {
    let (mut pictures, mut numbers) = (Print::new(), Print::new());
    let slice = |sp: &usize| if *sp < FIRST_OF_SOLMARK { sp % PARTS } else { PARTS };
    for sp in (0..SPECIES.len()).filter(|sp| slice(sp) == part) {
        for level in [1, 12, 25, 37, 50] {
            let k = Kin::wild(sp as u16, level, &mut Rng(sp as u64 * 64 + level as u64 + 1));
            let born = format!("{:?} {} {:?} {} {}", k.moves, k.temper, k.gift, k.gild, k.knack);
            numbers.text(&format!("{born} {} {} {} {}", k.max_hp(), k.stat(0), k.stat(1), k.stat(2)));
        }
        numbers.text(&format!("{:?} {:?}", learnset(sp), skills::skills_of(sp)));
        for size in [24, 96] {
            for p in &kin::art::render(sp, size).px {
                pictures.add(*p as u64);
            }
        }
    }
    format!("0 {:016x} {:016x} {:016x}", pictures.0, 0, numbers.0)
}

const PARTS: usize = 6;

type Scenario = Box<dyn Fn() -> String + Send + Sync>;
fn scenarios() -> Vec<(String, Scenario)> {
    let mut all: Vec<(String, Scenario)> = vec![];
    let mut add = |name: String, play: Scenario| all.push((name.replace(' ', "_"), play));
    for map in 0..MAPS.len() {
        let name = MAPS[map].name;
        add(format!("touch/{map:02}-{name}/finished"), Box::new(move || touch(map, Stage::Finished)));
        add(format!("touch/{map:02}-{name}/tangled"), Box::new(move || touch(map, Stage::Tangled(map as u64))));
        add(format!("walk/{map:02}-{name}/start"), Box::new(move || explore(map, Stage::SettingOut, 500)));
        add(format!("walk/{map:02}-{name}/finished"), Box::new(move || explore(map, Stage::Finished, 900)));
        add(
            format!("walk/{map:02}-{name}/tangled"),
            Box::new(move || explore(map, Stage::Tangled(map as u64 + 100), 900)),
        );
    }
    for map in [puzzle::ROOMS.iter().map(|r| r.map).collect::<Vec<_>>(), vec![LONGWATCH, LAMPROOM]].concat() {
        add(
            format!("long-walk/{map:02}-{}", MAPS[map].name),
            Box::new(move || explore(map, Stage::HalfWay, 3000)),
        );
    }
    for seed in 0..3 {
        add(format!("begin/{seed}"), Box::new(move || begin(seed)));
    }
    for entry in 0..10 {
        add(format!("menu/{entry}/half-way"), Box::new(move || menu(entry, Stage::HalfWay)));
        add(format!("menu/{entry}/finished"), Box::new(move || menu(entry, Stage::Finished)));
        add(format!("menu/{entry}/tangled"), Box::new(move || menu(entry, Stage::Tangled(3))));
    }
    for action in 0..8 {
        add(format!("kin-page/{action}"), Box::new(move || kin_pages(action)));
    }
    let events: [(&str, fn() -> Event); 17] = [
        ("shop", || Event::Shop),
        ("lodge", || Event::Lodge),
        ("market", || Event::Market(0)),
        ("market-2", || Event::Market(2)),
        ("lesson", || Event::Lesson(3)),
        ("tutor", || Event::Tutor(0)),
        ("tutor-2", || Event::Tutor(2)),
        ("flame", || Event::Flame),
        ("name", || Event::Name((false, 0))),
        ("evolve", || Event::Evolve(1, 0, 11, false)),
        ("evolve-stone", || Event::Evolve(0, 0, 11, true)),
        ("light", || Event::Light(2, 0)),
        ("accept", || Event::Accept(5)),
        ("reward", || Event::Reward(2)),
        ("charm", || Event::Charm(4)),
        ("join", || Event::Join(30, 12)),
        ("skill", || Event::Skill(skills::Act::Learn(4))),
    ];
    for (name, make) in events {
        add(format!("event/{name}"), Box::new(move || event(make)));
    }
    add("scene/ending".into(), Box::new(|| scene(|| Event::Ending, 2200)));
    add("scene/dawn".into(), Box::new(|| scene(|| Event::Show(story::farwick::dawn_for_pictures()), 900)));
    add(
        "scene/morning".into(),
        Box::new(|| scene(|| Event::Show(story::watch::morning_for_pictures()), 1300)),
    );
    for flag in (0..KEEPERS.len()).chain(story::duels().map(|d| d.flag)) {
        add(format!("duel/{flag:03}-{}", keeper(flag).expect("a keeper").name), Box::new(move || duel(flag)));
    }
    for flag in (0..N_FLAGS).filter(|f| story::trick(*f).is_some() && keeper(*f).is_none()) {
        add(
            format!("legend/{flag:03}"),
            Box::new(move || foe(Foe::Rare(flag), (FIRST_OF_SOLMARK - 1 - flag % 3) as u16, RIME)),
        );
    }
    add("battle/boss".into(), Box::new(|| foe(Foe::Boss, 24, TALLOW)));
    add("battle/trial".into(), Box::new(|| foe(Foe::Trial(4), 40, TALLOW)));
    for (i, map) in [FERN, CAVE, SHORE, MARSH, RIME].into_iter().enumerate() {
        add(format!("battle/wild-{i}"), Box::new(move || foe(Foe::Wild, 30 + 37 * i as u16, map)));
    }
    for (which, name) in ["fishing", "race", "glass"].into_iter().enumerate() {
        debug_assert!(which <= village::GLASS);
        add(format!("pastime/{name}"), Box::new(move || pastime(which)));
    }
    add("pastime/shadows".into(), Box::new(|| pastime(village::SHADOWS)));
    add("candlewood/first".into(), Box::new(|| wood("candlewood 0 0 0 0 0", false)));
    add("candlewood/later".into(), Box::new(|| wood("candlewood 3 7 4095 0 0 9000 2 0 0 1 1 1 0", false)));
    add("candlewood/clumsy".into(), Box::new(|| wood("candlewood 1 7 4095 7 0 5000 0 0 0 1 0 2 0", true)));
    add("candlewood/book".into(), Box::new(candlewood_book));
    for map in [KILN, CAVE, MOSS, FERN, WICK] {
        add(format!("bicycle/{map:02}-{}", MAPS[map].name), Box::new(move || bicycle(map)));
    }
    for map in (0..MAPS.len()).filter(|m| MAPS[*m].entities.iter().any(|e| matches!(e.2, Entity::Keeper(..)))) {
        add(format!("rekindled/{map:02}-{}", MAPS[map].name), Box::new(move || rekindled(map)));
    }
    for part in 0..=PARTS {
        add(format!("species/{part}"), Box::new(move || species(part)));
    }
    add("old-save".into(), Box::new(old_save));
    add("shell".into(), Box::new(shell));
    all
}

/// Plays them all, side by side, and gives one line for each.
fn play_all() -> Vec<String> {
    let all = scenarios();
    let lines = Mutex::new(vec![String::new(); all.len()]);
    let next = AtomicUsize::new(0);
    let hands = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|scope| {
        for _ in 0..hands {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some((name, play)) = all.get(i) else { break };
                let line = format!("{name} {}", play());
                lines.lock().unwrap()[i] = line;
            });
        }
    });
    lines.into_inner().unwrap()
}

/// How this computer's maths library rounds. Pictures and sound use sines and powers, whose last digit differs between
/// systems.
fn maths() -> String {
    let mut print = Print::new();
    for i in 0..20_000 {
        let x = std::hint::black_box(i as f32 * 0.0137);
        for y in [x.sin(), x.cos(), x.powf(1.6), (-x * 0.1).exp(), x.sqrt(), x.atan2(3.0), (x + 1.0).ln(), x.tanh()] {
            print.add(y.to_bits() as u64);
        }
    }
    format!("maths {:016x}", print.0)
}

#[test]
fn the_game_looks_sounds_and_saves_as_recorded() {
    let mut now = vec![maths()];
    now.extend(play_all());
    if std::env::var("GOLDEN").is_ok_and(|v| v == "record") {
        std::fs::write(RECORD, now.join("\n") + "\n").expect("tests/golden.txt can be written");
        return;
    }
    let record = std::fs::read_to_string(RECORD).expect("tests/golden.txt");
    let then: Vec<&str> = record.lines().collect();
    let same_maths = then.first() == Some(&now[0].as_str());
    if !same_maths {
        println!(
            "This computer rounds sines and powers differently from the one that made the recording, so only saves \
            are compared."
        );
    }
    let names =
        |lines: &[&str]| lines.iter().skip(1).filter_map(|l| l.split(' ').next()).map(String::from).collect::<Vec<_>>();
    let now: Vec<&str> = now.iter().map(|l| l.as_str()).collect();
    assert_eq!(names(&then), names(&now), "the list of scenarios has changed: {HOW}");
    let mut report = String::new();
    for (was, is) in then.iter().zip(&now).skip(1) {
        let (was, is): (Vec<&str>, Vec<&str>) = (was.split(' ').collect(), is.split(' ').collect());
        let parts = ["", "length", "pictures", "sound", "saves"];
        let compared = if same_maths { 1..5 } else { 4..5 };
        let differ: Vec<&str> = compared.filter(|i| was.get(*i) != is.get(*i)).map(|i| parts[i]).collect();
        if !differ.is_empty() {
            writeln!(report, "  {}: {}", is[0], differ.join(", ")).unwrap();
        }
    }
    let count = report.lines().count();
    assert!(count == 0, "{count} of {} scenarios are not as recorded:\n{report}{HOW}", now.len() - 1);
}

const HOW: &str = "If that is what you wanted, run: GOLDEN=record cargo test --test golden";
