//! The great desert's two eastern maps: the Long Sands, where the road from the jungle comes out, and the Dry Reach, where
//! there used to be a river.
//!
//! The way in is the road at the top of the Blooms. A dune sat on it until the jungle had its light (`JUNGLE_LIT`). From
//! the Long Sands the road goes north to Nooning (`nooning.rs`), or east to the Reach, and the Reach has a way of its own
//! to Nooning. Under the Reach lies a city (`evernoon.rs`), and one of its roofs sticks out of the river bed.
//!
//! What day and night change out here is in `hours.rs`, and the caravan is in `caravan.rs`.
use super::{desert_art, desert_people::*, hours::*, jungle::DUNE, places::DESERT, river::keeper};
use crate::data::{look, Prize, BRIGHT, CLOVER, CRAGHEART, DEW, HONEY, LANTERN, SWIFT_BELL};
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::features::Feature;
use crate::flags::{desert::*, jungle::JUNGLE_LIT, nooks::desert as nooks};
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    maps: &[SANDS_MAP, RIVERBED_MAP],
    patches: &[
        Patch::Swap(BLOOMS, 'D', If(When::before(&[JUNGLE_LIT]), ':', &Thing(&DUNE))),
        Patch::Add(BLOOMS, &[(52, 0), (53, 0)], '2', ':', Warp(SANDS, '1', UP)),
    ],
    duels: &[
        keeper(DUNSTAN, DUNE_NAMER, (50, 90)),
        keeper(KETURAH, MIRAGE_PAINTER, (50, 90)),
        keeper(PELL, SHELL_SEEKER, (50, 90)),
        keeper(EBB, DOUTER_EBB, (50, 88)),
    ],
    lines: DESERT_LIT_UP,
    stand: desert_art::landmarks,
    light: desert_art::lights,
    ..Feature::PLAIN
};

/// Dunes with a road between them. The Griddle, in the west, is the short way north, and only cool enough after dark.
const SANDS_MAP: Map = Map {
    name: "The Long Sands",
    roof: 0xc87a50,
    wild: &[(303, 14), (309, 12), (307, 11), (311, 9), (293, 4), (315, 4)],
    lvls: (50, 52),
    rows: &[
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&22&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&::&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&::&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&::&&&&&&&&&.....&&&&&&&&&&&&&&",
        r#"&&&&&&&&&&&&&&&&&&&&&&k&&&&&&&::&&....""""""""""&&&&&&&&&&&&"#,
        r#"&&&&&&&&&&&&&&&&&&&&&&j&&...&&::.......""""""""""&&&&&&&&&&&"#,
        r#"&&&&&&&&&&&&&.................::........."""""""""&&&&&&&&&&"#,
        r#"&&&&&&&&&&&&"""""""..........l::....T......."""......&&&&&&&"#,
        r#"&&&&&&&&&&&"""""""........T...::.......................&&&&&"#,
        r#"&&&&&&&&&"""""""".............::...B....,..........T....&&&&"#,
        r#"&&&&&&&&..""..............Q...::......l................&&&&&"#,
        "&&&&&&&&......................::::::::::::::::.........&&&&&",
        "&&&&&&&&......................::::::::::::::::........&&&&&&",
        "&&&&&&&&.b................,.......&##&&&&&&&::..######&&&&&&",
        "&&&&&&&&.........................#######&###::&&####&&&&&&&&",
        "&&&&&&#&&.T...........#####&&&&&&###########::##....,.&&&&&&",
        "&&&&&#####..........######&&&&&.......######::.l......&&&&&&",
        r#"&&&&&#####..........#######&&..........&##..::.....""""&&&&&"#,
        r#"&&&&...###........T.&&&&&...""""""......&&..::...."""""&&&&&"#,
        r#"&&&.......................""""""""""".......::....""""""&&&&"#,
        r#"&&&...................,.....""""""""".......::...."""""".&&&"#,
        r#"&&..................................T.......::...""""""".T&&"#,
        r#"&&...T.....................................l::..""""""""..&&"#,
        r#"&&...........Y..............................::..."""""""..&&"#,
        "&&&.........................................:::::::::::::::3",
        "&&&&...............................&&.......:::::::::::::::3",
        "&&&&&&gggggggggggggg&&&&&&&&&&&&#######.....::S.....####&&&&",
        "&&&&&&&&agggggggggg&&&&&&##############.....::......#####&&&",
        "&&&&&&.ggggggggggggg...############&&&......::.c....&####&&&",
        r#"&&&&&..............."""".########.&&.......l::......####&&&&"#,
        r#"&&&&&....,.Y........"""""""""...............::.......###&&&&"#,
        r#"&&&&&................"""""""".......l.......::....Y....&&&&&"#,
        r#"&&&&&&.T................."""......::::::::::::.........&&&&&"#,
        r#"&&&&&&.""""........,..............::::::::::::.......T..&&&&"#,
        r#"&&&&&&&."""""",....##.............::...,.e.....""........&&&"#,
        r#"&&&&&&&&.."""......###.p..........::........."""""""......&&"#,
        r#"&&&&&&&&...........###.......l....::........."""""""""...&&&"#,
        r#"&&&&&&........::::::::::::::::::::::...&&..""""""""""...&&&&"#,
        r#"&&&&&.........::::::::................&&&&&""""""""""".&&&&&"#,
        r#"&&&&&.........::..l.................&&&&&&&&"""""""..&&&&&&&"#,
        "&&&&&&...T....::....A...............&&&&&&&&&......&&&&&&&&&",
        "&&&&&&&......l::....................&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&......::&&&&&&...............&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&::&&&&&&...............&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&::&&&&&&&&&&&&&&&&&&&..&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&11&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
    ],
    entities: &[
        ('1', ':', Warp(BLOOMS, '2', DOWN)),
        ('2', ':', Warp(NOONING, '1', UP)),
        ('3', ':', Warp(RIVERBED, '1', RIGHT)),
        ('g', '.', Thing(&GRIDDLE)),
        ('l', '.', Thing(&WAY_POST)),
        ('Y', '.', Thing(&AWNING)),
        ('b', '.', Thing(&NIGHT_BUD)),
        ('S', '.', Sign(
            "THE LONG SANDS\nNorth, past the lake that isn't there: Nooning. East: the Dry Reach.\nBy day, mind the Griddle. By night, mind everything else.",
        )),
        ('A', '.', Keeper(DUNSTAN, UP)),
        ('B', '.', Keeper(KETURAH, DOWN)),
        ('Q', '.', Asker(16, look::KEEPER, RIGHT)),
        ('c', '.', If(BY_DAY, '.', &Npc(WATER_SELLER_LOOK, LEFT, WATER_SELLER))),
        ('e', '.', If(BY_DARK, '.', &Npc(look::INDIGO, UP, STAR_COUNTER))),
        ('p', '.', Npc(look::MOSS, DOWN, DIGGER_OUT)),
        ('a', '&', Nook(nooks::HOLLOW, Find(&[Prize::Charm(SWIFT_BELL), Prize::Item(BRIGHT, 6)]))),
        ('j', '.', Nook(nooks::ROCKFALL, Snag(CRUMBLE))),
        ('k', '.', Nook(nooks::ROCKFALL_BOX, Find(&[Prize::Item(CRAGHEART, 1), Prize::Item(BRIGHT, 6)]))),
    ],
    ..DESERT
};

