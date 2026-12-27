//! The Shuttered Hall in Kilnrow. Behind each of its windows waits a battle with a rule of its own, and everybody fights
//! at the same level. The player's kin only lend their shapes to it: whoever steps up to a window is a copy, so nothing
//! that happens in here is gained, lost or used up. Once every window has been won, the last one opens.
//!
//! What a battle for show means for the rest of the game is in game/fights.rs, and `WINDOWS` has the rules.
use crate::battle::{Battle, Foe, Rng};
use crate::data::*;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::Feature;
use crate::game::{Event, Game};
use crate::kin::Kin;
use crate::story::{grown, HOME_TOP};
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    maps: &[HALL_MAP],
    patches: &[Patch::Add(KILN, &[(15, 2)], '%', 'V', Warp(SHUTTERS, '1', UP))],
    save: |g| {
        if g.hall == Hall::default() {
            return String::new();
        }
        let numbers = g.hall.wins.iter().chain(&g.hall.last).map(|n| format!(" {n}"));
        format!("hall{}\n", numbers.collect::<String>())
    },
    load: |g, key, numbers| {
        if key == "hall" && numbers.len() == 2 * N {
            for i in 0..N {
                g.hall.wins[i] = numbers[i].clamp(0, 9999);
                g.hall.last[i] = numbers[N + i].max(0);
            }
        }
    },
    forget: |g| g.hall = Hall::default(),
    ready: |g, battle| {
        if let Foe::Window(window) = battle.foe {
            g.set_rules(window, battle);
        }
    },
    ..Feature::PLAIN
};

/// The level of everybody in here.
const LEVEL: u8 = 30;
/// Coins for a window, once each market day.
const PURSE: i32 = 200;
const N: usize = WINDOWS.len();
const LAST: usize = N - 1;
/// The gilded kin behind the last window, for whoever wins there first.
const PRIZE: u16 = 200;

/// Who may step up to a window.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    /// A team that the Hall lends out. The other side gets one like it.
    Lent,
    /// Kin that haven't grown yet.
    Small,
    /// Kin of the day's type.
    Colour,
    Anyone,
}

struct Window {
    name: &'static str,
    rule: &'static str,
    who: Who,
    /// Most kin on each side.
    size: usize,
    /// Strong types are weak in here, and weak ones strong.
    turned: bool,
    pair: bool,
    /// How well the other side plays, on top of what `Foe::Window` does anyway.
    skill: i32,
    /// For winning here the first time.
    charm: u8,
}

const WINDOWS: [Window; 6] = [
    Window {
        name: "Borrowed Light",
        rule: "You fight with three kin the Hall lends you. Nobody knows which until the shutter opens.",
        who: Who::Lent,
        size: 3,
        turned: false,
        pair: false,
        skill: 0,
        charm: FOCUS_KNOT,
    },
    Window {
        name: "Small Lights",
        rule: "Only for kin that have never grown into anything else. Being small is the whole point.",
        who: Who::Small,
        size: 3,
        turned: false,
        pair: false,
        skill: 5,
        charm: SWIFT_BELL,
    },
    Window {
        name: "One Colour",
        rule: "Everybody in there shares one type, on your side and on ours. It changes each market day.",
        who: Who::Colour,
        size: 3,
        turned: false,
        pair: false,
        skill: 5,
        charm: OAK_BUTTON,
    },
    Window {
        name: "Topsy-Turvy",
        rule: "Whatever is strong is weak in there, and whatever is weak is strong. Mind your habits.",
        who: Who::Anyone,
        size: 3,
        turned: true,
        pair: false,
        skill: 10,
        charm: WHETSTONE,
    },
    Window {
        name: "Side by Side",
        rule: "Two of yours against two of ours. The Hall lends you four.",
        who: Who::Lent,
        size: 4,
        turned: false,
        pair: true,
        skill: 5,
        charm: THORN_BAND,
    },
    Window {
        name: "The Last Shutter",
        rule: "Two against two, and topsy-turvy. The best four of your own, and the best of ours.",
        who: Who::Anyone,
        size: 4,
        turned: true,
        pair: true,
        skill: 25,
        charm: 0,
    },
];

const HALL_MAP: Map = Map {
    name: "The Shuttered Hall",
    biome: Biome::Indoor,
    tune: Tune::Kilnrow,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "||||||||||||||||",
        "|a_b_c__f__d_e_|",
        "|______________|",
        "|______rrr_____|",
        "|______rrr___2_|",
        "|______rrr_____|",
        "|p____________p|",
        "||||||||1|||||||",
    ],
    entities: &[
        ('1', 'x', Warp(KILN, '%', DOWN)),
        ('2', '_', Actor(LATCH, LEFT, |g, _| g.meet_latch())),
        ('a', '_', Thing(&FRAMES[0])),
        ('b', '_', Thing(&FRAMES[1])),
        ('c', '_', Thing(&FRAMES[2])),
        ('d', '_', Thing(&FRAMES[3])),
        ('e', '_', Thing(&FRAMES[4])),
        ('f', '_', Thing(&FRAMES[5])),
    ],
};

