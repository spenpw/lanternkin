//! A bot plays the real game through its buttons only: walking, talking, fighting, to the credits.
use lanternkin::{battle::*, data::*, game::*, maps::*};
use std::collections::{HashMap, VecDeque};

struct Bot { g: Game, frames: u64, log: Vec<String>, losses: u32, flip: bool }
const BTN: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];

/// Pick the next button for the battle screen: steer to the strongest affordable move.
fn fight(a: &lanternkin::arena::Arena) -> u16 {
    let steer = |cur: usize, to: usize, cols: usize| {
        if cur == to { Pad::A } else if cur / cols < to / cols { Pad::DOWN } else if cur / cols > to / cols { Pad::UP } else if cur < to { Pad::RIGHT } else { Pad::LEFT }
    };
    let k = a.b.kin(0);
    match a.screen() {
        (0, _) => Pad::A,
        (1, c) => steer(c, 0, 3),
        (2, c) => {
            let best = (0..k.moves.len()).filter(|&i| a.b.affordable(0, i)).max_by_key(|&i| (a.b.estimate(0, &MOVES[k.moves[i] as usize]) * 10.0) as i32);
            steer(c, best.unwrap(), 2)
        }
        (3, c) => if a.b.mine[c].alive() { Pad::A } else { Pad::DOWN },
        _ => Pad::B,
    }
}

impl Bot {
    fn t(&mut self, b: u16) {
        self.g.tick(b);
        self.frames += 1;
        assert!(self.frames < 1_500_000, "stuck: {:#?}\n{} at {} {},{}", self.log, self.g.debug(), self.g.m().name, self.g.x, self.g.y);
    }
    /// Mash A until the overworld is ready for input. In battle that means attacking with the remembered move.
    fn settle(&mut self) {
        let mut party = self.g.party.iter().map(|k| k.lvl).max().unwrap_or(0);
        while !self.g.idle() {
            self.flip = !self.flip;
            let b = if self.flip { Pad::A } else { 0 };
            let b = if self.flip { self.g.arena().map_or(b, fight) } else { 0 };
            self.t(b);
        }
        self.t(0);
        let now = self.g.party.iter().map(|k| k.lvl).max().unwrap_or(0);
        if now > party { party = now; self.log.push(format!("lvl {party}")); }
    }
    fn path(&self, m: usize, goal: impl Fn(i32, i32) -> bool) -> Option<Vec<u8>> {
        let start = (self.g.x, self.g.y);
        let mut from: HashMap<(i32, i32), ((i32, i32), u8)> = HashMap::new();
        let mut q = VecDeque::from([start]);
        while let Some(p) = q.pop_front() {
            if goal(p.0, p.1) && p != start {
                let (mut v, mut c) = (vec![], p);
                while c != start { let (b, d) = from[&c]; v.push(d); c = b; }
                v.reverse();
                return Some(v);
            }
            if p != start && matches!(MAPS[m].ent(p.0, p.1), Some(Ent::Warp(..))) { continue; }
            for d in 0..4u8 {
                let (dx, dy) = delta(d);
                let n = (p.0 + dx, p.1 + dy);
                if n != start && !from.contains_key(&n) && !self.g.blocked(m, n.0, n.1) { from.insert(n, (p, d)); q.push_back(n); }
            }
        }
        None
    }
    fn step(&mut self, d: u8) {
        let at = (self.g.map, self.g.x, self.g.y);
        for _ in 0..200 {
            self.t(BTN[d as usize] | Pad::B);
            if (self.g.map, self.g.x, self.g.y) != at || !self.g.idle() { break; }
        }
        self.settle();
    }
    /// Walk to a tile next to marker `c` and interact, or onto it if it is a warp. False if we were carried off.
    fn visit(&mut self, c: char) -> bool {
        let m = self.g.map;
        let (tx, ty) = MAPS[m].find(c).unwrap();
        let warp = matches!(MAPS[m].ent(tx, ty), Some(Ent::Warp(..)));
        let counter = matches!(MAPS[m].ent(tx, ty), Some(Ent::Shop(_)));
        loop {
            if self.g.map != m { return warp; }
            let near = |x: i32, y: i32| if warp { MAPS[m].raw(x, y) == c } else if counter { (x, y) == (tx, ty + 2) } else { (0..4u8).any(|d| { let q = delta(d); MAPS[m].raw(x + q.0, y + q.1) == c }) };
            if !warp && near(self.g.x, self.g.y) { break; }
            let p = self.path(m, near).unwrap_or_else(|| panic!("no path to {c} on {} from {},{}\n{:#?}", MAPS[m].name, self.g.x, self.g.y, self.log));
            self.step(p[0]);
        }
        let (tx, ty) = if counter { (tx, ty) } else { (0..4u8).map(delta).map(|q| (self.g.x + q.0, self.g.y + q.1)).find(|q| MAPS[m].raw(q.0, q.1) == c).unwrap() };
        let (dx, dy) = (tx - self.g.x, ty - self.g.y);
        let d = if dy < 0 { UP } else if dy > 0 { DOWN } else if dx < 0 { LEFT } else { RIGHT };
        for _ in 0..3 { if self.g.dir != d { self.t(BTN[d as usize]); self.settle(); } }
        self.t(0);
        self.t(Pad::A);
        self.settle();
        true
    }
    /// Pace about in the grass until the lead kin reaches `lvl`, resting by hand when hurt.
    fn train(&mut self, lvl: u8) {
        let m = self.g.map;
        while self.g.party[0].lvl < lvl && self.g.map == m {
            if self.g.party[0].hp * 5 < self.g.party[0].max_hp() * 2 { return; }
            let p = self.path(m, |x, y| wild_tile(MAPS[m].tile(x, y)) && !matches!(MAPS[m].ent(x, y), Some(Ent::Warp(..))));
            self.step(p.expect("grass")[0]);
        }
    }
}

