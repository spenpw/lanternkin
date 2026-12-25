//! The twelve shy kin, the six glades they live in, and which glades wake on which visit.
use super::*;

// ---------------------------------------------------------------------------- the kin
pub const FOODS: [&str; 3] = ["Dewberries", "Hazelnuts", "Honeycaps"];

const BERRY: usize = 0;
const NUT: usize = 1;
const CAP: usize = 2;

/// How one kind of kin behaves. Times are in frames.
pub struct Shy {
    pub kind: usize,
    /// Shortest and longest time it looks away.
    pub busy: (i32, i32),
    /// How long its head is up before it looks round, and how long it looks.
    pub warn: i32,
    pub look: (i32, i32),
    /// How easily it takes fright.
    pub nerve: f32,
    /// Sparks it needs to have lit before it will trust the candle.
    pub need: i32,
    /// How often, in a hundred, it looks up again almost at once.
    pub twice: u32,
    pub food: usize,
    pub note: &'static str,
}

#[allow(clippy::too_many_arguments)]
pub(super) const fn shy(
    kind: usize,
    busy: (i32, i32),
    warn: i32,
    look: (i32, i32),
    nerve: f32,
    need: i32,
    twice: u32,
    food: usize,
    note: &'static str,
) -> Shy {
    Shy { kind, busy, warn, look, nerve, need, twice, food, note }
}

/// Two to a glade, the easier one first.
#[rustfmt::skip]
pub const SHY: [Shy; 12] = [
    shy(51, (150, 220), 50, (80, 110), 1.0, 2, 10, NUT, "Careful of its new antlers, and of everything else."),
    shy(54, (170, 230), 52, (90, 120), 0.8, 2, 0, BERRY, "Easily fond. Folds up if you hurry it."),
    shy(150, (160, 230), 48, (90, 120), 0.9, 3, 10, BERRY, "Slow to stir. Takes a good long look at you."),
    shy(201, (120, 170), 42, (110, 150), 1.2, 4, 20, CAP, "Stares and stares. Let it."),
    shy(0, (180, 250), 50, (70, 90), 0.8, 2, 0, CAP, "Counts its pebbles, looks up, and starts again."),
    shy(173, (110, 160), 40, (110, 150), 1.2, 4, 20, NUT, "Has been frightened before. Give it time."),
    shy(4, (120, 170), 50, (60, 80), 0.9, 2, 30, BERRY, "Looks up twice. The second time is the one that counts."),
    shy(193, (105, 150), 40, (110, 140), 1.2, 4, 35, NUT, "Pretends that it hasn't seen you. It has."),
    shy(2, (140, 200), 48, (60, 80), 1.0, 2, 35, BERRY, "Stops playing just before it looks. Often looks twice."),
    shy(113, (110, 155), 40, (80, 110), 1.3, 3, 40, NUT, "All ears. Up, down, and up again."),
    shy(246, (115, 160), 38, (100, 130), 1.3, 4, 30, CAP, "Two eyes in the dark. Wait for them."),
    shy(224, (130, 180), 44, (100, 130), 1.0, 3, 15, BERRY, "Vain about its tail. Admire it, and hold still."),
];

// ---------------------------------------------------------------------------- the glades
pub const GLADES: [&str; 6] =
    ["Fern Hollow", "The Still Pool", "The Bell Stones", "The Hollow Oak", "Cricket Bank", "Moonpatch"];
/// Where things stand: people and doors are letters here only so that `Map::tile` knows what lies under them.
const SPOTS: &[(char, char, Entity)] = &[
    ('A', '.', Sign("")),
    ('B', '.', Sign("")),
    ('1', '.', Sign("")),
    ('2', '.', Sign("")),
    ('S', '.', Sign("")),
    ('O', '.', Sign("")),
    ('M', '.', Sign("")),
    ('E', ':', Sign("")),
    ('a', ':', Sign("")),
    ('b', ':', Sign("")),
    ('c', ':', Sign("")),
    ('d', ':', Sign("")),
    ('e', ':', Sign("")),
    ('g', ':', Sign("")),
];

pub(super) const fn glade(biome: Biome, rows: &'static [&'static str]) -> Map {
    Map {
        name: "",
        biome,
        tune: Tune::Night,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows,
        entities: SPOTS,
    }
}

