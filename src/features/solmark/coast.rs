//! Solmark's cold coast: the harbour town of Dimhaven, the Shiver, and the river mouth beyond it.
//!
//! What there is to find out: the Hush never came here. Every lamp in Dimhaven was sold, eleven years ago, to very polite
//! people with brass snuffers who call themselves the Douters. Two of them are upstairs in the old lighthouse, and behind
//! them hangs the bill of sale (`BILL`), made out to somebody called the Nightwright. The lock on the river only opens
//! at lamplighting, so nobody goes on upriver until the coast has its light back (`COAST_LIT`). `light.rs` tells how it gets it.
use super::{art, light, people::*, places::*, voyage::READY};
use crate::data::{look, Prize, BALM, BRIGHT, FOCUS_KNOT, HONEY, LANTERN, RILLHEART, WHETSTONE};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::features::Feature;
use crate::flags::{nooks::solmark as nooks, solmark::*};
use crate::game::Game;
use crate::story::{Duel, Pair};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[TOWN, SHIVER_MAP, LOCK_MAP, HEARTH_MAP, HOMES_MAP, CUPBOARD_MAP, LARDER_MAP],
    duels: &[
        keeper(MERRIN, WINKLE_MERRIN, (60, 90)),
        keeper(ULF, COMBER_ULF, (60, 90)),
        keeper(GANT, LIGHTERMAN_GANT, (55, 90)),
        keeper(CLOVE, THATCHER_CLOVE, (55, 90)),
        keeper(MARROW, DOUTER_MARROW, (55, 88)),
        keeper(SNUFF, DOUTER_SNUFF, (55, 88)),
        keeper(DAMP, DOUTER_DAMP, (50, 88)),
        Duel {
            pair: Pair::Two,
            tune: Some(Tune::Warden),
            then: Some(nobody_in_the_way),
            ..keeper(PAIR, PINCH_AND_SMOTHER, (45, 85))
        },
    ],
    wild: super::wild,
    beckons: |g, x, y| match g.this_map().raw(x, y) {
        'R' => g.map == DIMHOMES && !g.flags[BILL],
        '6' => g.map == DIMHOMES && g.flags[BILL] && !g.flags[light::ALL_OPEN],
        'O' => g.map == CUPBOARD && g.flags[PAIR] && !g.flags[BILL],
        _ => false,
    },
    stand: art::landmarks,
    ..Feature::PLAIN
};

/// Until the lamps burn again.
const UNLIT: When = When::before(&[COAST_LIT]);

const fn keeper(flag: usize, who: crate::data::Keeper, target: (u32, u32)) -> Duel {
    Duel { late: true, ..Duel::new(flag, who, target) }
}