const LATCH: Look = look::wear(look::SHORT, [0xe8e4ec, 0x5a4a78, 0xb87a50, 0x3a3444]);

const fn shutter<const I: usize>() -> maps::Thing {
    maps::Thing {
        solid: true,
        draw: |g, c, _, t| draw_shutter(c, g.hall.look(I, g.village.day()), t),
        act: |g, _| g.knock(I),
    }
}

static FRAMES: [maps::Thing; N] =
    [shutter::<0>(), shutter::<1>(), shutter::<2>(), shutter::<3>(), shutter::<4>(), shutter::<5>()];

#[derive(Clone, Copy, PartialEq)]
enum Face {
    /// Nailed shut, until all the others have been won.
    Nailed,
    Waiting,
    /// Won before, and there is a new battle behind it.
    Ajar,
    /// Won today.
    Open,
}

/// What the save remembers for each window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hall {
    wins: [i32; N],
    /// The market day after the last win, so that 0 is never.
    last: [i32; N],
}

impl Hall {
    fn all_won(&self) -> bool {
        self.wins[..LAST].iter().all(|wins| *wins > 0)
    }

    fn look(&self, window: usize, day: i32) -> Face {
        if window == LAST && !self.all_won() {
            Face::Nailed
        } else if self.last[window] == day + 1 {
            Face::Open
        } else if self.wins[window] > 0 {
            Face::Ajar
        } else {
            Face::Waiting
        }
    }
}

/// Whether it uses anything that would be too much for the windows.
fn overgrown(kin: &Kin) -> bool {
    kin.moves.iter().any(|id| is_late_move(*id))
}

/// The same kin as it steps up to a window: at the Hall's level, rested, and with the moves that go with that. In the
/// place of a move from past level 50 comes one that it used before.
fn copy(kin: &Kin) -> Kin {
    let mut copy = kin.clone();
    if kin.level < LEVEL {
        copy.moves = Kin::new(kin.kind, LEVEL).moves;
    } else if overgrown(kin) {
        copy.moves.retain(|id| !is_late_move(*id));
        for id in Kin::new(kin.kind, HOME_TOP).moves {
            if copy.moves.len() < kin.moves.len() && !copy.moves.contains(&id) {
                copy.moves.push(id);
            }
        }
    }
    (copy.level, copy.xp, copy.status) = (LEVEL, 0, Status::Fine);
    copy.hp = copy.max_hp();
    copy
}

/// Neither grown from anything else nor done growing.
fn small(kind: u16) -> bool {
    let kin = &SPECIES[kind as usize];
    kin.evo.is_some() && !SPECIES.iter().any(|other| other.evo.is_some_and(|(_, into)| into == kind))
}

impl Game {
    /// The type that One Colour is about today.
    fn colour(&self) -> Ty {
        const COLOURS: [Ty; 9] =
            [Ty::Moss, Ty::Tide, Ty::Stone, Ty::Glow, Ty::Ember, Ty::Gale, Ty::Gloom, Ty::Spark, Ty::Plain];
        COLOURS[self.village.day().max(0) as usize % COLOURS.len()]
    }

    /// Whom the Hall sends to a window today. The same for as long as the day lasts, so nobody can ask again.
    fn drawn(&self, window: usize, count: usize, ours: bool) -> Vec<Kin> {
        let mut rng = Rng(self.village.day() as u64 * 97 + window as u64 * 13 + ours as u64 * 7 + 1);
        for _ in 0..8 {
            rng.next();
        }
        let rules = &WINDOWS[window];
        let colour = self.colour();
        let mut team: Vec<Kin> = vec![];
        while team.len() < count {
            let kind = rng.below(N_COMMON as u32) as u16;
            let kind = if rules.who == Who::Small { kind } else { grown(kind, LEVEL) };
            let species = &SPECIES[kind as usize];
            let strength = species.base.iter().sum::<i32>();
            let fits = match rules.who {
                Who::Small => small(kind),
                Who::Colour => species.types().contains(&colour) && strength >= 220,
                Who::Anyone if window == LAST => (265..300).contains(&strength),
                Who::Lent | Who::Anyone => (225..295).contains(&strength),
            };
            if fits && team.iter().all(|kin| kin.kind != kind) {
                team.push(Kin::new(kind, LEVEL));
            }
        }
        team
    }