fn play(starter: char, seed: u64) -> Bot {
    let mut b = Bot { g: Game::new(seed, None), frames: 0, log: vec![], losses: 0, flip: false };
    b.g.drawing = false;
    for _ in 0..30 { b.t(0); }
    b.t(Pad::A);
    b.settle();
    // World route: (map, marker to use next). The bot replans from wherever it wakes up.
    let route: &[(usize, &[char], char)] = &[(WICK, &[], '2'), (LODGE, &[], starter)];
    for (m, _, c) in route { assert_eq!(b.g.map, *m); assert!(b.visit(*c)); }
    assert_eq!(b.g.party.len(), 1);
    assert!(b.visit('1'));
    let (mut last_home, mut target) = (0u32, 0u8);
    while !b.g.flags[F_END] {
        let f = |i: usize| b.g.flags[i];
        let stage = (0..3).filter(|i| f(F_BEACON + i)).count();
        let need = [10u8, 17, 22, 26][stage] + target.min(6);
        let hurt = b.g.party[0].hp * 5 < b.g.party[0].max_hp() * 2;
        let low = b.g.party[0].lvl < need;
        let before = b.g.flags.iter().filter(|x| **x).count();
        let m = b.g.map;
        // Nearest grass route and hearth for each stage of the story.
        let go = match (stage, m) {
            (_, LODGE) => { b.visit('2'); b.g.party.iter_mut().for_each(|k| k.heal_full()); '1' }
            (_, COTTAGE) => '1',
            (_, HMOSS | HKILN | HSALT) => { b.visit('2'); '1' }
            (_, WICK) => if hurt { '2' } else { '1' },
            (0, FERN) => if hurt { '2' } else if low { b.train(need); continue } else { '2' },
            (0, MOSS) => if hurt { '2' } else if low { '1' } else { '4' },
            (_, FERN) => '2',
            (_, MOSS) => if hurt { '2' } else { '3' },
            (1, CAVE) => if hurt { '2' } else if low { b.train(need); continue } else { '2' },
            (1, KILN) => if hurt { '2' } else if low { '1' } else { '4' },
            (_, CAVE) => '2',
            (_, KILN) => if hurt { '2' } else { '3' },
            (2, SHORE) => if hurt { '2' } else if low { b.train(need); continue } else { '2' },
            (2, SALT) => if hurt { '2' } else if low { '1' } else { '4' },
            (_, SHORE) => '2',
            (_, SALT) => if hurt { '2' } else { '3' },
            (_, MARSH) => if hurt { '1' } else if low { b.train(need); continue } else { '2' },
            (_, TALLOW) => if hurt { '1' } else { '3' },
            x => panic!("no plan for {x:?}"),
        };
        b.visit(go);
        let after = b.g.flags.iter().filter(|x| **x).count();
        if after > before { b.log.push(format!("{} flags at {} lvl {} t={}m", after, MAPS[m].name, b.g.party[0].lvl, b.frames / 3600)); target = 0; }
        else if "43".contains(go) && matches!(m, MOSS | KILN | SALT | TALLOW) && b.g.map != m || last_home > 3 { b.losses += 1; target += 1; last_home = 0; b.log.push(format!("lost at {}", MAPS[m].name)); }
        else { last_home = 0; }
    }
    b.settle();
    b
}