/// The bed of a river that has gone, with boats still in it. The last of the water is in the south-east.
const RIVERBED_MAP: Map = Map {
    name: "The Dry Reach",
    roof: 0xc87a50,
    wild: &[(312, 13), (314, 11), (307, 9), (315, 9), (311, 8), (309, 6)],
    lvls: (51, 53),
    rows: &[
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&##################",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&##################",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&#&&&&.ssss##########&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&####.###sss##########&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&#########ss##########&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&.########sssss&###&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&.....sssssssss&&&&&&&&&",
        r#"&&&&&&&&&&&""""""...........&&&&&&&&&&&.....ssssssss.&&&&&&&&&"#,
        r#"&&&&&&&k&""""""""""...........&&&&&&&&&..ssssssssss...&&&&&&&&"#,
        r#"&&....&j&"""""""""..,.........&&&&&&&&&.sssssssssss"T.&&&&&&&&"#,
        r#"&........................sssssssssssssssssssssssss"""...&&&&&&"#,
        r#"2:::::::::::::::::......sssssssssssssssssBvvssssss"""""".&&&&&"#,
        r#"2:::::::::::::::::.....sBvvssssssssssssssssssss"""""""""".&&&&"#,
        r#"&&&.T...........::....sssssssssssssssssssssss.."""""""""".&&&&"#,
        r#"&&&&............::...ssssssssssssssssssssss......"""""""".&&&&"#,
        "&&&&....,.......::..ssssssssssssssssssssssss.............&&&&&",
        "&&#####.##......::::::::::::::##.sssssssssss...........T.&&&&&",
        "&#########......::::::::::::::####...sssssss............&&&&&&",
        "&&&&&#####.......sssssssss..:#####...ssssssss...T......&&#&&&&",
        "&&&&&&...........ssssssss...:#####....sssssss..........####&&&",
        r#"&&&&&&..".....,.sssssssss...:##H##.....sssssss.,.Y...&#####&&&"#,
        r#"&&&&&.."""".....ssssssss....:..:.....Y..sssssss......&#####&&&"#,
        r#"&&&&&.."""""....ssssssss..,.:d.:..C.....sssssss......&#######&"#,
        r#"&&&&&."""""""...ssssssss....:..:........sssssss......&#######&"#,
        r#"&&&&&."""""""....sssssss....::::::::::::::::::::::...&&#&####&"#,
        r#"&&&&&..."""""....sssssss....::::::::::::::::::::::...&&&&####&"#,
        r#"&&&&&............ssssssss...::""""""..ssssssss..::...&&&&&##&&"#,
        r#"&&&&&&...........ssssssss"""::"""""...sssssses..::......&&&&&&"#,
        r#"&&&&&&&...........ssFvvssss"::"""""...sssssss...::.....""&&&&&"#,
        r#"&&&&&&&&....T.....ssssssssss::.......sssssss..nn::....""""&&&&"#,
        r#"&&&&&&&&..........ssssssmsss::s.....ssssssssnnnnn.~~~~""""&&&&"#,
        r#"&&&&&&&"""""......::::::::::::sss..sssssssssnnnn.~~~~~~~""&&&&"#,
        r#"&&&&&.""""""Y.....::::::::::::sssssssssssss....~~~~~~~~~~~.&&&"#,
        r#"&&&.."""""""......::..sssssssssssssssssssss...~~~~~t~~~~~~.&&&"#,
        r#"&....""""""......S::....ssssssssssssssssss....~~~~..~~~~b..&&&"#,
        r#"1:::::::::::::::::::.......sssssssssssss..""""~~~~~~~~..nnn.&&"#,
        r#"1:::::::::::::::::::.........sssssAsss..."""""~~~~~...nnnn..&&"#,
        r#"&.............................sssssssss...""""........nnnn..&&"#,
        r#"&&.............................ssssBvvss...".....,.......T..&&"#,
        "&&..................&&&.........sssssssss...................&&",
        "&&................&&&&&&.........sssssssss....#####.........&&",
        "&&...............&&&&&&&&&&###&...ssssssss....########.....&&&",
        "&&...............&&&&&############&ssssss############&...&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&############&&sssss###########&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&##&&####################&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&&&####################&&&&&&&&&&&&&&",
    ],
    entities: &[
        ('1', ':', Warp(SANDS, '3', LEFT)),
        ('2', ':', Warp(NOONING, '2', LEFT)),
        ('H', 'V', Warp(EVERNOON, '1', UP)),
        ('F', 's', Thing(&FERRY)),
        ('B', 's', Thing(&STRANDED_BOAT)),
        ('v', 's', Thing(&BOAT_SIDE)),
        ('Y', '.', Thing(&AWNING)),
        ('b', '.', Thing(&NIGHT_BUD)),
        ('S', '.', Sign(
            "THE DRY RIVERBED\nPlease do not dive.\nWest: the Long Sands. North-west: Nooning. The ferry is running late.",
        )),
        ('A', 's', Keeper(PELL, LEFT)),
        ('C', '.', Keeper(EBB, LEFT)),
        ('m', 's', Npc(look::SAILOR, UP, FERRYMAN)),
        ('d', '.', Npc(super::people::CHILD_LOOK, RIGHT, ROOF_CHILD)),
        ('e', 's', If(BY_DARK, 's', &Npc(look::ROSE, DOWN, DEW_GATHERER))),
        ('t', '.', Nook(nooks::LAST_POOL, Find(&[Prize::Item(BRIGHT, 8), Prize::Item(DEW, 5)]))),
        ('j', '.', Nook(nooks::THORNS, Snag(PRUNE))),
        ('k', '.', Nook(nooks::THORNS_BOX, Find(&[Prize::Charm(CLOVER), Prize::Item(LANTERN, 6), Prize::Item(HONEY, 4)]))),
    ],
    ..DESERT
};