const TOWN: Map = Map {
    name: "Dimhaven",
    roof: 0x5a6a80,
    // For what swims round the pier.
    lvls: (40, 44),
    rows: &[
        "TTTTTTTTTTTTTT################################",
        "TTTTTTTTTTTTTT################################",
        "TTTTTTTTTTTTTTTT##############################",
        "TTTTTTTTTTT...............................####",
        "TT.WWWWW....RRRRR...RRRRRRRRR...RRRRR.....####",
        "TT.WWWWW....RRRRR...RRRRRRRRR...RRRRR......TTT",
        "TT.WWWWW...,RRRRR...RRRRRRRRR...RRRRR......TTT",
        "TT.WWWWW....WwWwW...WwWwWwWwW...WwWwW.......TT",
        "TTfWW8WWff..WW3WW...WwWW2WWwW...WW4WW.......TT",
        "TT...:....L...:.........:.....L...:.........TT",
        "TT..::::::::::::::::::::::::::::::::::::::..TT",
        "TT..::::::::::::::::::::::::::::::::::::::..TT",
        "TT...........::..,......:.......,.::..N.....TT",
        "TTT.......C..::.,L......:...E..L..::......a.TT",
        "TT.,.RRRRR...::..::::d::::::::::..::.RRRRR..TT",
        "TT.T.RRRRR.,.::..:::::::::::::::,.::.RRRRR..TT",
        "TT...RRRRR...::..:::::::P:::::::..::.RRRRR..TT",
        "TT...WwWwW...:::::::::::::::::::::::.WwWwW..TT",
        "TTTT.WW5WW...::..::A:::::z::::::.O::.WW6WW..TT",
        "TT.....:..,..::,.::::::::::::B::..::...:....TT",
        "TT.T...:.....::..::::::::::i::::..::...:....TT",
        "TT...,.:...L.::..L......:......L..::...:..L.TT",
        "TT.:::::::::::::J::::::::::::::::::::::::::::9",
        "TT.::::::::::::::::::::::::::::::::::::::::::9",
        "ssssssssssss::::sskskss:::SsssKss::::sksssssss",
        "~~sssssssbss::::sssssss:::sssssss::::sssssssss",
        "~~~~~~===================================~~~~~",
        "~~~~~~===================================~~~*~",
        "~~*~~~~~~~===~~~~~~~~~~~===~~~~~~~~~===~~~~~~~",
        "~~~~~~~~~~=F=~~~~~~~~~~~===~~~~*~~~~=H=~~~~*~~",
        "~~~~~~~~~~==Q~~~*~~~~~~~===~~~~~~~~~===~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~M==~~~~~~~~~~~~~~~~~~~",
        "~~~~*~~~~~~~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~*~~~~~~~~~~q~~~~~~~~~~~~~~~*~~~~",
        "~~~~~~~~~~~~~~~~~~~*~~~~~g~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~*~~~~~~~~~~~~~~~~~~~~~~~~*~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    ],
    entities: &[
        ('g', '=', If(READY, '=', &Warp(CANDLE, '2', DOWN))),
        ('q', '=', Thing(&PLANK)),
        ('M', '=', Actor(MATE, RIGHT, |g, _| g.meet_mate())),
        ('9', ':', Warp(SHIVER, '1', RIGHT)),
        ('2', 'D', Warp(HDIM, '1', UP)),
        ('3', 'D', Warp(DIMHOMES, '1', UP)),
        ('4', 'D', Warp(DIMHOMES, '2', UP)),
        ('5', 'D', Warp(DIMHOMES, '3', UP)),
        ('6', 'D', Warp(DIMHOMES, '4', UP)),
        ('8', 'D', Warp(CUPBOARD, '1', UP)),
        ('L', '.', Thing(&BARE_POST)),
        ('P', ':', Thing(&PLINTH)),
        ('k', 's', Thing(&RACK)),
        ('S', 's', Sign(
            "DIMHAVEN\nNorth, the hearth. North-west, the Tall Cupboard. East, the Shiver.\nVisitors are asked to bring their own \
            evening.",
        )),
        ('A', ':', Npc(look::ROSE, RIGHT, SWEEPER)),
        ('B', ':', Npc(look::MOSS, LEFT, STALLKEEPER)),
        ('C', '.', Npc(look::ELDER, DOWN, GARDENER)),
        ('E', '.', Npc(look::INDIGO, DOWN, POST_COUNTER)),
        ('N', '.', Npc(look::MINER, DOWN, KNOCKER_UP)),
        ('O', '.', Npc(CHILD_LOOK, LEFT, CHILD)),
        ('F', '=', Npc(look::SAILOR, DOWN, ANGLER)),
        ('Q', '=', Asker(10, look::ROSE, UP)),
        ('z', ':', If(When::after(&[COAST_LIT]), ':', &Npc(look::ELDER, UP, WARDEN_AT_WORK))),
        ('H', '=', Npc(look::SAILOR, UP, HARBOUR_HAND)),
        ('J', ':', Npc(look::KEEPER, DOWN, NEIGHBOUR)),
        ('K', 's', Npc(look::MOSS, DOWN, FISH_DRIER)),
        ('i', ':', Actor(KITTEN_KEEPER, LEFT, |g, _| g.say(g.latest(KIN_WATCHER)))),
        ('a', '.', Nook(nooks::YARD, Find(&[Prize::Item(BALM, 3)]))),
        ('b', 's', Nook(nooks::BEACH, Find(&[Prize::Item(LANTERN, 6)]))),
        ('d', ':', Nook(nooks::PLINTH, Find(&[Prize::Charm(FOCUS_KNOT)]))),
    ],
    ..COAST
};

const SHIVER_MAP: Map = Map {
    name: "The Shiver",
    wild: &[(266, 14), (273, 12), (271, 10), (275, 6), (277, 5), (205, 4), (210, 5)],
    lvls: (40, 44),
    rows: &[
        "##############################################..22..##########",
        "###############################j...###########..::..##########",
        "###############################....###########..::..##########",
        "#################################e############..::..##########",
        "TT,.....####################......,.....######..::..##########",
        r#"TT..T...#######V#####........."""""""...######..::..........TT"#,
        r#"T..T..........,::........T..."""""""""T.........::....."T....T"#,
        r#"T......"""""TT.::"""""""T.T.""""""""""".T...T..:::.."""""""T.T"#,
        r#"T.T...""""""".T::""""""""....""""""""".T.."""T.::.."T"""""""TT"#,
        r#"T.,..."""""""..::""""""""....."""""""....""""".::..T"""""""".T"#,
        r#"T......"""""...::"""""""...........T.....""""".::..""""""""".T"#,
        r#"1:::::::::.....::...........:::::........."""..::..."""""""T.T"#,
        r#"1::::::::::::::::....:::::::::::::::..........S::......".....T"#,
        r#"T........::::::::::B:::::::::...::::::::.....::::."""""..T..TT"#,
        r#"TT.....T........::::::..sss""""....::::::::::::::"""ssss...a.."#,
        r#"T.......T....""".,....ssssss""""...,..,:::::::...."sssssssb..."#,
        r#"ss.......sss""""""...sssmssss"""......ssA.........ssssCsrsssss"#,
        r#"ssss...nnsEss""",...ssssssssss......wsssss.......sssssssssssss"#,
        "sssmnnnnnnssss.,..ssssss~~~sssss...nnnnnnsss...sssss~~~~ssssss",
        "ssssnnnnnsssssssssssss~~~~~~ssssssnnnnnnnsssssnnnss~~~~~~~~sss",
        "~~sssssss~~~sssssssss~~~~~~~~sssssssss~~~ssssnnnnn~~~~~~~~~~~~",
        "~~~~sss~~~~~~sssssss~~~~~~~~~~ssssss~~~~~~ssssnnn~~~~*~~~~~~~~",
        "~~~~~~~~~~~~~~ssss~~~~*~~~~i~~~~sss~~~~~~~~~sss~~~~~~~~i~~~~~~",
        "~~~~~~~~~~*~~~~~~~~~~~~~~~~~~~~~~~~~~~~*~~~~~~~~~~~~~~~~~~~~~~",
        "~*~~~~~~i~~~~~~~~~~~*~~~~~~sssss~~~~~~~~~~~~~~*~~~~~~~~~~*~~~~",
        "~~~~~*~~~~~~~~~~~~~~~~~~~~s..p..s~~~~~~~~~*~~~~~~~i~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~*~~~~~~~~ss...ss~~~*~~~i~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~i~~~~*~~sssss~~~~~~~~~~~~~~~~*~~~~~~~~~~~*~",
        "~~~~~~~~~~~~~*~~~~~~~~~~~~~~~~~~~*~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    ],
    entities: &[
        ('1', ':', Warp(DIMHAVEN, '9', LEFT)),
        ('2', ':', Warp(LOCKMOUTH, '1', UP)),
        ('V', 'V', Warp(LARDER, '1', UP)),
        ('S', '.', Sign(
            "West, Dimhaven. North, the lock, and the river road.\nThe cave is the town's larder. Kindly shut the fish.",
        )),
        ('A', 's', Keeper(MERRIN, UP)),
        ('C', 's', Keeper(ULF, LEFT)),
        ('B', ':', Npc(look::INDIGO, UP, PAINTER)),
        ('E', 's', Npc(CHILD_LOOK, DOWN, BUILDER)),
        ('a', '.', Npc(look::ELDER, DOWN, WATCHER)),
        ('m', 's', Thing(&RACK)),
        ('r', 's', Thing(&RIBS)),
        ('i', '~', Thing(&ICE)),
        ('w', 's', Nook(nooks::FLOE, Find(&[Prize::Item(BRIGHT, 4)]))),
        ('b', 's', Nook(nooks::WRECK, Find(&[Prize::Charm(WHETSTONE)]))),
        ('p', '.', Nook(nooks::ISLET, Find(&[Prize::Item(RILLHEART, 1)]))),
        ('e', ':', Nook(nooks::CLIFF_ROCK, Snag(CRUMBLE))),
        ('j', '.', Nook(nooks::CLIFF_BOX, Find(&[Prize::Item(BRIGHT, 5), Prize::Item(HONEY, 4)]))),
    ],
    ..COAST
};

const LOCK_MAP: Map = Map {
    name: "Lockmouth",
    wild: &[(271, 14), (275, 10), (266, 10), (277, 6), (41, 4), (72, 4)],
    lvls: (42, 46),
    rows: &[
        "TTTTTTTTTTTTTTTTTT~~~~~TT22TTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTT~~~~~TT::TTTTTTTTTTTTTTT",
        "TT.T...T..T.......~~~~~TT::...T..T.TTTTTTT",
        "TTT.T..T.....TTTT.~~~~~TT::...T.T.TT..TTTT",
        "TTTTTTTTTTTTTTTTTTHHHHHTTGGTTTTTTTTTTTTTTT",
        "TT....T...........~~~~~..::.K.........TTTT",
        r#"TT.v..T""""..T....~~N~~..::.........T.TTTT"#,
        r#"TT....h.""""......~~~~~..::..T"""""...TTTT"#,
        r#"TT....T"""""".....~~~~~..::S."""""""..TTTT"#,
        r#"TTTTTTT"""""...::========::.""""""""c.TTTT"#,
        r#"TT...."""""....:..~~~~~,.::,."""""""..TTTT"#,
        r#"TT.T.,.......T.:..~~~~~..::..."""""...TTTT"#,
        r#"TT..T......"...:..~~~~~..::..........TTTTT"#,
        r#"TT......."""""B:..~~~~~..::..T........TTTT"#,
        r#"TT......""""""":,.~~~~~..::A........T.TTTT"#,
        r#"TT...,...""""".:..~~~~~,.::....."""..,TTTT"#,
        r#"TT...".....",..:..~~~~~..::...""""""".TTTT"#,
        r#"TT."""""T......:~~~~~~~s.::...""""""".TTTT"#,
        r#"TT,"""""..T...s:~~~~~~s..::...""""""".TTTT"#,
        r#"TT."""""....sss:~~~~~s...::.T..."""...TTTT"#,
        r#"TT..."....::::::~~~ss....::..T......,.TTTT"#,
        "TT.T....ss~~~~~~~ss......::........T..TTTT",
        "TTssssss~~~~~~~ss........::.........T.TTTT",
        r#"~~~~~~~~~~~~~ss..."""""..:::::::......TTTT"#,
        r#"~~~~~~~~~~~ss....""""""".:::::::.C....TTTT"#,
        r#"~~~~~~~~~ss...T..."""""...,...::...T..TTTT"#,
        "~~~~~~~~s...,...T.............::..T.,.TTTT",
        "~~~~~~~s...........T....T..T..::......TTTT",
        "~~~~~~TTTTTTTTTTTTTTTTTTTTTTTT::TTTTTTTTTT",
        "~~~~~TTTTTTTTTTTTTTTTTTTTTTTTT11TTTTTTTTTT",
    ],
    entities: &[
        ('1', ':', Warp(SHIVER, '2', DOWN)),
        ('2', ':', Warp(SEDGEWAYS, '1', UP)),
        ('G', ':', If(UNLIT, ':', &Thing(&TOWPATH_GATE))),
        ('H', '~', If(UNLIT, '~', &Thing(&LOCK_GATE))),
        ('K', '.', Npc(LOCK_KEEPER_LOOK, LEFT, LOCK_KEEPER)),
        ('N', '~', Thing(&NARROWBOAT)),
        ('S', '.', Sign(
            "THE FIRST LOCK\nOpens at lamplighting. Shuts at lamplighting.\nRiver country this way: reeds, eels, and Tuesdays.",
        )),
        ('A', '.', Keeper(GANT, LEFT)),
        ('B', '.', Keeper(CLOVE, RIGHT)),
        ('C', '.', If(UNLIT, '.', &Npc(look::ROSE, LEFT, TRAVELLER))),
        ('c', '.', Nook(nooks::BANK, Find(&[Prize::Item(LANTERN, 6)]))),
        ('h', '.', Nook(nooks::HEDGE, Snag(PRUNE))),
        ('v', '.', Nook(nooks::HEDGE_BOX, Find(&[Prize::Charm(4), Prize::Item(BRIGHT, 3)]))),
    ],
    ..COAST
};

/// Tine and the Reeve go down to the Pilot once the way to it is open.
const AT_HOME: When = When::before(&[light::ALL_OPEN]);

const HEARTH_MAP: Map = Map {
    name: "Dimhaven Hearth",
    rows: &[
        "||||||||||||||||||||||",
        "|kkp__kk__hh__kk__pkk|",
        "|__________2_______3_|",
        "|cc______________cccc|",
        "|_____rrrrrrrrrr_____|",
        "|_tt__rrrrrrrrrr__tt_|",
        "|_tt4_rrrrrrrrrr_5tt_|",
        "|_____rrrrrrrrrr_____|",
        "|p__6_____________7_p|",
        "||||||||||1|||||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(DIMHAVEN, '2', DOWN)),
        ('2', '_', Host(look::KEEPER)),
        ('3', '_', Shop(look::SAILOR)),
        ('4', '_', Npc(look::MINER, LEFT, HEARTH_GUEST)),
        ('5', '_', Npc(look::ROSE, RIGHT, HEARTH_COOK)),
        ('6', '_', Npc(look::ELDER, RIGHT, FIRE_WATCHER)),
        ('7', '_', Npc(look::MOSS, LEFT, STORYTELLER)),
    ],
    ..ROOM
};

/// Four houses: the counting house, where the light was sold; the lamplighter's; the candle maker's; and a family's.
const HOMES_MAP: Map = Map {
    name: "Dimhaven Houses",
    rows: &[
        "||||||||||||||||||||||||||||||||||||||||||||",
        "|kkkk__kkk||p_hh__bb_||kk_hh__bb||bb_hh__kk|",
        "|_________||______bb_||______bb_||bb_______|",
        "|__Rr_____||_6_______||_8_______||______0__|",
        "|_tttt____||__tt____H||___tt__9_||__tt_____|",
        "|_tttt__5_||__tt__7__||___tt____||__tt__q__|",
        "|p________||p_______p||_________||p________|",
        "|||||1||||||||||2||||||||||3||||||||||4|||||",
    ],
    entities: &[
        ('1', 'x', Warp(DIMHAVEN, '3', DOWN)),
        ('2', 'x', Warp(DIMHAVEN, '4', DOWN)),
        ('3', 'x', Warp(DIMHAVEN, '5', DOWN)),
        ('4', 'x', Warp(DIMHAVEN, '6', DOWN)),
        ('R', '_', If(AT_HOME, '_', &Actor(REEVE, DOWN, |g, _| g.meet_reeve()))),
        ('r', '_', If(When::after(&[COAST_LIT]), '_', &Npc(REEVE, DOWN, REEVE_AFTER))),
        ('5', '_', Npc(look::INDIGO, LEFT, CLERK)),
        ('6', '_', If(AT_HOME, '_', &Actor(look::ELDER, DOWN, |g, _| g.meet_tine()))),
        ('H', '_', If(When::after(&[BILL]), '_', &Warp(LAMPWALK, '0', UP))),
        ('7', '_', Npc(look::ROSE, LEFT, LAMPLIGHTERS_WIFE)),
        ('8', '_', Npc(look::KEEPER, DOWN, CANDLE_MAKER)),
        ('9', '_', Npc(CHILD_LOOK, LEFT, CANDLE_MAKERS_BOY)),
        ('0', '_', Npc(look::MOSS, LEFT, MOTHER)),
        ('q', '_', Npc(CHILD_LOOK, UP, AFRAID_OF_THE_LIGHT)),
    ],
    ..ROOM
};

const CUPBOARD_MAP: Map = Map {
    name: "The Tall Cupboard",
    biome: Biome::Tower,
    lit_by: COAST_LIT,
    tune: Tune::Vault,
    rows: &[
        "%%%%%%%%%%%%%%%%%",
        "%%_____________%%",
        "%%____O__Q_____%%",
        "%%_____________%%",
        "%%_____P_p_____%%",
        "%%_____________%%",
        "%%_j_________j_%%",
        "%%%__%%%%%%%%%%%%",
        "%%_____________%%",
        "%%_jjjj__jj__j_%%",
        "%%_____________%%",
        "%%____j__B__j__%%",
        "%%_____________%%",
        "%%%%%%%%%%%%__%%%",
        "%%_____________%%",
        "%%_jjj___jj____%%",
        "%%_____________%%",
        "%%___j_A___jjj_%%",
        "%%_____________%%",
        "%%%__%%%%%%%%%%%%",
        "%%_____________%%",
        "%%___jj__jjjj_c%%",
        "%%_____________%%",
        "%%_jj____N_____%%",
        "%%___________S_%%",
        "%%%%%%%%1%%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'x', Warp(DIMHAVEN, '8', DOWN)),
        (
            'S',
            '_',
            Sign("THE TALL CUPBOARD\nPickles, one flight up. Jam, two. Nobody remembers what the top is for."),
        ),
        ('N', '_', Npc(look::ROSE, LEFT, PICKLER)),
        ('j', '_', Thing(&JARS)),
        ('A', '_', Keeper(SNUFF, LEFT)),
        ('B', '_', Keeper(DAMP, RIGHT)),
        ('P', '_', Keeper(PAIR, DOWN)),
        ('p', '_', Actor(DOUTER, DOWN, |g, _| g.meet_pair(PAIR))),
        ('O', '_', Thing(&BILL_OF_SALE)),
        ('Q', '_', Thing(&EMPTY_BRACKET)),
        ('c', '_', Nook(nooks::SHELF, Find(&[Prize::Item(HONEY, 6)]))),
    ],
    ..ROOM
};

const LARDER_MAP: Map = Map {
    name: "The Cold Larder",
    biome: Biome::Cave,
    tune: Tune::Grotto,
    dark: true,
    wild: &[(269, 14), (273, 10), (277, 8), (151, 6), (278, 4)],
    lvls: (43, 46),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%oooo%%%%%%%%%%",
        "%%%%%%ooooo%%%ooooooo%%%%%%%%%",
        "%%%%ooooooooooooooooooo%%%%%%%",
        "%%%oouuuoooooo%%%oouuuoooo%%%%",
        "%%%ouuuuuooo%%%%%%ouuuuoooo%%%",
        "%%%oouuuooo%%%%%%%%uuuoooooo%%",
        "%%%%oooooo%%%%~~~%%%%oooooooo%",
        "%%%%%oooo%%%~~~~~~~%%%oooAcco%",
        "%%%%%%ooooo~~~~~~~~~o%%ooccco%",
        "%%%%%%%ooooo~~~~~~~ooo%%occcb%",
        "%%%%%%%oooooo~~~~~oooo%%%%%%%%",
        "%%%%%%ooooooooooooooooo%%%%%%%",
        "%%%%%ooouuuuoooooouuuuoo%%%%%%",
        "%%%%%oouuuuuuooooouuuuooo%%%%%",
        "%%%%%ooouuuuooSoooouuoooo%%%%%",
        "%%%%%%oooooooooooooooooo%%%%%%",
        "%%%%%%%%%oooooooooooo%%%%%%%%%",
        "%%%%%%%%%%%%%%1%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'o', Warp(SHIVER, 'V', DOWN)),
        (
            'S',
            'o',
            Sign("COD, left. EELS, right. ANYTHING IN CRATES: not ours. Please don't ask it questions."),
        ),
        ('A', 'o', Keeper(MARROW, DOWN)),
        ('c', 'o', Thing(&LAMP_CRATES)),
        ('b', 'o', Nook(nooks::LARDER, Find(&[Prize::Item(BRIGHT, 6)]))),
    ],
    ..ROOM
};

static PLANK: maps::Thing = maps::Thing { solid: false, draw: art::plank, act: |_, _| {} };
static BARE_POST: maps::Thing = maps::Thing {
    solid: true,
    draw: art::bare_post,
    act: |g, _| {
        g.say(if g.flags[COAST_LIT] {
            "A street lamp, burning. The brass plate still says SOLD, WITH THANKS, but somebody has scratched a word in front of it: UN."
        } else {
            "A lamp post without a lamp. There's a neat brass plate where the lantern used to be: SOLD, WITH THANKS."
        })
    },
};
static PLINTH: maps::Thing = maps::Thing {
    solid: true,
    draw: art::plinth,
    act: |g, _| {
        g.say(if g.flags[COAST_LIT] {
            "THE GREAT LANTERN OF DIMHAVEN, LIT EVERY EVENING FOR THREE HUNDRED YEARS. Underneath, new: AND NOT FOR ELEVEN. AND THEN AGAIN."
        } else if g.flags[BILL] {
            "THE GREAT LANTERN OF DIMHAVEN. Under that, in chalk, somebody has started a list of everyone who would like it back. It \
            goes all the way round."
        } else {
            "THE GREAT LANTERN OF DIMHAVEN, says the stone, LIT EVERY EVENING FOR THREE HUNDRED YEARS. There's a flowerpot on it."
        });
    },
};
static RACK: maps::Thing = maps::Thing {
    solid: true,
    draw: art::rack,
    act: |g, _| g.say("Fish, hung out to dry. In this weather it takes about a year."),
};
static RIBS: maps::Thing = maps::Thing {
    solid: true,
    draw: art::ribs,
    act: |g, _| {
        g.say("The ribs of an old ship. On the last plank you can still read the name: the Candle's Sister. She came in at night.")
    },
};
static ICE: maps::Thing = maps::Thing {
    solid: true,
    draw: art::ice,
    act: |g, _| g.say("A slab of ice, going nowhere slowly."),
};
static TOWPATH_GATE: maps::Thing = maps::Thing {
    solid: true,
    draw: art::towpath_gate,
    act: |g, _| {
        g.say(
            "The towpath gate. It's as old as the lock and works off the same wheel, and the wheel only turns at lamplighting.\n\
            The lock-keeper might know when that is.",
        )
    },
};
static LOCK_GATE: maps::Thing = maps::Thing {
    solid: true,
    draw: art::lock_gate,
    act: |g, _| g.say("The lock gates. A whole river is leaning on the other side, and it has been for eleven years."),
};
static NARROWBOAT: maps::Thing = maps::Thing {
    solid: true,
    draw: art::narrowboat,
    act: |g, _| g.say("The lock-keeper's boat. There's a geranium on the roof, and a very small front door."),
};
static JARS: maps::Thing = maps::Thing {
    solid: true,
    draw: art::jars,
    act: |g, _| g.say("Pickled eggs. Pickled eels. Pickled something that was labelled in the dark."),
};
static LAMP_CRATES: maps::Thing = maps::Thing {
    solid: true,
    draw: art::lamp_crates,
    act: |g, _| {
        g.say(if g.flags[COAST_LIT] {
            "Empty crates, and a great deal of straw. Somebody has crossed out TO THE NIGHTWRIGHT and written: GONE HOME."
        } else {
            "Street lanterns, dozens of them, wrapped in straw. They're all cold. Every crate has the same label, in the same neat \
            writing: PAID FOR. TO THE NIGHTWRIGHT, BY RIVER."
        })
    },
};
static BILL_OF_SALE: maps::Thing = maps::Thing { solid: true, draw: art::bill_of_sale, act: |g, _| g.read_the_bill() };
static EMPTY_BRACKET: maps::Thing = maps::Thing {
    solid: true,
    draw: art::empty_bracket,
    act: |g, _| {
        if g.flags[COAST_LIT] {
            return g.say(
                "The Coast Light, burning in its iron arms, and turning. The cobweb has been carefully moved to the window, with its owner.",
            );
        }
        g.say(
            "Iron arms, as wide as you are tall, holding nothing at all. A great lamp stood here. You can still see where people wore the \
            floor away, walking round it.",
        )
    },
};

fn nobody_in_the_way(g: &mut Game) {
    g.say(
        "They step aside, and one of them holds the door. On the wall behind them hangs a frame, with a paper in it.",
    );
}

impl Game {
    fn read_the_bill(&mut self) {
        if !self.flags[PAIR] {
            return self.say(
                "There's a paper in a frame on the wall, but two people with snuffers are standing in front of it.",
            );
        }
        let first = !self.flags[BILL];
        self.flags[BILL] = true;
        self.say(
            "BILL OF SALE. One lighthouse, its light. Three hundred street lamps, their light. Sixty-one bedside candles, theirs. \
            Sold by the town of Dimhaven, of its own free will.\n\
            To be paid for every year, on the first of the month, in good coin. And so it has been.\n\
            Signed for the town: C. Haddow, Reeve. Signed for the buyer, in ink so dark that it's hard to look at: The Nightwright.",
        );
        if first {
            self.synth.sfx(Sfx::Chime);
            self.say("So nobody took the light, and it wasn't the Hush. They sold it. The Reeve in the counting house ought to hear that you know.");
            self.autosave();
        }
    }

    /// Reeve Constance Haddow, who signed.
    fn meet_reeve(&mut self) {
        if self.flags[BILL] {
            return self.say(
                "Reeve Haddow: So you've read it. That's my name on it, and I've nobody else to blame.\n\
                It was a bad winter. The boats were rotten, and there were children to feed. Then came such polite people, with such a \
                lot of money, and all they wanted was something we thought we had too much of.\n\
                The Nightwright has never missed a payment. I've never seen a face. The Douters say there's one great lamp being built, \
                a long way up the river, that will do for everybody.\n\
                I can't undo it by myself. But if the river ever opens, I'd like somebody to go and ask when we may expect it. \
                Somebody who carries their own light.",
            );
        }
        self.say(
            "Reeve Haddow: Constance Haddow, Reeve of Dimhaven. You'll forgive me for staring. I haven't seen one of those for eleven \
            years.\n\
            Is it the Hush, you ask? I don't know what that is, dear. Nothing came and took our lamps. We're not careless people.",
        );
        self.say(if self.flags[PAIR] {
            "Reeve Haddow: You've been up the Tall Cupboard. Then you've walked right past it. Read what's in the frame."
        } else {
            "Reeve Haddow: If you want to know, it's all written down. It hangs at the top of the Tall Cupboard, that way. You'll have to \
            get past the Douters. They're very civil. They won't let you up."
        });
    }
}