fn finishes(s: char, seed: u64) {
    let b = play(s, seed);
    eprintln!("starter {s}: {} min, {} losses, party {:?}, coins {}", b.frames / 3600, b.losses, b.g.party.iter().map(|k| (k.name(), k.lvl)).collect::<Vec<_>>(), b.g.coins);
    for l in &b.log { eprintln!("   {l}"); }
    assert!(b.g.party.iter().chain(&b.g.lodge).any(|k| k.name() == "Dawnhart"));
    let s = b.g.to_save();
    assert_eq!(Game::new(1, Some(&s)).to_save(), s);
}
#[test]
fn cobbin_can_finish() { finishes('3', 40) }
#[test]
fn crickle_can_finish() { finishes('4', 41) }
#[test]
fn tuffet_can_finish() { finishes('5', 42) }

fn mash(seed: u64) {
    {
        let mut r = Rng(seed * 7919 + 3);
        let mut g = Game::new(seed + 1, None);
        let mut b = 0;
        for i in 0..20_000u32 {
            if i % 7 == 0 { b = if r.pct(35) { 0 } else { 1 << r.below(8) } }
            if i == 3000 && g.party.is_empty() {
                g.party = vec![Kin::new(0, 12), Kin::new(12, 5)];
                g.flags[F_START] = true;
                for k in 0..6 { g.bag[k] = 9; }
            }
            g.tick(b);
        }
    }
}

#[test]
fn mash_0() { mash(0) }
#[test]
fn mash_1() { mash(1) }
#[test]
fn mash_2() { mash(2) }
#[test]
fn mash_3() { mash(3) }

#[test]
fn bad_saves_are_rejected() {
    let good = "lanternkin 1\npos 0 6 9 1\nhome 1 7 7\nparty 0,5,0,20,0,0.23";
    assert!(Game::new(1, None).load(good));
    for bad in ["", "nope", "lanternkin 1\npos 99 1 1 1", "lanternkin 1\nparty 300,5,0,9,0,1", "lanternkin 1\nparty 1", "lanternkin 1\npos 0 0 0 0"] {
        assert!(!Game::new(1, None).load(bad), "{bad:?}");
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
        for other in 0..3 { assert_eq!(h.flags[F_BEACON + other], other == n, "{}", KEEPERS[k].name); }
    }
}

