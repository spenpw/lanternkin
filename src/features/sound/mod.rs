//! The Long Sound: open water east of Saltspire, with streams in it that carry a swimmer along. One goes out in the north,
//! one comes home in the south, and what lies between them takes some working out.
//!
//! A stream is a run of markers on the map, `^ v < >`, over plain water. `current` reads them, and `drift` steers. A
//! test makes sure that from everywhere anybody can get to, there is a way home.
use super::Feature;
use crate::data::{look, Keeper, Look, Prize, BRIGHT, HONEY};
use crate::engine::audio::Tune;
use crate::engine::gfx::Canvas;
use crate::features::deeps::KETTLE_ASHORE;
use crate::features::skills::Thing::Find;
use crate::flags::{deeps::*, nooks::sound as nooks, sound::*};
use crate::game::Game;
use crate::story::Duel;
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;
use crate::world::tiles::P;

pub static FEATURE: Feature = Feature {
    maps: &[SOUND_MAP],
    patches: &[Patch::Add(SALT, &[(25, 11)], '/', 's', Warp(SOUND, '1', RIGHT))],
    duels: &[
        Duel { late: true, ..Duel::new(BRYN, SWIMMER, (65, 95)) },
        Duel { late: true, ..Duel::new(RHOSWEN, SKIPPER, (60, 95)) },
    ],
    quiet: |g| g.drift().is_some(),
    ..Feature::PLAIN
};

/// Being carried along. Apart from the rest because it has to be asked before the bicycle, which sets every pace.
pub static STREAMS: Feature = Feature {
    steer: |g| g.drift().map(Some),
    pace: |g, _| (g.afloat() && g.stream(g.map, g.from.0, g.from.1).is_some()).then_some(FLOW),
    ..Feature::PLAIN
};

/// Where the Race begins.
const RACE: i32 = 50;
/// How much of a tile a stream carries a swimmer in a frame, in 48ths.
const FLOW: i32 = 6;

const BRYN_LOOK: Look = look::wear(look::SHORT, [0xc86a3a, 0x3f9a9a, 0xf0c49c, 0x2f3f66]);
const RHOSWEN_LOOK: Look = look::wear(look::LONG, [0x2a2a3a, 0xc8503a, 0xa87048, 0x3a3450]);
const DIVER: Look = look::wear(look::HOOD, [0x8a5a34, 0xb08a4a, 0xd8a47c, 0x4a4038]);

const PILOT: Look = look::wear(look::SHORT, [0x3a4a7a, 0xd8c070, 0x8a5a40, 0x2a2f48]);

const SWIMMER: Keeper = Keeper {
    name: "Swimmer Bryn",
    look: BRYN_LOOK,
    intro: "You rode the north stream? Isn't it the best? I've been round four times today. Race you! No? Battle you, then!",
    beaten: "Oh, you're quick. You'd make a good otter.",
    after: "Miss the islet and it's straight on to the end of the stream. The south one brings you round again, so nothing's lost.",
    pay: 520,
    skill: 55,
    team: &[(150, 21), (143, 21)],
    beacon: None,
};

const SKIPPER: Keeper = Keeper {
    name: "Skipper Rhoswen",
    look: RHOSWEN_LOOK,
    intro: "My boat went down the Race without me, and I'm in no mood. Hold up your lantern. This'll cheer me up.",
    beaten: "Beaten on my own sandbank. Ha! I do feel better, though.",
    after: "It'll wash up somewhere. They always do. It had a very good kettle in it. If you find that, keep it. I can't look at it.",
    pay: 640,
    skill: 62,
    team: &[(20, 22), (93, 22), (17, 22)],
    beacon: None,
};