    /// Whom the player sends: the first ones that may, out of the party and then the lodge.
    pub(crate) fn window_team(&self, window: usize) -> Vec<Kin> {
        if WINDOWS[window].who == Who::Lent {
            return self.drawn(window, WINDOWS[window].size, false);
        }
        self.may_go_in(window).map(copy).collect()
    }

    /// Those of the player's own who would step up to a window that lends nobody.
    fn may_go_in(&self, window: usize) -> impl Iterator<Item = &Kin> {
        let rules = &WINDOWS[window];
        let colour = self.colour();
        let may = move |kin: &&Kin| match rules.who {
            Who::Small => small(kin.kind),
            Who::Colour => kin.species().types().contains(&colour),
            _ => true,
        };
        self.party.iter().chain(&self.lodge).filter(may).take(rules.size)
    }

    pub(crate) fn window_is_for_pairs(&self, window: usize) -> bool {
        WINDOWS[window].pair
    }

    fn set_rules(&self, window: usize, battle: &mut Battle) {
        let rules = &WINDOWS[window];
        battle.turned = rules.turned;
        battle.for_show = true;
        battle.ration = Some(0);
        battle.edge += rules.skill + self.hall.wins[window].min(6) * 4;
    }

    fn meet_latch(&mut self) {
        self.say(
            "Latch: They shuttered this hall against the Hush, and forgot to stop battling inside. Every window has a \
            rule, and everybody's the same size in here.",
        );
        self.say(
            "Latch: Your kin stay warm by the door. Only their shadows go in, so nobody's hurt and nobody learns a \
            thing. No bags, either!",
        );
        let won = self.hall.wins[..LAST].iter().filter(|wins| **wins > 0).count();
        self.say(&match (won, self.hall.wins[LAST]) {
            (_, 1..) => {
                "Latch: You opened the last shutter! I sleep much better with the draught. Come back any day.".into()
            }
            (LAST, _) => "Latch: That's all five! Hear that? The nails are coming out of the big one.".into(),
            _ => format!("Latch: You've won at {won} of the five. Win at all of them, and the big one opens."),
        });
    }

    /// Steps up to a window.
    fn knock(&mut self, window: usize) {
        let rules = &WINDOWS[window];
        match self.hall.look(window, self.village.day()) {
            Face::Nailed => {
                return self.say("Nailed shut, with five nails. Something behind it is humming to itself.");
            }
            Face::Open => {
                return self
                    .say(&format!("{}: You won here today. Something new moves in by next market day.", rules.name));
            }
            Face::Waiting | Face::Ajar => {}
        }
        self.say(&format!("{}\n{}", rules.name, rules.rule));
        let team = self.window_team(window);
        let names: Vec<&str> = team.iter().map(|kin| kin.name()).collect();
        if rules.who == Who::Colour {
            let colour = self.colour().name();
            self.say(&format!("Today it's {colour}."));
        }
        if team.len() < 1 + rules.pair as usize {
            return self.say("You have nobody who may go in there. Kin from your lodge count too.");
        }
        if rules.who != Who::Lent {
            let names = match names.split_last() {
                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                _ => names.concat(),
            };
            self.say(&format!("You'd send {names}. Whoever comes first in your party goes first."));
            if self.may_go_in(window).any(overgrown) {
                self.say(
                    "Whatever they learned past level 50 won't fit through the window. They'll use an older move.",
                );
            }
        }
        let theirs = self.drawn(window, team.len(), true);
        self.events
            .push_back(Event::Ask("Open the shutter?".into(), vec![Event::Fight(Foe::Window(window), theirs)]));
    }

    /// After a battle behind a window. Everybody is themselves again by now.
    pub(crate) fn window_done(&mut self, window: usize, won: bool) {
        if !won {
            return self.say("The shutter bangs shut. No harm done! You can try again right away.");
        }
        let first = self.hall.wins[window] == 0;
        self.hall.wins[window] += 1;
        self.hall.last[window] = self.village.day() + 1;
        self.synth.play(Tune::Win);
        self.say("The shutter swings wide, and light pours into the hall!");
        self.events.push_back(Event::Pay(if window == LAST { PURSE * 2 } else { PURSE }));
        if !first {
            return;
        }
        if window == LAST {
            self.say("In the window sits a kin made of gold and candle flame. It has been humming all this time.");
            let mut kin = Kin::new(PRIZE, LEVEL).gifted(10);
            kin.gild = true;
            return self.befriend(kin);
        }
        self.events.push_back(Event::Charm(WINDOWS[window].charm));
        if self.hall.all_won() {
            self.say("Somewhere above you, five nails drop to the floor, one after another.");
            self.synth.sfx(Sfx::Level);
        }
    }
}