#[test]
fn lanterns_befriend_and_types_are_consistent() {
    let mut r = Rng(9);
    let mut hits = 0;
    for _ in 0..300 {
        let mut foe = Kin::new(6, 4);
        foe.hp = 2;
        let mut b = Battle::new(Foe::Wild, vec![Kin::new(0, 6)], vec![foe]);
        b.turn(Action::Item(LANTERN, 0), &mut r);
        hits += (b.over == Some(Outcome::Caught)) as u32;
    }
    assert!(hits > 200, "{hits}");
    assert!(Ty::Tide.against(Ty::Ember) > 1.0 && Ty::Ember.against(Ty::Tide) < 1.0);
    for i in 0..SPECIES.len() { for l in [1u8, 5, 20, 50] {
        let k = Kin::new(i as u8, l);
        assert!((1..=4).contains(&k.moves.len()) && k.moves.iter().any(|&m| MOVES[m as usize].cost == 0 && MOVES[m as usize].pow > 0), "{} {l}", k.name());
    } }
}
#[test]
fn all_text_is_printable() {
    for m in MAPS { for (_, _, e) in m.ents { match e {
        Ent::Npc(_, _, t) => for (_, s) in *t { assert!(s.chars().all(lanternkin::gfx::has_glyph), "{s}") },
        Ent::Sign(s) => assert!(s.chars().all(lanternkin::gfx::has_glyph), "{s}"),
        _ => {}
    } } }
    for s in SPECIES.iter() { assert!(s.name.chars().chain(s.note.chars()).all(lanternkin::gfx::has_glyph), "{} {}", s.name, s.note); assert!(lanternkin::gfx::text_w(s.name) <= 88, "{} is too wide", s.name); }
    for q in QUESTS { for t in [q.name, q.ask, q.done, q.place] { assert!(t.chars().all(lanternkin::gfx::has_glyph), "{t}"); } assert!(MAPS.iter().any(|m| m.name == q.place), "{}", q.place); }
    for m in MOVES { assert!(lanternkin::gfx::text_w(m.desc) <= 250, "{} is too wide: {}", m.desc, lanternkin::gfx::text_w(m.desc)); }
    for t in CHARMS.iter().map(|c| c.desc).chain(ITEMS.iter().map(|i| i.desc)) { assert!(t.chars().all(lanternkin::gfx::has_glyph), "{t}"); }
    for k in KEEPERS { for s in [k.intro, k.beaten, k.after] { assert!(s.chars().all(lanternkin::gfx::has_glyph), "{s}") } }
}

/// A sensible player with three kin should usually, not always, beat each keeper.
#[test]
fn balance_report() {
    // Party the bot brings to the story's rivals; the isles' keepers meet four well-grown kin of their own level.
    let story: [&[(u8, u8)]; 11] = [&[(0, 5)], &[(2, 6), (6, 5)], &[(4, 10), (6, 9), (10, 8)], &[(0, 11), (10, 11), (6, 11)], &[(2, 12), (10, 12), (7, 13)],
        &[(5, 16), (11, 15), (19, 14)], &[(3, 17), (11, 16), (19, 15)], &[(1, 18), (11, 17), (13, 16)], &[(3, 22), (7, 21), (11, 21), (31, 20)], &[(5, 23), (17, 22), (11, 22)], &[(1, 25), (17, 25), (11, 24), (3, 24)]];
    let grown = |lvl: u8, pick: usize| -> (u8, u8) {
        let mut sp = [50u8, 59, 65, 68, 71, 56, 62, 98][pick % 8];
        while let Some((l, to)) = SPECIES[sp as usize].evo { if lvl >= l { sp = to } else { break } }
        (sp, lvl)
    };
    let mut r = Rng(77);
    let mut hard = vec![];
    for k in 0..=KEEPERS.len() {
        let boss = k == KEEPERS.len();
        let top = if boss { 24 } else { KEEPERS[k].team.iter().map(|t| t.1).max().unwrap() };
        let teams: Vec<Vec<(u8, u8)>> = if boss { vec![story[10].to_vec()] } else if k < 10 { vec![story[k].to_vec()] } else {
            let n = if top < 7 { 2 } else { 4 };
            (0..8).map(|p| (0..n).map(|j| grown(top - (j as u8 + 1) / 2, p + j * 3)).collect()).collect()
        };
        let (mut wins, mut turns) = (0, 0);
        for round in 0..200 {
            let (foe, theirs) = if boss { (Foe::Boss, vec![Kin::new(24, 24)]) } else { (Foe::Keeper(k), KEEPERS[k].team.iter().map(|t| Kin::new(t.0, t.1)).collect()) };
            let mut b = Battle::new(foe, teams[round % teams.len()].iter().map(|t| Kin::new(t.0, t.1)).collect(), theirs);
            let mut heals = 2;
            while b.over.is_none() {
                turns += 1;
                assert!(turns < 200 * 200, "endless battle vs {k}");
                if b.need_swap { let i = b.mine.iter().position(|k| k.alive()).unwrap(); b.send_in(i); continue; }
                let me = b.kin(0);
                if me.hp * 3 < me.max_hp() && heals > 0 { heals -= 1; let i = b.side[0].at; b.turn(Action::Item(if k > 5 { HONEY } else { DEW }, i), &mut r); continue; }
                let best = (0..me.moves.len()).filter(|&i| b.affordable(0, i)).max_by_key(|&i| b.estimate(0, &MOVES[me.moves[i] as usize]) as i32);
                b.turn(best.map_or(Action::Brace, Action::Move), &mut r);
                b.steps.clear();
            }
            wins += (b.over == Some(Outcome::Won)) as u32;
        }
        let name = if boss { "Umbrahart" } else { KEEPERS[k].name };
        eprintln!("{k:>2} {name:<18} lv{top} win {:>3}%  {:.1} turns", wins / 2, turns as f32 / 200.0);
        if wins / 2 < 45 { hard.push(name); }
    }
    assert!(hard.is_empty(), "too hard: {hard:?}");
}

