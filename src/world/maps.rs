//! The island of Tarnholm. Maps are ASCII; digits and symbols mark entities.
use crate::data::{look, Look, Prize, BRIGHT, DEW, EMBERSEED, HONEY, LANTERN, NIGHTHEART, VANE};
use crate::engine::audio::Tune;
use crate::engine::gfx::Canvas;
use crate::features::skills::{Thing::*, CRUMBLE, F_GAP, PLANKS, PRUNE, SHINE, STUMPS, WINCH};
use crate::game::Game;
use std::sync::LazyLock;

pub const F_ITEM: usize = 40;
pub const F_START: usize = 80;
pub const F_BEACON: usize = 81; // 81, 82, 83
pub const F_END: usize = 84;
pub const F_NONE: usize = 90; // never set
pub const F_ALWAYS: usize = 91; // always set
pub const N_FLAGS: usize = 256;
/// Story flag for the `i`th treasure. The first forty sit below the story flags, the rest above.
pub fn item_flag(i: usize) -> usize {
    if i < 40 {
        F_ITEM + i
    } else {
        60 + i
    }
}

pub const UP: u8 = 0;
pub const DOWN: u8 = 1;
pub const LEFT: u8 = 2;
pub const RIGHT: u8 = 3;
pub fn delta(d: u8) -> (i32, i32) {
    [(0, -1), (0, 1), (-1, 0), (1, 0)][d as usize & 3]
}