static WAY_POST: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::way_post,
    act: |g, _| {
        g.say(if g.flags[SANDS_LIT] {
            "A lamp post, dug out of the sand and lit. It's older than anybody here. Somebody has given it a coat of paint, and somebody else has hung a hat on it."
        } else {
            "A brass post with a number on it. It goes *ting* when you touch it. Next to it the top of an old lamp is looking out of the sand, like \
            somebody in a bath."
        })
    },
};
static FERRY: maps::Thing = maps::Thing { solid: true, draw: desert_art::ferry, act: |g, _| g.say(FERRY_WORDS) };
static STRANDED_BOAT: maps::Thing =
    maps::Thing { solid: true, draw: desert_art::stranded_boat, act: |g, _| g.say(BOAT_WORDS) };
static BOAT_SIDE: maps::Thing = maps::Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, (x, y)| {
        // Whichever boat this is the side of.
        let m = g.this_map();
        let bow = (1..3).map(|left| m.raw(x - left, y)).find(|mark| "FB".contains(*mark));
        g.say(if bow == Some('F') { FERRY_WORDS } else { BOAT_WORDS });
    },
};

const FERRY_WORDS: &str = "A ferry, freshly painted, tied up to nothing with a very good knot. A card in the window says: BACK IN FIVE MINUTES. The sun has \
    nearly bleached it white.";
const BOAT_WORDS: &str = "A boat, lying over on one side with its feet up. A lizard looks out of the hole in it. It has put up a small curtain.";