/// Saves from before the big update load, and everything old in them survives.
#[test]
fn old_saves_still_load() {
    let old = format!("lanternkin 1\npos 9 7 10 0\nhome 12 6 4\ncoins 1234\nbag 3 2 1 4 5 6\nflags {}\nseen {}\nfriend {}\nopts 7 8 1\nparty 3,24,40,50,0,15.16.18.17\nparty 10,9,3,0,2,5.7\nlodge 25,25,0,70,0,34.35\n",
        "1".repeat(14) + &"0".repeat(66) + "11110" + &"0".repeat(6) + "1" + &"0".repeat(4), "1".repeat(26), "10".repeat(13));
    let g = Game::new(1, Some(&old));
    assert_eq!((g.map, g.x, g.y, g.coins), (TALLOW, 7, 10, 1234));
    assert_eq!(g.bag[..7], [3, 2, 1, 4, 5, 6, 0]);
    assert!(g.flags[13] && !g.flags[14] && g.flags[F_BEACON + 2] && !g.flags[F_END]);
    assert_eq!(g.party.iter().chain(&g.lodge).map(|k| (k.sp, k.lvl, k.temper, k.charm, k.gild)).collect::<Vec<_>>(), [(3, 24, 0, 0, false), (10, 9, 0, 0, false), (25, 25, 0, 0, false)]);
    assert_eq!(g.party[0].moves, [15, 16, 18, 17]);
    assert_eq!(g.party[0].gift, [7; 4]);
    assert_eq!(g.friend.iter().filter(|f| **f).count(), 13);
    assert_eq!(g.level, 1);
}
#[test]
fn new_saves_round_trip() {
    let mut g = Game::new(3, None);
    let mut k = Kin::wild(200, 31, &mut Rng(8));
    (k.charm, k.gild, k.train) = (7, true, [3, 20, 0, 8]);
    k.hp = k.max_hp();
    g.party = vec![k.clone()];
    g.lodge = vec![Kin::wild(255, 45, &mut Rng(4))];
    g.bag[13] = 2; g.charms[12] = 3; g.mats = [1, 2, 3, 4]; g.quests[9] = (1, 17); g.trial = 12; g.level = 2; g.flags[250] = true;
    let s = g.to_save();
    let h = Game::new(1, Some(&s));
    assert_eq!(h.to_save(), s);
    assert_eq!(h.party[0], k);
}
fn duel(sky: Weather, a: Kin, b: Kin) -> Battle { Battle::under(sky, Foe::Wild, vec![a], vec![b]) }
#[test]
fn weather_types_traits_and_reactions_change_damage() {
    let mv = |n: &str| MOVES.iter().find(|m| m.name == n).unwrap_or_else(|| panic!("{n}"));
    let ember = MOVES.iter().find(|m| m.ty == Ty::Ember && m.pow > 0).unwrap();
    let gale = MOVES.iter().find(|m| m.ty == Ty::Gale && m.pow > 0).unwrap();
    let _ = mv;
    let foe = || Kin::new(50, 20);
    let base = duel(Weather::Clear, Kin::new(56, 20), foe()).estimate(0, ember);
    assert!(duel(Weather::Sun, Kin::new(56, 20), foe()).estimate(0, ember) > base * 1.2);
    assert!(duel(Weather::Rain, Kin::new(56, 20), foe()).estimate(0, ember) < base * 0.8);
    let mut hot = foe(); hot.status = Status::Scorch;
    assert!(duel(Weather::Clear, Kin::new(56, 20), hot).estimate(0, gale) > duel(Weather::Clear, Kin::new(56, 20), foe()).estimate(0, gale) * 1.3);
    let mut held = Kin::new(56, 20); held.charm = WHETSTONE;
    assert!(duel(Weather::Clear, held, foe()).estimate(0, ember) > base * 1.1);
    let mut fit = Kin::new(56, 20); fit.train[1] = 20;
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
        let mut team = |c: u32| (0..c).map(|_| { let sp = r.below(256) as u8; let l = 3 + r.below(48) as u8; let mut k = Kin::wild(sp, l, &mut r); k.charm = r.below(13) as u8; k.hp = k.max_hp(); k }).collect::<Vec<_>>();
        let (a, b) = (team(1 + n % 4), team(1 + n % 3));
        let sky = [Weather::Clear, Weather::Sun, Weather::Rain, Weather::Gale, Weather::Fog][n as usize % 5];
        let mut b = Battle::under(sky, [Foe::Wild, Foe::Trial(9), Foe::Keeper(8), Foe::Rare(94)][n as usize % 4], a, b);
        let mut turns = 0;
        while b.over.is_none() {
            turns += 1;
            assert!(turns < 600, "battle {n} never ends: {:?} vs {:?}", b.kin(0), b.kin(1));
            if b.need_swap { let i = b.mine.iter().position(|k| k.alive()).unwrap(); b.send_in(i); continue; }
            let act = if r.pct(10) { Action::Brace } else { (0..b.kin(0).moves.len()).filter(|&i| b.affordable(0, i)).max_by_key(|_| r.below(99)).map_or(Action::Brace, Action::Move) };
            b.turn(act, &mut r);
            for s in 0..2 { let k = b.kin(s); assert!((0..=k.max_hp()).contains(&k.hp), "{k:?}"); }
            b.steps.clear();
        }
    }
}
/// Drives the real menus: heartstones, training, charms, crafting.
#[test]
fn menus_change_kin_as_promised() {
    let press = |g: &mut Game, b: u16| { g.tick(b); g.tick(0); g.tick(0); };
    let mut g = Game::new(5, None);
    g.drawing = false;
    g.party = vec![Kin::new(72, 30)];
    g.flags[F_START] = true;
    g.bag = [0; N_ITEMS];
    g.bag[COALHEART] = 1;
    g.charms[WARM_STONE as usize] = 1;
    g.mats = [9; 4];
    let s = g.to_save();
    let mut g = Game::new(6, Some(&s));
    g.drawing = false;
    press(&mut g, Pad::A);
    for _ in 0..200 { g.tick(0); }
    assert!(g.idle());
    // Train: one point into Attack.
    let atk = g.party[0].stat(0);
    for b in [Pad::START, Pad::A, Pad::A, Pad::DOWN, Pad::A, Pad::DOWN] { press(&mut g, b); }
    for _ in 0..12 { press(&mut g, Pad::RIGHT); }
    assert_eq!(g.party[0].train, [0, 12, 0, 0]);
    assert!(g.party[0].stat(0) > atk);
    press(&mut g, Pad::LEFT);
    assert_eq!(g.party[0].train[1], 11);
    press(&mut g, Pad::B);
    // Charm.
    for b in [Pad::A, Pad::DOWN, Pad::DOWN, Pad::A, Pad::DOWN, Pad::A] { press(&mut g, b); }
    assert_eq!((g.party[0].charm, g.charms[1]), (WARM_STONE, 0));
    // Craft two dewdrops.
    for b in [Pad::B, Pad::B, Pad::START, Pad::DOWN, Pad::DOWN, Pad::A, Pad::A] { press(&mut g, b); }
    assert_eq!((g.bag[DEW], g.mats), (2, [7, 9, 8, 9]), "{}", g.debug());
    // Heartstone from the bag.
    for b in [Pad::B, Pad::B, Pad::START, Pad::DOWN, Pad::A] { press(&mut g, b); }
    for _ in 0..COALHEART { press(&mut g, Pad::DOWN); }
    press(&mut g, Pad::A); press(&mut g, Pad::A);
    for _ in 0..600 { g.tick(0); }
    assert_eq!((g.party[0].name(), g.bag[COALHEART]), ("Cracklynx", 0));
    assert_eq!(g.party[0].charm, WARM_STONE);
}

