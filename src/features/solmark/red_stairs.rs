//! The Red Stairs, where the desert goes up into the hills, and where it ends for now.
//!
//! The road goes to and fro up cut steps to the Halfway House (`halfway.rs`). The old steps go straight up, and freeze as
//! soon as the sun is off them (`hours.rs`). At the top is a station. The railway to the canyon hasn't been laid yet, and the
//! tunnel is boarded up: whoever builds step 5 of docs/SECOND_LAND.md takes down the boards (`TUNNEL_BOARDS`).
use super::{desert_art, desert_people::*, hours::*, places::DESERT, river::keeper};
use crate::data::{look, Prize, BALM, BRIGHT, GALEHEART, LANTERN, OAK_BUTTON};
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{desert::*, nooks::desert as nooks};
use crate::story::{Duel, Pair};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[STAIRS_MAP],
    duels: &[
        keeper(COLM, ECHO_TESTER, (50, 90)),
        Duel { pair: Pair::Two, ..keeper(PLATELAYERS, BOLT_AND_NUTT, (45, 88)) },
        keeper(MURK, DOUTER_MURK, (50, 88)),
    ],
    ..Feature::PLAIN
};

const STAIRS_MAP: Map = Map {
    name: "The Red Stairs",
    roof: 0x4a7fc0,
    wild: &[(304, 12), (310, 12), (311, 9), (312, 8), (308, 8), (314, 6)],
    lvls: (52, 54),
    rows: &[
        "##########################################################",
        "##########################################################",
        "#############################################..###########",
        "############################RRRRRRR########.......########",
        "######................######RRRRRRR########........#######",
        "######...............T......RRRRRRR...#####k.o...n.#######",
        r#"#######..""""...............WwWwWwW........,...c...zz#####"#,
        r#"#######.""""""..............WWW2WWW....................###"#,
        r#"#######"""""..........:::::::::::::::::::::::::::::::..###"#,
        "#######......,........:::::::::::::::::::::::::::::::..###",
        "########...........Y..............B.....::.Q.........#####",
        "##########.........#####################==###......#######",
        "###############ii#######################==################",
        "###############ii#######################==################",
        "###########...........##################==#####...########",
        "##########..............######........##==####.....#######",
        r#"#########"...............####...........::.##..........###"#,
        r#"####..""""""........,....####......"""""::....T.........##"#,
        r#"###..."""""""...........#####MN...""""""::"......."""y..##"#,
        r#"##....."""""""......::::====::::::::::::::.....""""","..##"#,
        r#"###.................:::=======::::::::::::...##.""""....##"#,
        "####...............e::########..............####.......###",
        "#####....ii..#######==########.............###############",
        "#########ii#########==#########.........##################",
        "#########ii#########==###########....#####################",
        "####....#ii#########==######################.......#######",
        "####........########==........#############.........######",
        "###...........######::...........T...#####...........#####",
        "####........T...###.::..,.............###.............####",
        r#"####.............#..::."A.............##..........T....###"#,
        r#"###..b...........#..::""""".........###......""""""....###"#,
        r#"####....Y...x....##.:::::::::::::::===::::::::""""""..####"#,
        r#"#####........#######:::::::::::::::===::::::::.""""".#####"#,
        r#"####################..............###.......::.Y"...######"#,
        "#####################.T........####.........::.....#######",
        "#######################.....####.........###==############",
        "############################################==############",
        "################...........................#==############",
        "######...........Y..........................:=############",
        r#"#####....""...........................T.....::..##########"#,
        r#"#####..."""".....,....................""""..::...#########"#,
        r#"####..""""""::::::::::::::::::::::::::::::::::...#########"#,
        r#"####..""""""::::::::::::::::::::::::::::::::::....########"#,
        r#"###.........::.S....................""""""""".....########"#,
        "####........::....#########......................#########",
        "######......::...#########################################",
        "############::############################################",
        "############11############################################",
    ],
    entities: &[
        ('1', ':', Warp(NOONING, '3', DOWN)),
        ('2', 'D', Warp(HALFWAY, '0', UP)),
        ('i', '=', Thing(&FROST)),
        ('Y', '.', Thing(&AWNING)),
        ('b', '.', Thing(&NIGHT_BUD)),
        ('S', '.', Sign(
            "THE RED STAIRS\nThree hundred steps, and somebody has counted them. The Halfway House is half-way.\nThe old steps, straight up, are for the daytime. After dark they're for looking at.",
        )),
        ('A', '.', Keeper(COLM, LEFT)),
        ('M', '.', Keeper(PLATELAYERS, DOWN)),
        ('N', '.', Actor(NUTT, DOWN, |g, _| g.meet_pair(PLATELAYERS))),
        ('B', '.', Keeper(MURK, UP)),
        ('c', '.', Npc(look::SAILOR, DOWN, STATIONMASTER)),
        ('Q', '.', Asker(18, look::ROSE, UP)),
        ('e', '.', If(BY_DARK, '.', &Npc(look::INDIGO, RIGHT, ICE_CUTTER))),
        ('n', '.', Thing(&STATION_BOARD)),
        ('o', '.', Thing(&BENCH)),
        ('k', '.', Thing(&LOST_SHELF)),
        ('z', '#', Thing(&TUNNEL_BOARDS)),
        ('x', '.', Nook(nooks::COLD_LEDGE, Find(&[Prize::Charm(OAK_BUTTON), Prize::Item(BRIGHT, 7)]))),
        ('y', '.', Nook(nooks::LOOKOUT, Find(&[Prize::Item(GALEHEART, 1), Prize::Item(LANTERN, 6), Prize::Item(BALM, 3)]))),
    ],
    ..DESERT
};

static TUNNEL_BOARDS: maps::Thing = maps::Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, _| {
        g.say(if g.flags[SANDS_LIT] {
            "The tunnel to the canyon, with two boards across it. Far away at the other end a lamp goes up, and down, and up. You hold up yours. It does \
            a little dance."
        } else {
            "The tunnel to the canyon, with two boards across it. NO TRAIN YET, somebody has painted on them, and under that, DO NOT GIVE UP. A cold wind \
            comes out between them. It smells of far away."
        })
    },
};
static STATION_BOARD: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::station_board,
    act: |g, _| {
        g.say(
            "RED STAIRS. Change here for the canyon.\n\
            Next train: SOON. There's a small white square after it, with nothing in it yet.",
        )
    },
};
static BENCH: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::bench,
    act: |g, _| {
        g.offer_a_rest(
            "A station bench, with a blanket on it, and a little brass plate that says: PASSENGERS MAY BE A WHILE.",
        )
    },
};
static LOST_SHELF: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::lost_property,
    act: |g, _| {
        g.say(
            "LOST PROPERTY. One boot. One umbrella, never opened. A tuba.\n\
            Somebody in grey has pinned a list to the bottom shelf. \"Also wanted: one small green night light, handle chipped.\" The rest is in ink as \
            dark as the tunnel. \"It doesn't give much light. That is not a fault.\"",
        )
    },
};