const SOUND_MAP: Map = Map {
    name: "The Long Sound",
    biome: Biome::Shore,
    tune: Tune::Sound,
    roof: 0,
    lit_by: F_BEACON + 2,
    dark: false,
    wild: &[],
    lvls: (18, 22),
    rows: &[
        "##~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~<<<~~~~~",
        "##~~~~~~~~~~~~~~~~~~~~~~~~*~~~~~~~~~~~~~**~~~~~~~~~~<<<~~~~~",
        "##~~~~*~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~sc~~~<<<~~~~~",
        "##~~~~~~>>>>>>>>>>>>>>>>>>>>>>>>>vv~~~~~~~~~~~~~~~~~<<<~~~~~",
        "##~~~~~~>>>>>>>>>>>>>>>>>>>>>>>>>vv~~~~~~~~~~~~~~~~~<<<~~~~~",
        "##~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~vv~~~~~~~~~sssss~~~<<<~~~~~",
        "##*~~~~~~~~~~**~~vv~~*~~~~~~~~~~~vv~~~~~~~~ss...sss~<<<~*~~~",
        "##~~~~~~~~~~~~~~~vv~~~~~~~~*~~~~~vv~*~~~~~~s.D.T..s~<<<~~*~~",
        "TTss~~~~~~~~~~~~~vv~~~~~~~~~~~~~~vv~*~~~~~~ss..I.ss~<<<~~~~~",
        "TT.ss~~~~~sss~~~~vv~~~~~sssss~~~~vv~~~~~~~~~ssssss~~<<<~~~~~",
        "T..sss~~~ss.ss~~~vv~~~ss...ss~~~~~~~~~~~~~~~~~~~~~~~<<<~~~~~",
        "T...ss~~~s.a.s~~~vv~~~s.T.T.s~~~~~~~~~~~~~O~~~~~~~~~<<<~~s~~",
        "1...sss~~~sss~~~~vv~~~s....Pss**~~~~~~^^~~~~~~**~~~~<<<~sHd~",
        "T.S..ss~~~~~~~~~~vv~~~~ssKsss~~~~~~~~~^^~~~~~~~~~~~~<<<~sss~",
        "T...ss~~~~~~~~~~~vv~~~~~~~~~~~~~~~~~~~^^~~ssss~~~~~~<<<~~~~~",
        "TT.sss~~~~~~~~~~~vv~~~~~~~~~~~~~~~~*~~^^~ss..ss~~~~~<<<~*~~~",
        "TTsss~~~U~~~~~*~~vv~~~*~~~~~~sss~~~~~~^^~s.TT.s~~~~~<<<~~~~~",
        "TTss~~~~~~~~~*~~~vv~~~~*~~~~ssbss~~~~~^^~ssQ.ss~~~~~<<<~~~~~",
        "##~~~~~~~~~~~~~~~vv~~~~~~~~~~kss~~~~~~^^~~ssss~~~~~~<<<~~~~~",
        "##**~~~~~~~~~~~~~vv~~~~~~*~~~~~~~~~~~~^^~~~~~~~~~~~~<<<~~**~",
        "##~~~~~~*~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~*~~<<<~~~~~",
        "##~~~~~~~~<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<~~~~*~~~<<<~~~~~",
        "##~~~~~~~~<<<<<<<<<<<<<<<<<<<<<<<<<<<*<<<<<<~~~~~~~~<<<~~~~~",
        "##~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~<<<~~~~~",
        "##~~~~~~~~~~~~~~~~~~*~~~~~~~~~~~~*~~~~~~~~~~~~~~~~~~<<<~~~~~",
        "##~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~<<<~~~~~",
    ],
    entities: &[
        ('^', '~', Thing(&NORTH)),
        ('v', '~', Thing(&SOUTH)),
        ('<', '~', Thing(&WEST)),
        ('>', '~', Thing(&EAST)),
        ('1', 's', Warp(SALT, '/', LEFT)),
        (
            'S',
            '.',
            Sign(
                "THE LONG SOUND\n\
                The north stream carries you out. The south stream carries you home. Several people have tried it the \
                other way round.",
            ),
        ),
        ('O', '~', If(When::after(&[DIVE]), '~', &Warp(LAMPROAD, '2', DOWN))),
        ('U', '~', If(When::after(&[DIVE]), '~', &Warp(LAMPROAD, '1', DOWN))),
        ('k', 's', If(When::before(&[KETTLE]), 's', &Thing(&KETTLE_ASHORE))),
        ('d', 's', Nook(nooks::PILOT, Find(&[Prize::Item(BRIGHT, 4)]))),
        ('a', 's', Nook(nooks::GULL, Find(&[Prize::Item(HONEY, 3)]))),
        ('b', 's', Nook(nooks::BAR, Find(&[Prize::Charm(9)]))),
        ('c', 's', Nook(nooks::CRAG, Find(&[Prize::Item(BRIGHT, 3)]))),
        (
            'P',
            '.',
            Npc(
                look::INDIGO,
                DOWN,
                &[
                    (
                        F_ALWAYS,
                        "I came out here for some peace and quiet. Then the swimmers found it. Then the gulls. Now you.",
                    ),
                    (
                        F_END,
                        "You're the one who lit the Tallow Light! I can read out here at night now. Go away. But thank you.",
                    ),
                ],
            ),
        ),
        (
            'H',
            's',
            Npc(
                PILOT,
                LEFT,
                &[(
                    F_ALWAYS,
                    "You came through the Race? By yourself? Well, now I've seen everything.\n\
                    I'm the pilot for Lanternquay. Biggest harbour on this side of the world, and it's just past that haze. But \
                    I can't take you in today. They've shut the harbour, because there's something wrong with the lighthouse. It \
                    gets dimmer every night, and nobody will say why.",
                )],
            ),
        ),
        ('K', 's', Keeper(BRYN, LEFT)),
        ('Q', 's', Keeper(RHOSWEN, RIGHT)),
        (
            'D',
            '.',
            Npc(
                DIVER,
                DOWN,
                &[
                (
                    F_ALWAYS,
                    "There are lamps down there, you know. Right under us, and every one of them drowned. I counted forty \
                    before my breath gave out.\n\
                    I'd show you, but there's a hole in my diving bell. It's a small hole. It's a very large sea. A bit of good \
                    copper would mend it. The side of a kettle, say.",
                ),
                (
                    DIVE,
                    "Swim onto a dark patch and down you go. There's one just south of here. Five lamps on the road and in \
                    the hall behind it, and the Race won't rest until they burn. Mind your air!",
                ),
                (
                    CALM,
                    "Hear that? No, nor do I. Forty years I've listened to the Race, and you've put it to bed. The way east is \
                    open. Go on, go and see what's there.",
                ),
                ],
            ),
        ),
        (
            'I',
            '.',
            Sign(
                "THE RACE\n\
                While the lamps below are out, nobody gets through. Please don't be brave here. Be brave \
                somewhere shallow.",
            ),
        ),
    ],
};