/// Sails to every isle and side area, on foot, meeting every keeper, guardian, favour-asker and treasure there.
#[test]
fn everything_beyond_the_story_can_be_reached() {
    let mut h = Game::new(3, None);
    h.party = [52u8, 67, 94, 58, 91, 79].iter().map(|&s| Kin::new(s, 50)).collect();
    for f in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9] { h.flags[f] = true; }
    h.mats = [50; 4];
    h.friend.iter_mut().for_each(|f| *f = true);
    let s = h.to_save().replace("pos 0 6 9 1", &format!("pos {SALT} 12 9 1"));
    let mut b = Bot { g: Game::new(8, Some(&s)), frames: 0, log: vec![], losses: 0, flip: false };
    b.g.drawing = false;
    for _ in 0..30 { b.t(0); }
    b.t(Pad::A);
    b.settle();
    assert_eq!(b.g.map, SALT);
    // Walk the whole world, one map at a time, always toward the nearest place with something left to do.
    let mut done: std::collections::HashSet<(usize, char)> = Default::default();
    loop {
        b.g.party.iter_mut().for_each(|k| k.heal_full());
        let m = b.g.map;
        let todo = |m: usize, done: &std::collections::HashSet<(usize, char)>| MAPS[m].ents.iter().find(|e| !done.contains(&(m, e.0)) && matches!(e.2, Ent::Keeper(..) | Ent::Guardian(..) | Ent::Asker(..) | Ent::Item(..))).map(|e| e.0);
        if let Some(c) = todo(m, &done) {
            let home = |g: &Game| g.map;
            let ent = MAPS[m].ents.iter().find(|e| e.0 == c).unwrap().2;
            // Treasures vanish when taken, so ask first whether it is still there.
            if let Ent::Item(i, ..) = ent { if b.g.flags[item_flag(i)] { done.insert((m, c)); continue; } }
            b.visit(c);
            if let Ent::Asker(..) = ent { b.visit(c); }
            assert_eq!(home(&b.g), m, "lost a battle on {}", MAPS[m].name);
            done.insert((m, c));
            continue;
        }
        let mut from: HashMap<usize, (usize, char)> = HashMap::new();
        let mut q = VecDeque::from([m]);
        let mut goal = None;
        while let Some(x) = q.pop_front() {
            if todo(x, &done).is_some() { goal = Some(x); break; }
            for e in MAPS[x].ents { if let Ent::Warp(to, ..) = e.2 { if to == STAR && ![20, 24, 26].iter().all(|k| b.g.flags[*k]) { continue; } if to != m && !from.contains_key(&to) { from.insert(to, (x, e.0)); q.push_back(to); } } }
        }
        let Some(mut x) = goal else { break };
        let mut step = ' ';
        while x != m { (x, step) = from[&x]; }
        b.visit(step);
    }
    let g = &b.g;
    for k in 0..KEEPERS.len() { assert!(g.flags[k], "never met {}", KEEPERS[k].name); }
    for i in 0..50 { assert!(g.flags[item_flag(i)], "treasure {i} was never taken"); }
    assert!(g.quests.iter().all(|q| q.0 > 0), "{:?}", g.quests);
    assert!(g.quests.iter().filter(|q| q.0 == 2).count() >= 5, "{:?}", g.quests);
    // And the trial: four rounds or more with this party.
    let s = b.g.to_save().lines().map(|l| if l.starts_with("pos") { format!("pos {TALLOW} 7 10 0") } else { l.into() }).collect::<Vec<_>>().join("\n");
    b.g = Game::new(9, Some(&s));
    b.g.drawing = false;
    for _ in 0..30 { b.t(0); }
    b.t(Pad::A);
    b.settle();
    let coins = b.g.coins;
    b.visit('4');
    eprintln!("trial best {} coins +{} after {} min", b.g.trial, b.g.coins - coins, b.frames / 3600);
    assert!(b.g.trial >= 4 && b.g.map == TALLOW && b.g.coins > coins);
}

#[test]
fn a_or_an() {
    assert_eq!((a("Oak Button"), a("Emberseed"), a("Paper Lantern"), a("Ember")), ("an Oak Button".into(), "an Emberseed".into(), "a Paper Lantern".into(), "an Ember".into()));
}