#[derive(Clone, Copy)]
pub enum Ent {
    /// Destination map, destination marker, direction to step off that marker.
    Warp(usize, char, u8),
    Npc(Look, u8, &'static [(usize, &'static str)]),
    Keeper(usize, u8),
    Item(usize, usize, i32),
    Sign(&'static str),
    Fog(usize),
    Beacon(usize),
    Host(Look),
    Shop(Look),
    Starter(u16),
    Boss,
    /// One of a kind: species, level, and the flag set once it is befriended.
    Guardian(u16, u8, usize),
    /// Someone with a favour to ask: index into QUESTS.
    Asker(usize, Look, u8),
    /// Runs the endless trial once the story is over.
    Trial,
    /// Offers one of the pastimes in village.rs, after a word about the news.
    Pastime(usize, Look, u8, &'static [(usize, &'static str)]),
    /// A villager who turns up once a flag is set.
    Later(usize, Look, u8, &'static [(usize, &'static str)]),
    /// A market cart three tiles wide: which one, who runs it, and the flag that brings it.
    Stall(usize, Look, usize),
    /// Part of a puzzle room: see puzzle.rs.
    Piece(crate::features::puzzle::Piece),
    /// Anything above, but only while the condition holds. Until then the tile is the one given here.
    If(When, char, &'static Ent),
    /// Fog that lifts once its condition holds, and what it says before that.
    Mist(When, &'static str),
    /// Someone whose words and deeds are written in code.
    Actor(Look, u8, Act),
    /// An object with its own drawing, such as a jar or a scale.
    Thing(&'static Thing),
    /// Something a skill opens up or leads to, and its own number in the save: see skills.rs.
    Nook(usize, crate::features::skills::Thing),
}
use Ent::*;
impl Ent {
    /// What this is, whether or not it is there at the moment.
    pub fn core(&'static self) -> &'static Ent {
        if let If(_, _, e) = self {
            e.core()
        } else {
            self
        }
    }
}

/// What happens when the player faces something at this spot and presses A.
pub type Act = fn(&mut Game, (i32, i32));
pub struct Thing {
    /// Solid things block the way; the others are drawn flat on the ground, below everyone.
    pub solid: bool,
    /// Draws it. The canvas is already moved, so (0, 0) to (16, 16) is its tile. Also given: its spot, and the time in
    /// frames.
    pub draw: fn(&Game, &mut Canvas, (i32, i32), i32),
    pub act: Act,
}

/// A condition on the story flags: all of `on` set and none of `off`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct When {
    pub on: &'static [usize],
    pub off: &'static [usize],
}
impl When {
    pub const ALWAYS: When = When { on: &[], off: &[] };
    /// Once every one of these has happened.
    pub const fn after(on: &'static [usize]) -> When {
        When { on, off: &[] }
    }
    /// Until any one of these happens.
    pub const fn before(off: &'static [usize]) -> When {
        When { on: &[], off }
    }
    pub const fn until(self, off: &'static [usize]) -> When {
        When { on: self.on, off }
    }
    pub fn holds(&self, flags: &[bool]) -> bool {
        self.on.iter().all(|f| flags[*f]) && !self.off.iter().any(|f| flags[*f])
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Biome {
    Meadow,
    Indoor,
    Cave,
    Shore,
    Marsh,
    Tower,
    Forest,
    Fell,
    Snow,
    Ash,
    Flats,
    Orchard,
    Night,
    Foundry,
    Star,
}

#[derive(Clone, Copy)]
pub struct Map {
    pub name: &'static str,
    pub rows: &'static [&'static str],
    pub ents: &'static [(char, char, Ent)],
    pub biome: Biome,
    pub tune: Tune,
    pub roof: u32,
    /// Colours stay muted until this flag is set.
    pub lit_by: usize,
    pub dark: bool,
    pub wild: &'static [(u16, u32)],
    pub lvls: (u8, u8),
}

pub const WICK: usize = 0;
pub const LODGE: usize = 1;
pub const FERN: usize = 2;
pub const MOSS: usize = 3;
pub const CAVE: usize = 4;
pub const KILN: usize = 5;
pub const SHORE: usize = 6;
pub const SALT: usize = 7;
pub const MARSH: usize = 8;
pub const TALLOW: usize = 9;
pub const HMOSS: usize = 10;
pub const HKILN: usize = 11;
pub const HSALT: usize = 12;
pub const COTTAGE: usize = 13;
pub const CMOSS: usize = 14;
pub const CKILN: usize = 15;
pub const CSALT: usize = 16;
pub const DOWNS: usize = 17;
pub const WHISPER: usize = 18;
pub const GROTTO: usize = 19;
pub const FELL: usize = 20;
pub const VAULT: usize = 21;
pub const LOW: usize = 22;
pub const HLOW: usize = 23;
pub const RIME: usize = 24;
pub const CIDER: usize = 25;
pub const FLATS: usize = 26;
pub const ASH: usize = 27;
pub const FOUNDRY: usize = 28;
pub const NIGHT: usize = 29;
pub const STAR: usize = 30;
pub const TUMBLE: usize = 31;
pub const GALLERY: usize = 32;
pub const HALL: usize = 33;
pub const LOFT: usize = 34;
pub const BAKERY: usize = 35;
// The new story. Each map is drawn in the file under src/story/ that owns it.
pub const FROGWALK: usize = 36;
pub const KILNWAY: usize = 37;
pub const ROPELOFT: usize = 38;
pub const QUIET: usize = 39;
pub const RODYARD: usize = 40;
pub const STAIR: usize = 41;
pub const COOPERAGE: usize = 42;
pub const CELLAR: usize = 43;
pub const FARWICK: usize = 44;
pub const GRANARY: usize = 45;
pub const FROSTLIGHT: usize = 46;
pub const LAMPBELOW: usize = 47;
pub const WINTER: usize = 48;
pub const WALKWOOD: usize = 49;
pub const BREATHROCK: usize = 50;
pub const TEMPER: usize = 51;
pub const ELEVEN: usize = 52;
pub const FIRSTSTAR: usize = 53;
pub const LONGWATCH: usize = 54;
pub const LAMPROOM: usize = 55;
pub const CANDLEWOOD: usize = 56;

const HEARTH: &[&str] = &[
    "||||||||||||||",
    "|kp__hh__kkkk|",
    "|____2___c_3_|",
    "|________cccc|",
    "|__rrrr______|",
    "|__rrrr___t__|",
    "|p________4_p|",
    "||||||1|||||||",
];

/// Every map, with the story's own people and doors already added: see `story::Patch`.
pub static MAPS: LazyLock<Vec<Map>> = LazyLock::new(|| crate::story::settle_maps(DRAWN));

static DRAWN: &[Map] = &[
    Map {
        name: "Wickhollow",
        biome: Biome::Meadow,
        tune: Tune::Town,
        roof: 0xc65a45,
        lit_by: F_START,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "TTTTTTTTTT11TTTTTTTTTTTTTTTTTTTT",
            "TTT,..T..T&&T..T..,..TTTTTTTTTTT",
            "T.RRRRR...::...RRRRR...TTTTTTTTT",
            "T.RRRRR.,.::...RRRRR.,.T.RRRRR.T",
            "T.WwWwW...::...WwWwW...T.RRRRR.T",
            "T.WW2WW.7.::..LWW3WW...T.WwWwW.T",
            "T...:....L::.....:...,...WWHWW.T",
            "8&::::::::::::::::::::::::::...T",
            "8&::......::......fff..........T",
            "T..6......::..K...f,f..T..,...TT",
            "T...,.....::.....5.....TTT...TTT",
            "T......TT.::...~~~~~...TTTTTTTTT",
            "T..Q..TTT.::..~~~~~~~..TTTTTTTTT",
            "TT......T.:L..~~~~g~~,.TTTTTTTTT",
            "TT,....TT..,..~~~~~~~..TTTTTTTTT",
            "TTT............~~~~~...TTTTTTTTT",
            "TTTT..,...........4..TTTTTTTTTTT",
            "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        ],
        ents: &[
            ('g', '.', Nook(0, Find(&[Prize::Item(HONEY, 1), Prize::Item(LANTERN, 2)]))),
            ('8', ':', Warp(DOWNS, '1', LEFT)),
            ('Q', '.', Asker(9, look::MOSS, DOWN)),
            ('1', ':', Warp(FERN, '1', UP)),
            ('&', ':', Fog(F_START)),
            ('2', 'D', Warp(LODGE, '1', UP)),
            ('3', 'D', Warp(COTTAGE, '1', UP)),
            ('4', '.', Item(0, DEW, 2)),
            ('7', '.', Sign("WICKHOLLOW\nThe last village with its lamps still lit.")),
            (
                '5',
                '.',
                Pastime(
                    0,
                    look::SAILOR,
                    DOWN,
                    &[
                        (F_ALWAYS, "Since the Hush rolled in, the fish just look at me sadly."),
                        (
                            F_START,
                            "Look, your lantern has perked the fish right up! I measure them for the records and pay \
                            for good numbers.",
                        ),
                        (F_BEACON, "The Moss Light is burning! I could see it from the pond, and so could the fish."),
                        (F_END, "Measured a tench this big! It was thrilled for me."),
                    ],
                ),
            ),
            ('H', 'D', Warp(LOFT, '1', UP)),
            (
                'K',
                '.',
                Later(
                    F_BEACON,
                    look::KEEPER,
                    LEFT,
                    &[
                        (
                            F_BEACON,
                            "I walked down from Mossmere now the road's clear. Those flags are my doing! Mostly my \
                            doing.",
                        ),
                        (F_BEACON + 1, "They've lit the Kiln Light too? I'll need more string."),
                        (F_BEACON + 2, "Three beacons! I've run out of flags, so that one's a sock."),
                        (F_END, "No fog, no fuss. I might never go home."),
                    ],
                ),
            ),
            (
                '6',
                '.',
                Npc(
                    look::ROSE,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Nana Tallow is in the lodge with the red roof, right over there. She was asking for you!",
                        ),
                        (F_START, "A kin of your very own! Did you know tall grass is where the wild ones hide?"),
                        (
                            F_BEACON,
                            "I can see a green light over the trees! Nettie next door has written it in her record \
                            book already.",
                        ),
                        (F_BEACON + 1, "Two lights now. I count them every night before bed."),
                        (F_BEACON + 2, "Red, green and white. It is like the whole island is winking."),
                        (F_END, "I slept with the window open last night. First time ever."),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Tallow's Lodge",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|kk__hh__kkp_|",
            "|____________|",
            "|__3__4__5___|",
            "|____________|",
            "|b___rrrr__t_|",
            "|b___rr2r__t_|",
            "|p__________p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(WICK, '2', DOWN)),
            ('3', '_', Starter(0)),
            ('4', '_', Starter(2)),
            ('5', '_', Starter(4)),
            (
                '2',
                'r',
                Npc(
                    look::ELDER,
                    UP,
                    &[
                        (
                            F_ALWAYS,
                            "There you are, love. The Hush has crept in from the sea and put out all three beacons.\n\
                            Tarnholm needs a lamplighter, and my knees say it isn't me.\n\
                            Three young kin came to my hearth last night. Go and say hello. See which one likes your \
                            lantern.",
                        ),
                        (
                            F_START,
                            "What a pair you make! Go north through Fernway to Mossmere. Find Warden Brindle, and \
                            wake the Moss Light.\n\
                            And come and sit by the hearth whenever you're tired.",
                        ),
                        (F_BEACON, "One beacon! I cried all over the biscuits. Next is Kilnrow, beyond the caves."),
                        (F_BEACON + 1, "Two! The Salt Light is last, out along the shore."),
                        (
                            F_BEACON + 2,
                            "All three are lit... Then the Hush has only one place left to hide. My old post. The \
                            Tallow Light.",
                        ),
                        (F_END, "You didn't drive the dark away. You kept it company. I'm so proud of you."),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Fernway",
        biome: Biome::Meadow,
        tune: Tune::Road,
        roof: 0,
        lit_by: F_BEACON,
        dark: false,
        wild: &[(6, 40), (10, 25), (14, 20), (8, 15), (104, 14), (116, 14), (53, 10)],
        lvls: (2, 5),
        rows: &[
            "TTTTTTTTTT22TTTTTTTTTT",
            "TTTTTTTT..::..TTTTTTTT",
            "TT....,...::...\"\"\"\"TTT",
            "TT.TT.....::..\"\"\"\"\"\"TT",
            "T..TT..5..::..\"\"\"\"\"\"TT",
            "T.........::.Q.\"\"\"\"TTT",
            "T\"\"\"\"...:::....,...TTT",
            "T\"\"\"\"\"..::......TTTTTT",
            "T\"\"\"\"\"..::.TT..d....TT",
            "8&::::::::.TT.f...7..T",
            "8&::::::::..T.T.....,T",
            "TTTTTT..::..T.TT\"\"\"\"TT",
            "Tg~~TT..:::.T..\"\"\"\"\"\"T",
            "T~~~~T...::.TT.\"\"\"\"\"\"T",
            "T~~~~.....:.....\"\"\"\"TT",
            "T~~~~~..,.:..,......TT",
            "T~~~~~....::...TTTTTTT",
            "TT~~~......::....,..TT",
            "TTTT.TTTT.4::.TT....TT",
            "T....\"\"\"T..::.TT\"\"\"\".T",
            "T.6.\"\"\"\"\"..::..\"\"\"\"\"\"T",
            "T...\"\"\"\"\"..:...\"\"\"\"\"\"T",
            "TT...\"\"\"..::....\"\"\"\".T",
            "TTT,......::..,......T",
            "TTTTTT.3..::..TTT..TTT",
            "TTTTTTTT..::.TTTTTTTTT",
            "TTTTTTTTTT11TTTTTTTTTT",
        ],
        ents: &[
            ('g', '.', Nook(1, Find(&[Prize::Item(DEW, 3)]))),
            ('d', '.', Nook(2, Snag(PRUNE))),
            ('8', ':', Warp(WHISPER, '1', LEFT)),
            ('&', ':', Fog(F_BEACON)),
            ('Q', '.', Asker(0, look::ELDER, DOWN)),
            ('1', ':', Warp(WICK, '1', DOWN)),
            ('2', ':', Warp(MOSS, '1', UP)),
            ('3', '.', Sign("FERNWAY\nNorth: Mossmere. South: Wickhollow.\nPlease do not wake the thistles.")),
            ('4', '.', Keeper(0, RIGHT)),
            ('5', '.', Keeper(1, RIGHT)),
            ('6', '.', Item(1, LANTERN, 3)),
            ('7', '.', Item(2, HONEY, 1)),
        ],
    },
    Map {
        name: "Mossmere",
        biome: Biome::Meadow,
        tune: Tune::Mossmere,
        roof: 0x4f9a68,
        lit_by: F_BEACON,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "TTTTTTTTTTTTTTTTTTTTTTTTTT",
            "TT....,..de#####TT...,..TT",
            "T..~~~~...##.B.##........T",
            "T.~~~~~~..#..4..#..RRRRR.T",
            "T.~~i.~~....::.....RRRRR.T",
            "T.~~~~~~..,.::.$$$.WwWwW.T",
            "T..~~~~..G..::.....WW2WW.T",
            "T....=......::..L....:...T",
            "T..5.=..::::::::::::::..XT",
            "T.......:...::....K..::X&3",
            "T..,....:...::..6....::X&3",
            "T.RRRRR.:...::......,...XT",
            "T.RRRRR.:...::...~~~~~...T",
            "T.WwWwW.:...::..~~~g~~~..T",
            "T.WW8WW.:.7.::..~~~~~~~..T",
            "T...::::::::::.Q.~~~~~.,.T",
            "TT........L.::..........TT",
            "TTTT..,.....::....TTTTTTTT",
            "TTTTTTTTTTTT11TTTTTTTTTTTT",
        ],
        ents: &[
            ('X', ':', Nook(48, Snag(PRUNE))),
            ('g', '.', Nook(6, Find(&[Prize::Item(EMBERSEED, 1)]))),
            ('d', '.', Nook(7, Snag(PRUNE))),
            ('e', '.', Nook(8, Find(&[Prize::Item(DEW, 2), Prize::Item(LANTERN, 2)]))),
            (
                'i',
                '.',
                Npc(
                    look::SAILOR,
                    RIGHT,
                    &[(
                        F_ALWAYS,
                        "I rowed out here for a quiet nap, and the boat went home without me. Best nap of my life.",
                    )],
                ),
            ),
            ('Q', '.', Asker(1, look::ROSE, DOWN)),
            ('1', ':', Warp(FERN, '2', DOWN)),
            ('2', 'D', Warp(HMOSS, '1', UP)),
            ('3', ':', Warp(CAVE, '1', RIGHT)),
            ('&', ':', Fog(F_BEACON)),
            ('$', '.', Stall(0, look::INDIGO, F_BEACON)),
            (
                'K',
                '.',
                Later(
                    F_BEACON,
                    look::KEEPER,
                    DOWN,
                    &[
                        (
                            F_BEACON,
                            "I came to see the light and stayed for the frogs. That cart by the hill has a bit of \
                            everything.",
                        ),
                        (F_BEACON + 2, "They say the ferry runs again. I may go. The frogs say I won't."),
                        (F_END, "Best summer Mossmere ever had. The frogs agree, at length."),
                    ],
                ),
            ),
            (
                'G',
                '.',
                Pastime(
                    1,
                    look::SAILOR,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "The Lily Dash! Once round the lake, any kin, any size. The fog won't stop us racing.",
                        ),
                        (
                            F_BEACON,
                            "Now we can see the course, the Lily Dash is twice the fun! There's a purse for every \
                            finisher.",
                        ),
                        (
                            F_BEACON + 2,
                            "Runners are coming from right across Tarnholm. It's the best Lily Dash in years!",
                        ),
                    ],
                ),
            ),
            ('8', 'D', Warp(CMOSS, '1', UP)),
            ('B', '.', Beacon(0)),
            ('4', '.', Keeper(2, DOWN)),
            ('7', '.', Sign("MOSSMERE\nHearthhouse to the north-east. Beacon hill straight up. Mind the frogs.")),
            (
                '5',
                '.',
                Npc(
                    look::ELDER,
                    RIGHT,
                    &[
                        (
                            F_ALWAYS,
                            "The lake used to glow green at night. Then the Moss Light went out, and Brindle stopped \
                            smiling.",
                        ),
                        (
                            F_BEACON,
                            "Look at it shimmer! I'd forgotten the colour of my own lake.\n\
                            Brambles in your way? A Moss kin talks them round, and claws or antlers give them a \
                            trim. Fernway's full of Thistlepip.",
                        ),
                        (F_BEACON + 2, "They hold the Lily Dash by moonlight now. I shout for whoever is last."),
                        (F_END, "My grandchildren asked me what fog was. I had to think about it."),
                    ],
                ),
            ),
            (
                '6',
                '.',
                Npc(
                    look::INDIGO,
                    LEFT,
                    &[
                        (
                            F_ALWAYS,
                            "Fog and brambles, right across the east road. The fog waits for a lit beacon. The \
                            brambles only ever listened to Warden Brindle.",
                        ),
                        (
                            F_BEACON,
                            "The fog's gone! Cinder Hollow is just past the brambles. Bring something that likes the \
                            wet.\n\
                            Halfway in, the dark gets stubborn. Ask something bright to shine, like an Ashlet or a \
                            Waxipede.",
                        ),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Cinder Hollow",
        biome: Biome::Cave,
        tune: Tune::Cave,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: true,
        wild: &[(19, 35), (21, 30), (14, 20), (12, 15), (101, 14), (165, 10), (34, 10), (161, 16)],
        lvls: (7, 10),
        rows: &[
            "%%%%%%%%%%%%%%%%%%%%%%%%",
            "%%%uuuu%%%%oooooo%%%%%%%",
            "%%uuuuuuo%%ooooooo%%o5%%",
            "%%uuuuuuooXoo^oooooooo%%",
            "%%%uuuuoo%%%oooooo%%%%%%",
            "%%%%oooo%%%%%%oo%%%%%%%%",
            "%%%%%oo%%%%%%%oo%%uuuu%%",
            "%%~~~oo%%%ooooooouuuuuu%",
            "%~~~~oo^%%oo3ooooouuuuu%",
            "%~~~ooo%%%ooooo%%%uuuu%%",
            "%g~oooo%%%%%%oo%%%%oo%%%",
            "%%%%ooo%%%%%oo%%%%%oo%%%",
            "%%%ooooooo%%d%%%%%%oo%%%",
            "%oooo%ooooooo^%7oooooo2%",
            "1oooo%%%oooooo4oooooooo2",
            "1ooo^%%%uuuuoo%%oooo^%%%",
            "%ooo%%%uuuuuuo%%%%%%%%%%",
            "%%%%%%%%uuuu%%%6oo%%oi%%",
            "%%%%%%%%8ooooooooooeooo%",
            "%%%%%%%%%%%%%%%%%%%%%%%%",
        ],
        ents: &[
            ('X', 'o', Nook(49, Snag(SHINE))),
            ('g', 'o', Nook(12, Find(&[Prize::Item(HONEY, 2)]))),
            ('d', 'o', Nook(9, Snag(CRUMBLE))),
            ('e', 'o', Nook(10, Snag(SHINE))),
            ('i', 'o', Nook(11, Find(&[Prize::Item(BRIGHT, 1), Prize::Item(EMBERSEED, 1)]))),
            ('7', 'V', Warp(TUMBLE, '1', UP)),
            ('8', 'V', Warp(GROTTO, '1', LEFT)),
            ('1', 'o', Warp(MOSS, '3', LEFT)),
            ('2', 'o', Warp(KILN, '1', RIGHT)),
            ('3', 'o', Keeper(3, RIGHT)),
            ('4', 'o', Keeper(4, LEFT)),
            ('5', 'o', Item(3, EMBERSEED, 1)),
            ('6', 'o', Item(4, BRIGHT, 2)),
        ],
    },
    Map {
        name: "Kilnrow",
        biome: Biome::Meadow,
        tune: Tune::Kilnrow,
        roof: 0xd98a3f,
        lit_by: F_BEACON + 1,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "############O#############",
            "#####.....,....####.B.####",
            "###..RRRRR.P...###..4..###",
            "##...RRRRR...,..##.....###",
            "##...WwWwW.......#..::..##",
            "##...WW2WW..L.$$$...::..##",
            "##.....:............::...#",
            "1:::::::::::::::::::::::&9",
            "1:::::::::::::::::::::::&9",
            "##..,...K..::.Q.......:..#",
            "##.........::..RRRRR..:..#",
            "##..5......::..RRRRR..:.,#",
            "##.....6...::..WwWwW..:..#",
            "##..fff....::..WW8WW..:..#",
            "##..f,f..7.::....::::::..#",
            "##.........::.L..........#",
            "####....,..XX........#d###",
            "##########X&&X########.e##",
            "##########T33T############",
        ],
        ents: &[
            ('X', ':', Nook(50, Snag(CRUMBLE))),
            ('d', '.', Nook(13, Snag(CRUMBLE))),
            ('e', '.', Nook(14, Find(&[Prize::Item(EMBERSEED, 2)]))),
            ('9', ':', Warp(FELL, '1', RIGHT)),
            ('Q', '.', Asker(2, look::MINER, DOWN)),
            ('P', '.', Asker(3, look::KEEPER, DOWN)),
            ('1', ':', Warp(CAVE, '2', LEFT)),
            ('2', 'D', Warp(HKILN, '1', UP)),
            ('3', ':', Warp(SHORE, '1', DOWN)),
            ('&', ':', Fog(F_BEACON + 1)),
            ('8', 'D', Warp(CKILN, '1', UP)),
            ('B', '.', Beacon(1)),
            ('4', '.', Keeper(5, DOWN)),
            ('O', 'V', Warp(BAKERY, '1', UP)),
            ('$', '.', Stall(1, look::MOSS, F_BEACON + 1)),
            (
                'K',
                '.',
                Later(
                    F_BEACON + 1,
                    look::SAILOR,
                    DOWN,
                    &[
                        (F_BEACON + 1, "I followed the smell of bread up from the shore. Fourth loaf. No regrets."),
                        (F_BEACON + 2, "I ought to go home, now the Salt Light's burning. After this loaf."),
                        (F_END, "I live here now. They gave me an apron."),
                    ],
                ),
            ),
            ('7', '.', Sign("KILNROW\nBread, bricks and beacons since forever.")),
            (
                '5',
                '.',
                Npc(
                    look::MINER,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Warden Sable fights with ember and stone. If you've a Tide friend, now's their moment.",
                        ),
                        (
                            F_BEACON + 1,
                            "The Kiln Light! My loaves are rising just looking at it.\n\
                            Stone kin crumble a cracked rock, and so can anything big and heavy. Cinder Hollow's \
                            full of Druzel.",
                        ),
                        (F_END, "Baked a loaf in the shape of a stag. Nobody will let me cut it."),
                    ],
                ),
            ),
            (
                '6',
                '.',
                Npc(
                    look::ROSE,
                    LEFT,
                    &[
                        (
                            F_ALWAYS,
                            "Kin blaze up into bigger shapes when they grow. My Ashlet did it at level 15 and sat on \
                            my hat.\n\
                            The south road? Half the cliff is sitting on that. If anyone can shift it, it's Warden \
                            Sable.",
                        ),
                        (
                            F_BEACON + 1,
                            "Been home to see your Nana? Open the map, pick a village you know, and something with \
                            wings will take you there. Skyreach Fell is full of them.\n\
                            The sea's down the south road, once you've crumbled those rocks. You can smell it if you \
                            ignore the bread.",
                        ),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Gullstep Shore",
        biome: Biome::Shore,
        tune: Tune::Shore,
        roof: 0,
        lit_by: F_BEACON + 2,
        dark: false,
        wild: &[
            (20, 28),
            (18, 24),
            (22, 22),
            (10, 14),
            (16, 12),
            (149, 14),
            (126, 10),
            (144, 12),
            (146, 8),
            (147, 8),
            (153, 10),
            (148, 7),
            (163, 10),
            (156, 8),
        ],
        lvls: (12, 15),
        rows: &[
            "TTTT11TTTTTTTTTTTT8TTTTTTTTTTTTTTTTT",
            "TT..::...,...TTT..&..TTTT......TTTTT",
            "TT..::.......TT...6...TT..\"\"\"\"...TTT",
            "T...::..\"\"\"\"..T.......T..\"\"\"\"\"\"...TT",
            "T...::.\"\"\"\"\"\"....,......\"\"\"\"\"\"\"\"..TT",
            "T,..::.\"\"\"\"\"\"..Q.......4.\"\"\"\"\"\"...TT",
            "T...:::::::::::::::::::::::::::::::2",
            "T....::::::::::::::::::::::::::::::2",
            "Tssss...sss3sssssnnnnssssssss...,.TT",
            "TsssssssssssssssnnnnnnssssssssssssTT",
            "TssnnnnsssssssssnnnnnnsssssnnnnsssTT",
            "TsnnnnnnssssssssssnnssssssnnnnnnssTT",
            "TssnnnnsssssssssssssssssssssnnssssTT",
            "~~~ssss5ss~~~~~sssssss~~~~ssssss~~~~",
            "~~~~~~~~~~~~~~~~sss~~~~~~~~~~~~~~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~sssss~~~~~~",
            "~~~~~~ss~~~~~~~~~~~~~~~~ssnnsss~~~~~",
            "~~~~~sgss~~~~~~~~~~~~~~ssnnnn.ss~~~~",
            "~~~~~~ss~~~~~~~~~~~~~~~ss\"\"..i.s~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~ss\"\"\"...ss~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~ss\"\"###ss~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~sss.#e#ss~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~ss.#d#s~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~~sssssss~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~~~sssss~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
            "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        ],
        ents: &[
            ('g', 's', Nook(42, Find(&[Prize::Item(HONEY, 2)]))),
            ('d', 's', Nook(43, Snag(CRUMBLE))),
            ('e', '.', Nook(44, Find(&[Prize::Charm(VANE), Prize::Item(EMBERSEED, 2)]))),
            (
                'i',
                '.',
                Npc(
                    look::ELDER,
                    LEFT,
                    &[(
                        F_ALWAYS,
                        "Welcome to Gull Rock, population me. And four hundred gulls, but they don't vote.\n\
                        There's a cracked stone round the south side. I've been meaning to look behind it since \
                        spring.",
                    )],
                ),
            ),
            ('8', 'V', Warp(VAULT, '1', UP)),
            ('&', '.', Fog(F_BEACON + 2)),
            ('Q', '.', Asker(5, look::SAILOR, DOWN)),
            ('1', ':', Warp(KILN, '3', UP)),
            ('2', ':', Warp(SALT, '1', RIGHT)),
            ('3', 's', Keeper(6, UP)),
            ('4', '.', Keeper(7, DOWN)),
            ('5', 's', Item(5, HONEY, 2)),
            ('6', '.', Item(6, BRIGHT, 2)),
        ],
    },
    Map {
        name: "Saltspire",
        biome: Biome::Shore,
        tune: Tune::Saltspire,
        roof: 0x4a7fc0,
        lit_by: F_BEACON + 2,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "TTTTTTTTTTT33TTTTTTTTTTTTT",
            "TTTT.....T.&&.T....,..TTTT",
            "T..,.......::...RRRRR...TT",
            "T.RRRRR....::...RRRRR....T",
            "T.RRRRR..L.::...WwWwW....T",
            "T.WwWwW....::...WW2WW.L..T",
            "T.WW9WW....::.....:......T",
            "T...::::::::::::::::.....T",
            "1::::::::::::::::::::::..T",
            "1::::.$$$...::......K.:..T",
            "T....,...7..::..5.Q...:.,T",
            "Tssssssssssssssssssssssss~",
            "~sssssss6ssssssssssss4ss~~",
            "~~~ssssssss===sssssssBs~~~",
            "~~~~~~~~~~~G==~~~~sssss~~~",
            "~~~ss~~~~~~===~~~~~~~~~~~~",
            "~~~gs~~~~~~=8=~~~~~~~~~~~~",
            "~~~~~~~~~~~!!!~~~~~~~~~~~~",
            "~~~~~~~~~~~FFF~~~~~~~~~~~~",
        ],
        ents: &[
            ('g', 's', Nook(45, Find(&[Prize::Item(HONEY, 2), Prize::Item(BRIGHT, 1)]))),
            ('F', '=', Warp(LOW, '1', UP)),
            ('!', '=', Fog(F_BEACON + 2)),
            ('Q', '.', Asker(6, look::INDIGO, DOWN)),
            ('1', ':', Warp(SHORE, '2', LEFT)),
            ('2', 'D', Warp(HSALT, '1', UP)),
            ('3', ':', Warp(MARSH, '1', UP)),
            ('&', ':', Fog(F_BEACON + 2)),
            ('9', 'D', Warp(CSALT, '1', UP)),
            ('B', 's', Beacon(2)),
            ('4', 's', Keeper(8, UP)),
            ('$', '.', Stall(2, look::ROSE, F_BEACON + 2)),
            (
                'K',
                '.',
                Later(
                    F_BEACON + 2,
                    look::MINER,
                    DOWN,
                    &[
                        (
                            F_BEACON + 2,
                            "Came down from Kilnrow to hang the lamps. Never seen so much water. Who fills it?",
                        ),
                        (F_END, "I've learned to swim! Well. I've learned to stand in it."),
                    ],
                ),
            ),
            (
                'G',
                '=',
                Pastime(
                    0,
                    look::ELDER,
                    RIGHT,
                    &[
                        (
                            F_ALWAYS,
                            "Fog or no fog, the fish still need measuring. The harbour pays for every one in the book.",
                        ),
                        (
                            F_BEACON + 2,
                            "Salt Light's burning! The deep ones are coming in to look at it. Grand day for a line.",
                        ),
                        (F_END, "There's a cod under this pier older than me. We have an understanding."),
                    ],
                ),
            ),
            ('7', '.', Sign("SALTSPIRE\nHarbour, beacon, and the best soup in Tarnholm.")),
            ('8', '=', Item(7, EMBERSEED, 2)),
            (
                '5',
                '.',
                Npc(
                    look::SAILOR,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Three years since Marlo's sister sailed out. Marlo stands by that beacon every night \
                            and never lights it.",
                        ),
                        (
                            F_BEACON + 2,
                            "There's a sail on the horizon! It might be... No. I'll let Marlo see first.\n\
                            And the ferry is running again! It goes from the end of the pier, out to the far isles.",
                        ),
                    ],
                ),
            ),
            (
                '6',
                's',
                Npc(
                    look::ELDER,
                    RIGHT,
                    &[
                        (
                            F_ALWAYS,
                            "The Hush was a guardian once. When folk stopped tending the Tallow Light, it stayed in \
                            the dark by itself.\n\
                            The middle of the causeway fell in years ago. You'd have to swim it, and nobody swims \
                            with the Hush on the water.",
                        ),
                        (
                            F_BEACON + 2,
                            "Any Tide kin will carry you, and so will a fish or a frog. Barnabub like the shore, \
                            west of here.\n\
                            The causeway's north, past the fog. If the sea has the middle of it, swim across and \
                            look for the winch.",
                        ),
                        (F_END, "A golden stag walked the beach at dawn. I bowed. It bowed back!"),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Hush Causeway",
        biome: Biome::Marsh,
        tune: Tune::Marsh,
        roof: 0,
        lit_by: F_END,
        dark: false,
        wild: &[(23, 45), (14, 15), (16, 20), (22, 20), (40, 16), (190, 14), (191, 12), (194, 12), (195, 9)],
        lvls: (17, 20),
        rows: &[
            "~~~~~~~~TTT22TTT~~~~~~",
            "~~~~~TTT...::...TT~~~~",
            "~~~TT..,...::.....T~~~",
            "~~T....\"\"\".::.\"\"\"..T~~",
            "~~T...\"\"\"\"\"::\"\"\"\"\"..T~",
            "~T....\"\"\"\".::.\"\"\"\"..T~",
            "~T.4...\"\"..::...\"...T~",
            "~~TT....,..3:.....TT~~",
            "~~~~~~~~~~~YYM~~~~~~~~",
            "~~~~g.~~~~~XX~~~~~~~~~",
            "~~~~~~~~~~~XX~~~~~~~~~",
            "~~TTT~~....YY....TTT~~",
            "~T...\"\"\"\"..::..,...5T~",
            "~T..\"\"\"\"\"\".::.\"\"\"\"..T~",
            "~T..\"\"\"\"\"\".::\"\"\"\"\"\".T~",
            "~~T..\"\"\"\"..::.\"\"\"\".T~~",
            "~~~TT....,.::.....T~~~",
            "~~~~~~TT.6.::..TTT~~~~",
            "~~~~~~~~TTT11TTT~~~~~~",
        ],
        ents: &[
            ('X', '=', If(When::before(&[F_GAP]), '~', &Ent::Thing(&PLANKS))),
            ('Y', ':', If(When::after(&[F_GAP]), ':', &Ent::Thing(&STUMPS))),
            ('M', '.', Ent::Thing(&WINCH)),
            ('g', '.', Nook(47, Find(&[Prize::Item(NIGHTHEART, 1)]))),
            ('1', ':', Warp(SALT, '3', DOWN)),
            ('2', ':', Warp(TALLOW, '1', UP)),
            ('3', ':', Keeper(9, DOWN)),
            ('4', '.', Item(8, HONEY, 3)),
            ('5', '.', Item(9, EMBERSEED, 1)),
            ('6', '.', Sign("The paint has worn away. Someone has scratched below:\n'It only wants company.'")),
        ],
    },
    Map {
        name: "The Tallow Light",
        biome: Biome::Tower,
        tune: Tune::Tallow,
        roof: 0,
        lit_by: F_END,
        dark: true,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||||",
            "||||||_33_||||||",
            "||||__3333__||||",
            "|||____33____|||",
            "|||L_4______L|||",
            "||____rrrr____||",
            "||____rrrr____||",
            "||L___rrrr___L||",
            "||____rrrr____||",
            "|||___rrrr___|||",
            "|||L__rrrr__L|||",
            "||||__rrrr__||||",
            "|||||_rr2r_|||||",
            "|||||||11|||||||",
        ],
        ents: &[
            ('4', '_', Trial),
            ('1', 'x', Warp(MARSH, '2', DOWN)),
            ('3', '_', Boss),
            ('2', 'r', Sign("An old brass plate reads: 'LAST LAMP BEFORE THE SEA. LEAVE IT BURNING.'")),
        ],
    },
    Map {
        name: "Mossmere Hearth",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|kp__hh__kkkk|",
            "|____2___c_3_|",
            "|________cccc|",
            "|__rrrr______|",
            "|Q_rrrr___t__|",
            "|p________4_p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('Q', '_', Asker(4, look::KEEPER, RIGHT)),
            ('1', 'x', Warp(MOSS, '2', DOWN)),
            ('2', '_', Host(look::ROSE)),
            ('3', '_', Shop(look::KEEPER)),
            (
                '4',
                '_',
                Npc(
                    look::MOSS,
                    UP,
                    &[(
                        F_ALWAYS,
                        "Moss beats Tide, Tide beats Ember, Ember beats Moss. I have it stitched on a pillow.\n\
                        Stone beats Spark, Spark beats Gale, Gale beats Stone. That's the other side of the pillow.",
                    )],
                ),
            ),
        ],
    },
    Map {
        name: "Kilnrow Hearth",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: HEARTH,
        ents: &[
            ('1', 'x', Warp(KILN, '2', DOWN)),
            ('2', '_', Host(look::ELDER)),
            ('3', '_', Shop(look::MINER)),
            (
                '4',
                '_',
                Npc(
                    look::INDIGO,
                    UP,
                    &[(
                        F_ALWAYS,
                        "Kin remember every move they've ever learned. Open the Kin menu to swap which four they use.",
                    )],
                ),
            ),
        ],
    },
    Map {
        name: "Saltspire Hearth",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: HEARTH,
        ents: &[
            ('1', 'x', Warp(SALT, '2', DOWN)),
            ('2', '_', Host(look::SAILOR)),
            ('3', '_', Shop(look::ROSE)),
            (
                '4',
                '_',
                Npc(
                    look::KEEPER,
                    UP,
                    &[(
                        F_ALWAYS,
                        "Gloom and Glow each dazzle the other. Bring a sturdy friend to the Tallow Light, and plenty \
                        of Honeyglow.",
                    )],
                ),
            ),
        ],
    },
    Map {
        name: "Baker's Cottage",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|kk_hh___p_bb|",
            "|__________bb|",
            "|___tt_______|",
            "|___tt__2____|",
            "|_____rr___3_|",
            "|p____rr____p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(WICK, '3', DOWN)),
            ('3', '_', Item(10, LANTERN, 5)),
            (
                '2',
                '_',
                Npc(
                    look::KEEPER,
                    LEFT,
                    &[
                        (F_ALWAYS, "Take the paper lanterns in the corner, dear. I only fold them to calm my nerves."),
                        (F_END, "Clear skies! I may never fold another lantern. ...I'll fold ONE more."),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Frogkeeper's Cottage",
        biome: Biome::Indoor,
        tune: Tune::Mossmere,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|kk_hh__p_bb_|",
            "|_________bb_|",
            "|__2_________|",
            "|____rrrr__t_|",
            "|_3__rrrr__t_|",
            "|p__________p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(MOSS, '8', DOWN)),
            ('3', '_', Item(11, DEW, 3)),
            (
                '2',
                '_',
                Npc(
                    look::MOSS,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Eleven frogs live here, and me. I pay the rent.\n\
                            Take those dewdrops, the frogs have plenty.",
                        ),
                        (F_BEACON, "They sang all night when the Moss Light came back. All night. All eleven."),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Glazier's Workshop",
        biome: Biome::Indoor,
        tune: Tune::Kilnrow,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|hh_kkkk__p__|",
            "|____________|",
            "|_tt____2____|",
            "|_tt_________|",
            "|____rrr___3_|",
            "|p___rrr____p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(KILN, '8', DOWN)),
            ('3', '_', Item(12, BRIGHT, 2)),
            (
                '2',
                '_',
                Pastime(
                    2,
                    look::MINER,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Every glass lantern on the island starts as sand and ends as somebody's friend.\n\
                            Those two by the wall came out crooked. They shine just the same, so take them.",
                        ),
                        (F_BEACON + 1, "With the Kiln Light lit, I can finally see what I'm blowing!"),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Netloft",
        biome: Biome::Indoor,
        tune: Tune::Saltspire,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|p__kk_hh__p_|",
            "|____________|",
            "|_3____2__tt_|",
            "|_________tt_|",
            "|_bb__rrr____|",
            "|_bb__rrr___p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(SALT, '9', DOWN)),
            ('3', '_', Item(13, HONEY, 2)),
            (
                '2',
                '_',
                Npc(
                    look::ELDER,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Marlo's sister left her honey here for the voyage home. It keeps for years, you know.\n\
                            Take a little. She'd want a lamplighter to have it.",
                        ),
                        (F_BEACON + 2, "I've aired her bed and put the kettle on. Just in case."),
                    ],
                ),
            ),
        ],
    },
    crate::world::isles::DOWN_MAP,
    crate::world::isles::WHISPER_MAP,
    crate::world::isles::GROTTO_MAP,
    crate::world::isles::FELL_MAP,
    crate::world::isles::VAULT_MAP,
    Map {
        name: "Low Harbour",
        biome: Biome::Shore,
        tune: Tune::Harbour,
        roof: 0x4f8f9a,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "~~~~~~~~~~~~33~~~~~~~~~~~~",
            "~gs~~~~~~~~~==~~~~~~~~~~~~",
            "~~~~ssssTTs.==.sTTssss~~~~",
            "~~ssTT..T...::...T..TTss~~",
            "~ssT.RRRRR..::.......TTs~~",
            "~sT..RRRRR..::..6.....Ts~~",
            "~sT..WwWwW.L::.......,.s~~",
            "~ss..WW5WW..::....fff..s~~",
            "~ss.,..:....::$$$.f,f.ss~~",
            "2=::::::::::::::::::::::=4",
            "2=::::::::::::::::::::::=4",
            "~ss..7..,...::..L.....ss~~",
            "~sTT.....8..::...K.,.Tss~~",
            "~~sTTT......::....TTTss~~~",
            "~~ssssssss..::.Gssssss~~~~",
            "~~~~ssssssss==ssssss~~~si~",
            "~~~~~~~~~~~~==~~~~~~~~~s~~",
            "~~~~~~~~~~~~11~~~~~~~~~~~~",
        ],
        ents: &[
            ('g', 's', Nook(46, Find(&[Prize::Item(HONEY, 3)]))),
            (
                'i',
                's',
                Npc(
                    look::SAILOR,
                    LEFT,
                    &[(
                        F_ALWAYS,
                        "You swam? All that way? There's a perfectly good jetty.\n...No, you're right. This is better.",
                    )],
                ),
            ),
            ('1', '=', Warp(SALT, 'F', UP)),
            ('2', '=', Warp(RIME, '1', LEFT)),
            ('3', '=', Warp(CIDER, '1', UP)),
            ('4', '=', Warp(FLATS, '1', RIGHT)),
            ('5', 'D', Warp(HLOW, '1', UP)),
            (
                '7',
                '.',
                Sign(
                    "LOW HARBOUR\n\
                    West jetty: Rimeholm. North jetty: Cider Isle.\n\
                    East jetty: Thunder Flats. South: home.",
                ),
            ),
            ('$', '.', Stall(3, look::KEEPER, F_ALWAYS)),
            (
                'G',
                '.',
                Pastime(
                    0,
                    look::MOSS,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Big water, big fish. There's one down there they call Old Fathom. I only ever saw the \
                            middle of it.",
                        ),
                        (
                            F_END,
                            "Ever since the Tallow Light woke, the whole sea glitters at night. The fish are showing \
                            off.",
                        ),
                    ],
                ),
            ),
            (
                'K',
                '.',
                Later(
                    F_END,
                    look::ELDER,
                    DOWN,
                    &[(
                        F_END,
                        "I sailed out here for a weekend, forty years ago. The soup was good. I might catch \
                        tomorrow's ferry home. Might.",
                    )],
                ),
            ),
            (
                '6',
                '.',
                Npc(
                    look::SAILOR,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "Folk out here never lost their lights. They just couldn't see yours any more.\n\
                            It gets wilder the further you sail. Rimeholm's the gentlest place to start.",
                        ),
                        (F_END, "Heard you lit the Tallow Light! Half the isles rowed out to look at it."),
                    ],
                ),
            ),
            (
                '8',
                '.',
                Npc(
                    look::INDIGO,
                    RIGHT,
                    &[(
                        F_ALWAYS,
                        "Great old kin keep watch over the isles. One on each. They won't come to just any lantern, \
                        so bring good ones.",
                    )],
                ),
            ),
        ],
    },
    Map {
        name: "Harbour Hearth",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: HEARTH,
        ents: &[
            ('1', 'x', Warp(LOW, '5', DOWN)),
            ('2', '_', Host(look::MOSS)),
            ('3', '_', Shop(look::SAILOR)),
            (
                '4',
                '_',
                Npc(
                    look::MINER,
                    UP,
                    &[(
                        F_ALWAYS,
                        "I sell every heartstone there is. Some kin turn into something quite different near the \
                        right one.",
                    )],
                ),
            ),
        ],
    },
    crate::world::isles::RIME_MAP,
    crate::world::isles::CIDER_MAP,
    crate::world::isles::FLATS_MAP,
    crate::world::isles::ASH_MAP,
    crate::world::isles::FOUNDRY_MAP,
    crate::world::isles::NIGHT_MAP,
    crate::world::isles::STAR_MAP,
    crate::features::puzzle::TUMBLE_MAP,
    crate::features::puzzle::GALLERY_MAP,
    crate::features::puzzle::HALL_MAP,
    Map {
        name: "Record Loft",
        biome: Biome::Indoor,
        tune: Tune::Town,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|kkkk_hh_kkkk|",
            "|____________|",
            "|__tt_2__p___|",
            "|__tt____3_bb|",
            "|_____rr___bb|",
            "|p____rr____p|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(WICK, 'H', DOWN)),
            (
                '2',
                '_',
                Pastime(
                    3,
                    look::ROSE,
                    DOWN,
                    &[
                        (
                            F_ALWAYS,
                            "I'm Nettie, and I keep the island's records. Fishing, the Lily Dash at Mossmere, \
                            glassblowing at Kilnrow... Master one and I'll find you a keepsake.",
                        ),
                        (F_BEACON, "One beacon relit! That goes in the book in green ink. Now, records."),
                        (F_BEACON + 1, "Two beacons! I've bought red ink specially. Now, records."),
                        (F_BEACON + 2, "Three beacons in the book, and the last page is waiting. Now, records."),
                        (F_END, "The Hush, befriended. I had to start a new volume. Now, records."),
                    ],
                ),
            ),
            (
                '3',
                '_',
                Npc(
                    look::MOSS,
                    LEFT,
                    &[
                        (F_ALWAYS, "Nettie wrote down how many biscuits I had. Nine. It's official."),
                        (
                            F_BEACON,
                            "I'm training for the Lily Dash. My Budwick runs best on reeds, so that's where we run.",
                        ),
                        (
                            F_BEACON + 2,
                            "A kin at home on the ground hardly gets puffed at all. That's when you sprint!",
                        ),
                        (F_END, "Eleven biscuits. New record."),
                    ],
                ),
            ),
        ],
    },
    Map {
        name: "Old Bakehouse",
        biome: Biome::Indoor,
        tune: Tune::Kilnrow,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows: &[
            "||||||||||||||",
            "|p_hh_hh_hh_p|",
            "|____________|",
            "|_tttt__2____|",
            "|_________tt_|",
            "|__3_rrr__tt_|",
            "|bb__rrr____p|",
            "|bb__________|",
            "||||||1|||||||",
        ],
        ents: &[
            ('1', 'x', Warp(KILN, 'O', DOWN)),
            (
                '2',
                '_',
                Npc(
                    look::ELDER,
                    LEFT,
                    &[
                        (
                            F_ALWAYS,
                            "Three ovens, cut into the hill by my great-grandmother. Only one stays lit since the \
                            Hush came.",
                        ),
                        (
                            F_BEACON + 1,
                            "All three ovens, roaring! I've had to open a window, and we don't have a window.",
                        ),
                        (
                            F_END,
                            "Folk are walking here from Wickhollow for a bun. A bun! It's four days if you stop to \
                            chat.",
                        ),
                    ],
                ),
            ),
            (
                '3',
                '_',
                Npc(
                    look::INDIGO,
                    RIGHT,
                    &[
                        (F_ALWAYS, "I sweep the ash. Sometimes the ash looks back. That's how you get an Ashlet."),
                        (
                            F_BEACON + 1,
                            "The glazier down the hill lets you blow your own lanterns. Slow breaths, she says. \
                            Slower than that.",
                        ),
                        (
                            F_BEACON + 2,
                            "We send a crate of buns to Saltspire every morning. They send back a crate of fish. \
                            We've asked them to stop.",
                        ),
                    ],
                ),
            ),
        ],
    },
];

impl Map {
    pub fn w(&self) -> i32 {
        self.rows[0].len() as i32
    }
    pub fn h(&self) -> i32 {
        self.rows.len() as i32
    }
    pub fn raw(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w() || y >= self.h() {
            return ' ';
        }
        self.rows[y as usize].as_bytes()[x as usize] as char
    }
    /// Terrain with entity markers resolved to what lies beneath them.
    pub fn tile(&self, x: i32, y: i32) -> char {
        let c = self.raw(x, y);
        self.ents.iter().find(|e| e.0 == c).map_or(c, |e| e.1)
    }
    /// The same, for a game that has come this far: something conditional leaves its other tile until its time.
    pub fn tile_in(&self, x: i32, y: i32, flags: &[bool]) -> char {
        let c = self.raw(x, y);
        match self.ents.iter().find(|e| e.0 == c) {
            Some((_, _, If(w, shut, _))) if !w.holds(flags) => *shut,
            Some(e) => e.1,
            None => c,
        }
    }
    pub fn ent(&self, x: i32, y: i32) -> Option<&'static Ent> {
        let (c, ents) = (self.raw(x, y), self.ents);
        ents.iter().find(|e| e.0 == c).map(|e| &e.2)
    }
    /// Everyone and everything on the map, there now or not.
    pub fn all(&self) -> impl Iterator<Item = &'static Ent> {
        let ents = self.ents;
        ents.iter().map(|e| e.2.core())
    }
    pub fn find(&self, c: char) -> Option<(i32, i32)> {
        self.rows.iter().enumerate().find_map(|(y, r)| r.find(c).map(|x| (x as i32, y as i32)))
    }
}
pub fn solid(c: char) -> bool {
    !".,:\"_rxosu=nDVq".contains(c)
}
pub fn wild_tile(c: char) -> bool {
    "\"un".contains(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_are_sound() {
        for (mi, m) in MAPS.iter().enumerate() {
            for (y, r) in m.rows.iter().enumerate() {
                assert_eq!(r.len(), m.w() as usize, "{} row {y}", m.name);
                for c in r.chars() {
                    let known = m.ents.iter().any(|e| e.0 == c) || "TRWwDLf~#%^=|kphbtc.,:\"_rxosunVq".contains(c);
                    assert!(known, "{} row {y}: unknown tile {c}", m.name);
                }
            }
            for (c, _, e) in m.ents {
                assert!(m.find(*c).is_some(), "{}: marker {c} unused", m.name);
                if let Warp(to, mk, d) = e.core() {
                    let t = &MAPS[*to];
                    let (x, y) = t.find(*mk).unwrap_or_else(|| panic!("{} -> {} {mk}", m.name, t.name));
                    let (dx, dy) = delta(*d);
                    assert!(!solid(t.tile(x + dx, y + dy)), "{} -> {}: lands in a wall", m.name, t.name);
                    assert!(
                        t.ents.iter().any(|(k, _, e)| k == mk && matches!(e.core(), Warp(b, ..) if *b == mi)),
                        "one-way warp from {}",
                        m.name
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn entities_resolve() {
    let (x, y) = MAPS[MOSS].find('B').unwrap();
    assert!(matches!(MAPS[MOSS].ent(x, y), Some(Beacon(0))));
}

/// Every door opens, and no fog bank or gate can be walked around.
#[cfg(test)]
#[test]
fn doors_open_and_fog_holds() {
    let fog = |m: &Map, x: i32, y: i32| matches!(m.ent(x, y).map(Ent::core), Some(Fog(_) | Mist(..)));
    for m in MAPS.iter() {
        for y in 0..m.h() {
            for x in 0..m.w() {
                if m.tile(x, y) == 'D' {
                    assert!(
                        matches!(m.ent(x, y).map(Ent::core), Some(Warp(..))),
                        "{}: door at {x},{y} leads nowhere",
                        m.name
                    );
                }
                if fog(m, x, y) {
                    // Whatever lies behind a fog tile must be unreachable while the fog stands.
                    let open = |x: i32, y: i32| !solid(m.tile(x, y)) && !fog(m, x, y);
                    let sides: Vec<_> =
                        (0..4).map(delta).map(|d| (x + d.0, y + d.1)).filter(|p| open(p.0, p.1)).collect();
                    let Some(&start) = sides.first() else { continue };
                    let (mut seen, mut q) = (vec![start], vec![start]);
                    while let Some(p) = q.pop() {
                        for d in 0..4 {
                            let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                            if open(n.0, n.1) && !seen.contains(&n) {
                                seen.push(n);
                                q.push(n);
                            }
                        }
                    }
                    assert!(
                        sides.len() < 2 || sides.iter().any(|p| !seen.contains(p)),
                        "{}: fog at {x},{y} can be walked around",
                        m.name
                    );
                    let gate = |p: &(i32, i32)| matches!(m.ent(p.0, p.1).map(Ent::core), Some(Warp(..)));
                    assert!(
                        !seen.iter().any(|p| gate(p) && (0..4).map(delta).any(|d| fog(m, p.0 + d.0, p.1 + d.1)))
                            || seen.len() < 6,
                        "{}: exit behind the fog is reachable",
                        m.name
                    );
                }
            }
        }
    }
}

/// Every kin can be befriended somewhere, or grown from one that can. The two legends of the new story may still be
/// waiting for theirs, but never turn up in the grass.
#[cfg(test)]
#[test]
fn every_kin_is_obtainable() {
    use crate::data::{N_COMMON, SPECIES};
    let mut got = vec![false; SPECIES.len()];
    for i in [0, 2, 4, 25] {
        got[i] = true;
    }
    for m in MAPS.iter() {
        for w in m.wild {
            assert!((w.0 as usize) < N_COMMON, "{} runs wild on {}", SPECIES[w.0 as usize].name, m.name);
            got[w.0 as usize] = true;
        }
        for e in m.all() {
            if let Guardian(sp, ..) = e {
                got[*sp as usize] = true;
            }
        }
    }
    for _ in 0..4 {
        for (i, s) in SPECIES.iter().enumerate() {
            if got[i] {
                if let Some(e) = s.evo {
                    got[e.1 as usize] = true;
                }
                for a in &s.alt {
                    got[a.1 as usize] = true;
                }
            }
        }
    }
    got[24] = true; // the Hush itself
    let missing: Vec<_> = (0..N_COMMON).filter(|&i| !got[i]).map(|i| SPECIES[i].name).collect();
    assert!(missing.is_empty(), "{} kin cannot be found: {missing:?}", missing.len());
}

#[cfg(test)]
#[test]
fn treasures_keepers_and_quests_appear_once() {
    use crate::{
        data::{KEEPERS, QUESTS},
        story,
    };
    let (mut items, mut keepers, mut quests, mut flags) = (vec![], vec![], vec![], vec![]);
    for m in MAPS.iter() {
        for e in m.all() {
            match *e {
                Item(i, ..) => {
                    items.push(i);
                    flags.push(item_flag(i));
                }
                Keeper(k, _) => {
                    keepers.push(k);
                    flags.push(k);
                }
                Asker(q, ..) => quests.push(q),
                Guardian(_, _, f) => flags.push(f),
                _ => {}
            }
        }
    }
    // A story keeper may instead be called on from a scene, so not every one stands on a map.
    keepers.retain(|k| *k < KEEPERS.len() || story::duel(*k).is_none());
    for (v, n) in [(&mut items, 50), (&mut keepers, KEEPERS.len()), (&mut quests, QUESTS.len())] {
        v.sort();
        assert_eq!(*v, (0..n).collect::<Vec<_>>());
    }
    let n = flags.len();
    flags.sort();
    flags.dedup();
    assert!(
        n == flags.len() && flags.iter().all(|f| *f < N_FLAGS && !(F_START..=F_ALWAYS).contains(f)),
        "{flags:?}"
    );
}