/// Which way the water runs here by the map.
fn current(map: usize, x: i32, y: i32) -> Option<u8> {
    if map != SOUND {
        return None;
    }
    match MAPS[map].raw(x, y) {
        '^' => Some(UP),
        'v' => Some(DOWN),
        '<' => Some(LEFT),
        '>' => Some(RIGHT),
        _ => None,
    }
}

const fn stream(draw: fn(&Game, &mut Canvas, (i32, i32), i32)) -> maps::Thing {
    maps::Thing { solid: false, draw, act: |_, _| {} }
}

static NORTH: maps::Thing = stream(|g, c, at, t| draw_stream(g, c, UP, at, t));
static SOUTH: maps::Thing = stream(|g, c, at, t| draw_stream(g, c, DOWN, at, t));
static WEST: maps::Thing = stream(|g, c, at, t| draw_stream(g, c, LEFT, at, t));
static EAST: maps::Thing = stream(|g, c, at, t| draw_stream(g, c, RIGHT, at, t));

const FOAM: u32 = 0xa8dcf0;
const DEEP: u32 = 0x3a78b8;

/// Long streaks on the water that run the way it does. They go on from tile to tile.
fn draw_stream(g: &Game, c: &mut Canvas, dir: u8, (tx, ty): (i32, i32), t: i32) {
    if g.stream(g.map, tx, ty).is_none() {
        return;
    }
    let along = matches!(dir, LEFT | RIGHT);
    let (tile, row) = if along { (tx, ty) } else { (ty, tx) };
    let back = matches!(dir, LEFT | UP);
    // Lanes across the stream: where, how long a streak is, how far apart they are, and how fast.
    for (lane, long, apart, fast, colour) in
        [(5, 22, 64, 1, DEEP), (12, 14, 96, 2, FOAM), (21, 26, 80, 1, DEEP), (27, 10, 72, 2, FOAM)]
    {
        let shift = t * fast + row * 37 + lane * 11;
        for i in (0..P).step_by(2) {
            let at = tile * P + i;
            if (if back { at + shift } else { at - shift }).rem_euclid(apart) < long {
                if along {
                    c.fine(i, lane, 2, 2, colour);
                } else {
                    c.fine(lane, i, 2, 2, colour);
                }
            }
        }
    }
}