/// A tall window in the wall behind this tile, dark until it has been won. The canvas starts at the tile.
fn draw_shutter(c: &mut Canvas, face: Face, t: i32) {
    let wood = if face == Face::Nailed { 0x5a4a58 } else { 0x7a5a8a };
    c.rect(-3, -17, 22, 29, INK);
    c.rect(-2, -16, 20, 27, 0xa87848);
    match face {
        Face::Open | Face::Ajar => {
            let glow = 0.75 + 0.1 * (t as f32 * 0.07).sin();
            c.rect(0, -14, 16, 23, mix(0x6a4a30, 0xffe09a, glow));
            c.rect(7, -14, 1, 23, 0xa87848);
            c.rect(0, -4, 16, 1, 0xa87848);
            // Wide open shutters stand flat against the wall, and those ajar still cover half of it.
            let wide = if face == Face::Open { 2 } else { 5 };
            for x in [0, 16 - wide] {
                c.rect(x, -14, wide, 23, wood);
                c.rect(x + wide - 1, -14, 1, 23, ramp(wood, 1));
            }
        }
        Face::Waiting | Face::Nailed => {
            for x in [0, 8] {
                c.rect(x, -14, 8, 23, wood);
                c.rect(x + 7, -14, 1, 23, INK);
                for y in 0..5 {
                    c.rect(x + 1, -12 + y * 4, 5, 1, ramp(wood, 1));
                    c.rect(x + 1, -11 + y * 4, 5, 1, ramp(wood, 3));
                }
            }
        }
    }
    if face == Face::Nailed {
        for (i, y) in [-10, -1].into_iter().enumerate() {
            c.rect(-4, y, 24, 5, INK);
            c.rect(-3, y + 1, 22, 3, if i == 0 { 0xb08858 } else { 0x9a7448 });
            for x in [-1, 15] {
                c.rect(x, y + 2, 1, 1, 0xe0e0e8);
            }
        }
    }
    c.rect(-4, 10, 24, 3, INK);
    c.rect(-3, 11, 22, 1, 0xd0a068);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Action, Outcome};
    use crate::game::{Mode, Pad};
    use crate::story::DELUXE;

    fn here(party: &[(u16, u8)]) -> Game {
        let mut g = Game::new(4, None);
        g.party = party.iter().map(|&(kind, level)| Kin::new(kind, level)).collect();
        g.flags[F_START] = true;
        g.drawing = false;
        (g.map, g.x, g.y, g.from, g.tail, g.mode) = (SHUTTERS, 8, 4, (8, 4), (8, 4, 0), Mode::World);
        g
    }

    fn settle(g: &mut Game) {
        for frame in 0..4000 {
            g.tick(if frame % 8 == 0 && !g.idle() { Pad::A } else { 0 });
        }
    }

    fn open(g: &mut Game, window: usize) {
        g.knock(window);
        for frame in 0..3000 {
            g.tick(if frame % 8 == 0 { Pad::A } else { 0 });
            if g.in_battle() {
                return;
            }
        }
        panic!("the shutter stayed shut: {}", g.debug());
    }

    #[test]
    fn whatever_happens_inside_the_party_comes_out_as_it_went_in() {
        for (window, outcome) in (0..LAST).flat_map(|w| [(w, Outcome::Won), (w, Outcome::Lost)]) {
            let mut g = here(&[(0, 9), (90, 41), (12, 9)]);
            g.party[0].hp = 1;
            g.lodge = vec![Kin::new(6, 12)];
            let before = format!("{:?} {:?}", g.party, g.lodge);
            let coins = g.coins;
            open(&mut g, window);
            let battle = &g.arena().unwrap().battle;
            assert!(battle.mine.iter().chain(&battle.theirs).all(|kin| kin.level == LEVEL && kin.hp == kin.max_hp()));
            assert!(battle.mine.len() == battle.theirs.len() && battle.pair == WINDOWS[window].pair);
            g.finish(outcome);
            settle(&mut g);
            assert_eq!(format!("{:?} {:?}", g.party, g.lodge), before, "{}", WINDOWS[window].name);
            assert_eq!(g.map, SHUTTERS);
            let won = outcome == Outcome::Won;
            assert_eq!((g.hall.wins[window] == 1, g.coins == coins + PURSE), (won, won));
            assert_eq!(Game::new(1, Some(&g.to_save())).hall, g.hall);
        }
    }

    #[test]
    fn the_last_window_opens_after_the_others_and_has_one_prize() {
        let mut g = here(&[(1, 40), (3, 40), (5, 40)]);
        g.knock(LAST);
        settle(&mut g);
        assert!(!g.in_battle());
        g.hall.wins[..LAST].fill(1);
        for day in 0..2 {
            g.village.pass(day * 700);
            open(&mut g, LAST);
            assert!(g.arena().unwrap().battle.turned);
            g.finish(Outcome::Won);
            settle(&mut g);
            while !g.idle() {
                g.tick(Pad::START);
                g.tick(0);
            }
        }
        let prizes = g.party.iter().chain(&g.lodge).filter(|kin| kin.kind == PRIZE && kin.gild).count();
        assert_eq!((prizes, g.hall.wins[LAST]), (1, 2));
    }

    #[test]
    fn only_those_who_may_go_in() {
        let mut g = here(&[(1, 40), (0, 9), (7, 20)]);
        g.lodge = vec![Kin::new(6, 3), Kin::new(3, 30)];
        assert_eq!(g.window_team(1).iter().map(|kin| kin.kind).collect::<Vec<_>>(), [0, 6]);
        for day in 0..9 {
            let colour = g.colour();
            assert!(g.window_team(2).iter().all(|kin| kin.species().types().contains(&colour)));
            for window in 0..N {
                for ours in [false, true] {
                    let team = g.drawn(window, WINDOWS[window].size, ours);
                    assert_eq!(team, g.drawn(window, WINDOWS[window].size, ours), "day {day}");
                }
            }
            g.village.pass(600);
        }
        assert!(small(0) && !small(1) && !small(24) && !small(75));
    }

    /// Plays every window for many days, always with the strongest move, and with a sensible party of the player's.
    #[test]
    fn they_are_hard_but_fair() {
        let party = [(1, 40), (17, 20), (39, 30), (11, 20), (67, 40), (91, 40), (0, 9), (2, 9), (6, 9), (3, 20)];
        // Nobody gets more out of the Hall for having grown far past it.
        let champions = party.map(|(kind, _)| (kind, 80));
        let mut off = vec![];
        for (party, (window, rules)) in
            [party, champions].iter().flat_map(|p| WINDOWS.iter().enumerate().map(move |w| (p, w)))
        {
            let (mut won, mut of) = (0, 0);
            let mut g = here(party);
            for round in 0..240 {
                g.village.pass(600);
                let mine = g.window_team(window);
                if mine.is_empty() {
                    continue;
                }
                let theirs = g.drawn(window, mine.len(), true);
                let mut battle = match rules.pair {
                    true => Battle::pair(&DELUXE, Weather::Clear, Foe::Window(window), mine, theirs, None),
                    false => Battle::new(&DELUXE, Foe::Window(window), mine, theirs),
                };
                g.set_rules(window, &mut battle);
                let mut rng = Rng(round * 31 + 5);
                while battle.over.is_none() {
                    if battle.need_swap {
                        let next = (0..battle.own().len()).find(|&i| battle.may_step_in(i)).unwrap();
                        battle.send_in(next);
                        continue;
                    }
                    let mut acts = [None; 2];
                    for place in battle.commanded() {
                        let foes = battle.foes_of(place);
                        let moves = &battle.kin(place).moves;
                        let best = (0..moves.len())
                            .filter(|&slot| battle.affordable(place, slot))
                            .flat_map(|slot| foes.iter().map(move |&foe| (slot, foe)))
                            .max_by_key(|&(slot, foe)| {
                                battle.estimate_on(place, foe, &MOVES[moves[slot] as usize]) as i32
                            });
                        acts[place / 2] = Some(best.map_or(Action::Brace, |(slot, _)| Action::Move(slot)));
                        battle.aim[place] = best.map_or(1, |(_, foe)| foe);
                    }
                    battle.turn_pair(acts, &mut rng);
                }
                of += 1;
                won += (battle.over == Some(Outcome::Won)) as i32;
            }
            let rate = won * 100 / of.max(1);
            eprintln!("{:<18} {rate}% of {of}", rules.name);
            if of <= 30 || !(40..=85).contains(&rate) {
                off.push(rules.name);
            }
        }
        assert!(off.is_empty(), "too hard or too easy: {off:?}");
    }

    #[test]
    fn all_its_words_can_be_written() {
        for window in &WINDOWS {
            assert!(window.name.chars().chain(window.rule.chars()).all(has_glyph), "{}", window.name);
        }
        assert!(CHARMS.len() > WINDOWS.iter().map(|window| window.charm as usize).max().unwrap());
    }
}