/// The six glades, each exactly one screen, and then the stump where the paths meet. A and B are the kin, 1 and 2 their
/// food, E the way out, S the stump, O the oak, M a standing stone, and a to g the paths. None is on the MAPS list:
/// nobody can fly, swim or wake up here.
static GROUND: [Map; 7] = [
    glade(
        Biome::Forest,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTT....\"\"TTT..1.TTT",
            "TTT..A.\"\"\"\"T......TT",
            "TT......\"\"\"\",.....TT",
            "TT.,.....\"\".....B.TT",
            "TT\"\"..............TT",
            "TT\"\"\"...TT....,...TT",
            "TTT\"\"..TTTT.....\"\"TT",
            "TT2....TTTT....\"\"\"TT",
            "TT.......:....\"\"\"\"TT",
            "TTT...,..:.....\"\"TTT",
            "TTTTT....:....TTTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Marsh,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTT..1...,.....TTTT",
            "TTT...............TT",
            "TT.B....~~~~~~....TT",
            "TT....~~~~~~~~~.A.TT",
            "TT...~~~~~~~~~~~..TT",
            "TT...~~~~~~~~~~~..TT",
            "TT,...~~~~~~~~~...TT",
            "TT......~~~~~~...,TT",
            "TTT..............TTT",
            "TTT2.....:.....\"\"TTT",
            "TTTTT....:...\"\"TTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Fell,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTT....M..M..TTTTT",
            "TTT....,.......1.TTT",
            "TTT...M.......M..TTT",
            "TT................TT",
            "TT..,.....B....,..TT",
            "TT................TT",
            "TT...M..........M.TT",
            "TT...............,TT",
            "TTT.A...M....M...TTT",
            "TTT.......:......TTT",
            "TTTT2..,..:...TTTTTT",
            "TTTTTTT...:.TTTTTTTT",
            "TTTTTTTTTTETTTTTTTTT",
        ],
    ),
    glade(
        Biome::Forest,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTT........TTTTTT",
            "TTTT............TTTT",
            "TTT.1..........A.TTT",
            "TT....,...........TT",
            "TT...............,TT",
            "TT.B....TTTTT.....TT",
            "TT......TTOTT.....TT",
            "TT,...............TT",
            "TTT............2.TTT",
            "TTTT.....:....,.TTTT",
            "TTTTT....:....TTTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Orchard,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TT\"\"\"\"....,.....\"\"TT",
            "TT\"\"\"......1.....\"TT",
            "TT\"...A..........\"TT",
            "TT......TT......,.TT",
            "TT..,..TTTT.......TT",
            "TT....TTTT....B...TT",
            "TT....TTT........\"TT",
            "TT.....T........\"\"TT",
            "TT\"...........,.\"\"TT",
            "TT\"\"..,..:.......2TT",
            "TTT\"\"....:.....TTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
    glade(
        Biome::Night,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTT....TT....TTTTT",
            "TTT...A.........2TTT",
            "TTT..............TTT",
            "TT....,..~~~......TT",
            "TT......~~~~~...,.TT",
            "TT......~~~~~.....TT",
            "TT,......~~~....B.TT",
            "TT................TT",
            "TTT....\"\"....\"\"..TTT",
            "TTT1..\"\"\".:.\"\"\"..TTT",
            "TTTTT.....:..,TTTTTT",
            "TTTTTTT...:.TTTTTTTT",
            "TTTTTTTTTTETTTTTTTTT",
        ],
    ),
    glade(
        Biome::Forest,
        &[
            "TTTTTTTTTTTTTTTTTTTT",
            "TTTTTaTTTTTTTTbTTTTT",
            "TTTTT:.TTTTTT.:TTTTT",
            "TTTT.::..TT..::.TTTT",
            "TTT...::....::...TTT",
            "TT.....::..::.....TT",
            "TT..,...::::......TT",
            "c::::::::S:::::::::d",
            "TT......:::....,..TT",
            "TT....::::::::....TT",
            "e::::::..:..:::::::g",
            "TT..,....:........TT",
            "TTTTT....:.,..TTTTTT",
            "TTTTTTT..:..TTTTTTTT",
            "TTTTTTTTTETTTTTTTTTT",
        ],
    ),
];

/// Where the paths meet.
pub const STUMP: usize = 6;
pub(super) const MOUTHS: [char; 6] = ['a', 'b', 'c', 'd', 'e', 'g'];

pub fn ground(g: usize) -> &'static Map {
    &GROUND[g.min(STUMP)]
}

/// The three glades awake on a visit. Any two visits in a row, counted from the first, wake all six.
pub fn awake(seed: i32, visit: i32) -> [usize; 3] {
    // The first two are always the same: gentle company to learn with, then the rest.
    let mut v = [0, 2, 3, 1, 4, 5];
    if visit >= 2 {
        let mut r = Rng((seed as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (visit as u64 / 2) << 9 | 1);
        for _ in 0..4 {
            r.next();
        }
        for i in (1..6).rev() {
            v.swap(i, r.below(i as u32 + 1) as usize);
        }
    }
    let k = if visit % 2 == 0 { 0 } else { 3 };
    let mut a = [v[k], v[k + 1], v[k + 2]];
    a.sort();
    a
}