impl Game {
    /// Which way the water runs here now, if it does. The Race stops once the lamps below are lit.
    pub fn stream(&self, map: usize, x: i32, y: i32) -> Option<u8> {
        current(map, x, y).filter(|_| x < RACE || !self.flags[CALM])
    }

    /// Which way a stream takes the player next. Where it runs up against something, it lets go.
    fn drift(&self) -> Option<u8> {
        let dir = self.stream(self.map, self.x, self.y).filter(|_| self.afloat())?;
        let (dx, dy) = delta(dir);
        self.wet(self.map, self.x + dx, self.y + dy).then_some(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::skills::{F_SKILL, SWIM};
    use crate::game::{Mode, Pad};
    use crate::kin::Kin;
    use std::collections::{HashMap, HashSet, VecDeque};

    type Spot = (i32, i32);

    fn afloat_at(x: i32, y: i32) -> Game {
        let mut g = Game::new(3, None);
        g.party = vec![Kin::new(11, 30)];
        for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_SKILL + SWIM] {
            g.flags[flag] = true;
        }
        (g.map, g.x, g.y, g.from, g.tail, g.drawing) = (SOUND, x, y, (x, y), (x, y, 0), false);
        g.mode = Mode::World;
        g
    }

    /// Where a swimmer can go from here.
    fn next(g: &Game, (x, y): Spot) -> Vec<Spot> {
        let to = |dir: u8| (x + delta(dir).0, y + delta(dir).1);
        if let Some(on) = g.stream(SOUND, x, y).map(to).filter(|on| g.wet(SOUND, on.0, on.1)) {
            return vec![on];
        }
        (0..4).map(to).filter(|&(x, y)| g.wet(SOUND, x, y) || !g.blocked(SOUND, x, y)).collect()
    }

    fn spread(from: Spot, ways: impl Fn(Spot) -> Vec<Spot>) -> HashSet<Spot> {
        let (mut seen, mut queue) = (HashSet::from([from]), VecDeque::from([from]));
        while let Some(at) = queue.pop_front() {
            for on in ways(at) {
                if seen.insert(on) {
                    queue.push_back(on);
                }
            }
        }
        seen
    }

    #[test]
    fn there_is_always_a_way_home() {
        let g = afloat_at(8, 12);
        let door = MAPS[SOUND].find('1').unwrap();
        let far = spread(door, |at| next(&g, at));
        let mut back: HashMap<Spot, Vec<Spot>> = HashMap::new();
        for &at in &far {
            next(&g, at).into_iter().for_each(|on| back.entry(on).or_default().push(at));
        }
        let home = spread(door, |at| back.get(&at).cloned().unwrap_or_default());
        let lost: Vec<_> = far.difference(&home).collect();
        assert!(lost.is_empty() && far.len() > 1000, "no way home from {lost:?}");
        for mark in "abcPKQDIS".chars() {
            let (x, y) = MAPS[SOUND].find(mark).unwrap();
            assert!((0..4).any(|d| far.contains(&(x + delta(d).0, y + delta(d).1))), "{mark} is out of reach");
        }
        assert!(far.iter().all(|at| at.0 < 55), "nobody gets through the Race yet");
    }

    #[test]
    fn the_stream_carries_a_swimmer_to_its_end() {
        let mut g = afloat_at(8, 3);
        for _ in 0..600 {
            g.tick(Pad::LEFT);
        }
        assert!((g.x, g.y) == (32, 10) || g.x > 30, "{} {}", g.x, g.y);
        // And the save knows where they got to.
        let mut g = afloat_at(20, 21);
        (0..40).for_each(|_| g.tick(0));
        let again = Game::new(2, Some(&g.to_save()));
        assert!(again.x < 20 && (again.map, again.y) == (SOUND, 21));
    }
}
