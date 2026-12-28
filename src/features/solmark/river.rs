//! Solmark's river country, on dry land: the Sedgeways, the Drowned Mill, the Water Stair, and a grey barge.
//!
//! The road from the Sedgeways to the Water Stair lies under water, and has done since the locks above it stopped being
//! worked. What goes back and forth instead is a town: see `raft.rs`. At the head of the Stair stands the Sluice House, with
//! the river's Warden in it (`sluices.rs`), and behind that the jungle has grown over the road. It is cut open once the river
//! has its light back (`jungle.rs`).
//!
//! The Douters came up here as soon as the lock was open. Their barge, the Good Evening, lies at the Water Stair, and its
//! log says where the lights went (`LOG`).
use super::{
    people::{CHILD_LOOK, DOUTER},
    places::*,
    raft,
    raft::SLUICE_WHEEL,
    river_art,
    river_people::*,
};
use crate::data::{look, Prize, BRIGHT, CLOVER, DEW, GALEHEART, HONEY, LANTERN, RIBBON, SWIFT_BELL};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::features::Feature;
use crate::flags::{nooks::river as nooks, river::*};
use crate::game::Game;
use crate::story::{Duel, Pair};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[SEDGEWAYS_MAP, MILL_MAP, STAIR_MAP, EVENING_MAP],
    duels: &[
        keeper(FENNIMORE, EELER_FENNIMORE, (55, 90)),
        keeper(ISKRA, KITE_ISKRA, (55, 90)),
        Duel { pair: Pair::Two, ..keeper(OXBOWS, THE_OXBOWS, (45, 88)) },
        keeper(GLOAM, DOUTER_GLOAM, (50, 88)),
        keeper(WEIR, LOCK_HAND_WEIR, (50, 88)),
        keeper(TADGE, BARGE_BOY_TADGE, (50, 88)),
        keeper(DREGS, DOUTER_DREGS, (50, 88)),
        Duel {
            pair: Pair::Two,
            tune: Some(Tune::Warden),
            then: Some(the_book_is_open),
            ..keeper(DIMMERS, WANE_AND_DWINDLE, (45, 85))
        },
    ],
    lines: RIVER_LIT_UP,
    beckons: |g, x, y| g.map == EVENING && g.this_map().raw(x, y) == 'L' && g.flags[DIMMERS] && !g.flags[LOG],
    stand: river_art::landmarks,
    light: river_art::lights,
    ..Feature::PLAIN
};

pub(super) const fn keeper(flag: usize, who: crate::data::Keeper, target: (u32, u32)) -> Duel {
    Duel { late: true, ..Duel::new(flag, who, target) }
}

/// Reeds and water meadows, with the first two of the town's landings: by the road, and on the Holm.
const SEDGEWAYS_MAP: Map = Map {
    name: "The Sedgeways",
    roof: 0x7a6a4a,
    wild: &[(279, 14), (281, 12), (283, 10), (288, 8), (285, 4), (110, 6), (60, 5)],
    lvls: (44, 47),
    rows: &[
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT~~~~~~~~TTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT~~~~*~~~TTTTTTTTTTTTTTTTTT",
        "TT.c..,..T.......T....T.n.n..TTn.s~~~~~~~~n~~~~~~~~n~~~~~~TT",
        "TT...,...b........n.nnssnsssnssssn~~~~~~~~~~~~~~~~ses~~~~~TT",
        "TTTTTTTTTT.....T.n.nnss~~~~~~~~~~~~~~~~~~~~~~~~~~~ssss~~~~TT",
        r#"TT....""""""...n.sns~~~~~~~~~~~~~~~~~~*~~~~~~~~~~~~~~~~~~~TT"#,
        r#"TT...""""""""n.nss~~~~~~~~~~~~~~~~~~~~~~~~s~n::nnnnnssnns~TT"#,
        r#"TT...........nns~~~~~~~~~~~~~~~~~*~~~~~~~~ssS::"n"""""..snTT"#,
        r#"TT.""RRRRRR..nn~~~~~~~~~~~~~~~~~~~~~~~~~~ns.n::OP"""""".T.TT"#,
        r#"TT.""RRRRRR~~~~~~~~~~~~~~ns~~~~~~~~~~~~~~s.n.::..""""""...TT"#,
        r#"TT.""RRRRRR~~~~~~~~~~~~ssssnsssn~~~~~~~~~T...::.""""""""..TT"#,
        r#"TT.""WwWwWw~~~~~~~~~ssdsn.....s~~~~~*~~~ssn..::""""""""".TTT"#,
        r#"TT...WwWMWwYY~~~~~~snnnn."T.nns~~~~~~~~~n.n..::""""""""...TT"#,
        r#"TT.f....:.n~~~~~~~~n.n".I".y.ss~~~~~~~~~sn...::"""""".....TT"#,
        r#"TT......:..n~~~~~~ns.""".""..==mhhhhhh~ssnT..::...".......TT"#,
        r#"TT......:..s~~~~~~nn.T""".""sss~hhhhhh~n.....::....T....T.TT"#,
        r#"TT.T...":,ns~~~~~~~ssn""nFn.T~~~~~~~~~~n.....::.T.."..T...TT"#,
        r#"TT...""":""s~~~~~~~~ssnTnsnns~~~~~~~~~~nn.:::::.."""""....TT"#,
        r#"TT...""":""ss~~~~~~~~~~~~~~~~~~~*~~~~~ss..:::::"""""""""..TT"#,
        r#"TT...""":""nns~~~~~~~~~~~~~~~~~~~~~~~~s..G::.."""""""""a..TT"#,
        r#"TT.T.""":""n.sn~~~~~~~~~~~~~~~~*~~~~~~sn..::..""""""""""""TT"#,
        r#"TT...."":""".nss~~~~~~~~~~~~~~~~~~~~~ns...::..."""""""""".TT"#,
        r#"TT.....":"".T.nsn~~~~~~~~~~~~~~~~~~~~s....::...T""""""""..TT"#,
        r#"TT......:.......nsns~~~~~~~~~~~~~~~~~s.T..::....""""""....TT"#,
        "TT..T...:...T..n.nnsnssnsn~~~~~~~~~~~n....:,.......T....T.TT",
        "TTT.....:...........n.nnn~~~~~~~~~~~ssZ...::..............TT",
        "TT......:::::::....T...ss~~~~HHHHHHt=:::::::...T.....T....TT",
        "TT............:........s~~~*~HHHHHH~n:::::::..............TT",
        "TT.T.........B:..T..nnns~~~~~~~~~~nn.n::.........T.......TTT",
        r#"TT........T...:.T....ns~~~~~~~~~~~n.n.:T..""""""""""......TT"#,
        r#"TT...T.......":......n~~~~~*~~~~~nn.A.::.""","""""""".....TT"#,
        r#"TT.T.......T..:...Tnns~~~~~~~~~~n:::::::"""""""""""""....TTT"#,
        r#"TT............:.....E~~~~~~~~~~ss:::::::""""""""""""...,..TT"#,
        r#"TT...."""""",.:::::::::::::::::::::......"""""T"""..T.....TT"#,
        r#"TT.T."""""T"""...nnn~~~~~~~~~~nUn::..T...T.............T..TT"#,
        r#"TT....""""""...T..nn~~~~~~~~:::::::..........T............TT"#,
        "TTTTTTTTTTTTTTTTTTT~~~~~~~~~:::::::TTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTT~~~~~~~~~11TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    ],
    entities: &[
        ('1', ':', Warp(LOCKMOUTH, '2', DOWN)),
        ('t', '=', If(raft::LOW, '~', &Warp(RAFTERING, '1', LEFT))),
        ('H', '~', If(raft::LOW, '~', &Thing(&HULL))),
        ('Z', 's', Thing(&SLUICE_WHEEL)),
        ('m', '=', If(raft::MIDDLE, '~', &Warp(RAFTERING, '6', RIGHT))),
        ('h', '~', If(raft::MIDDLE, '~', &Thing(&HULL))),
        ('y', 's', Thing(&SLUICE_WHEEL)),
        ('M', 'D', Warp(MILL, '1', UP)),
        ('Y', '~', Thing(&MILL_WHEEL)),
        ('S', '.', Sign(
            "THE RIVER ROAD\nTo the Water Stair and all parts north. Closed: it is under the river.\nPlease take the town.",
        )),
        ('U', '.', Sign(
            "THE SEDGEWAYS\nThe town calls here, at the Holm, and at the Water Stair.\nIt is wherever the water is. Turn a wheel to send for it.",
        )),
        ('A', '.', Keeper(FENNIMORE, LEFT)),
        ('B', '.', Keeper(ISKRA, LEFT)),
        ('O', ':', Keeper(OXBOWS, LEFT)),
        ('P', '.', Actor(MRS_OXBOW, LEFT, |g, _| g.meet_pair(OXBOWS))),
        ('G', '.', Asker(11, look::INDIGO, RIGHT)),
        ('E', 's', Npc(look::SAILOR, RIGHT, REED_CUTTER)),
        ('I', '.', Npc(look::ELDER, DOWN, HERMIT)),
        ('F', 'n', Npc(CHILD_LOOK, UP, STONE_SKIPPER)),
        ('a', '.', Nook(nooks::REEDS, Find(&[Prize::Item(LANTERN, 6), Prize::Item(DEW, 4)]))),
        ('b', '.', Nook(nooks::HEDGE, Snag(PRUNE))),
        ('c', '.', Nook(nooks::HEDGE_BOX, Find(&[Prize::Charm(CLOVER)]))),
        ('d', 's', Nook(nooks::HOLM, Find(&[Prize::Item(BRIGHT, 5)]))),
        ('e', 's', Nook(nooks::BOAT, Find(&[Prize::Item(GALEHEART, 1)]))),
    ],
    ..RIVER
};

/// Under the mill at the Sedgeways: the wheel pit, where the water came in and stayed.
const MILL_MAP: Map = Map {
    name: "The Drowned Mill",
    biome: Biome::Cave,
    tune: Tune::Grotto,
    dark: true,
    wild: &[(290, 12), (287, 9), (281, 12), (187, 8), (279, 8)],
    lvls: (45, 48),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%%%ooooo%%%%%%%%%oooooo%%%%%",
        "%%oouuuoo%%%%%%ooooooooo%%%%",
        "%%ouuuuuoo%%%%oouuuooooh%%%%",
        "%%oouuuoooooAoouuuuoooo%%%%%",
        "%%%ooooooo~~~~oouuuooo%%%%%%",
        "%%%%oooo~~~~~~~~oooo%%~~~~%%",
        "%%%%%oo~~~~~~~~~~ooo~~~~~~~%",
        "%%%ooo~~~~~~~~~~~oo~~~~~~oo%",
        "%%oouuo~~~~~~~~~ooo~~~~~opo%",
        "%%ouuuuo~~~~~~~oooo%%~~~ooo%",
        "%%oouuuooo~~~oooooo%%%%%%%%%",
        "%%%oouooooooooouuuoo%%%%%%%%",
        "%%%%ooooooooSouuuuuoo%%%%%%%",
        "%%%%%%oooWoooouuuuooo%%%%%%%",
        "%%%%%%%oooooooouuooo%%%%%%%%",
        "%%%%%%%%%%%1%%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'o', Warp(SEDGEWAYS, 'M', DOWN)),
        (
            'S',
            'o',
            Sign("FLOUR, that way. RIVER, every way. The miller has gone to live on the town, and is much drier."),
        ),
        ('A', 'o', Keeper(GLOAM, LEFT)),
        ('W', 'o', Thing(&MILLSTONE)),
        ('h', 'o', Nook(nooks::HOPPER, Find(&[Prize::Charm(SWIFT_BELL), Prize::Item(HONEY, 5)]))),
        ('p', 'o', Nook(nooks::MILLPOND, Find(&[Prize::Item(BRIGHT, 6), Prize::Item(DEW, 5)]))),
    ],
    ..ROOM
};

/// Three locks, one above the other, and the last of the town's landings at the bottom.
const STAIR_MAP: Map = Map {
    name: "The Water Stair",
    roof: 0x4f7a78,
    wild: &[(286, 12), (289, 9), (285, 7), (288, 11), (283, 9), (280, 3), (150, 5)],
    lvls: (46, 49),
    rows: &[
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT::TTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT~TTT::TTTTTTTTTT",
        "TT..T...T...RRRRRRR....n.~~~~~~~~~~~~~~~TT::TTTTTTTTTT",
        "TT..........RRRRRRR....n~~~~~~~~sis~~~~~TjJJjTTTTTTTTT",
        r#"TT....""""..RRRRRRR....s~~~~~~~~~s~~~~~~T.::..T.....TT"#,
        r#"TT..."""""..WwWwWwW....s~~~~~~~~~~~~T~~..B::.....T..TT"#,
        r#"TT.T."""""f.WwWDWwW.f..ns~~~~~~~~~~nnn....::..T.....TT"#,
        "TT.....:::::::::::::N::::====::::::::::::::::...T...TT",
        "TT.....::::::::::::::::::====::::::::::::::::.......TT",
        "TT#####::################~~~~#######################TT",
        "TT#####::################~~~~#######################TT",
        "TT.....::...............s~~~~s........T..........T..TT",
        r#"TT.T.."::""""...,.T.....TGGGGs.T.........."""""..Tc.TT"#,
        r#"TT...""::"""""".....T...s~~~~n...........""""""T..T.TT"#,
        r#"TT...."::"""""..........F~~~~,.....T......""""".....TT"#,
        "TT..T..::::::::::::::::::====::::::::::::::::::.....TT",
        "TT.....::::::::::::::::::====::::T::K::::::::::..T..TT",
        "TT#######################~~~~################::#####TT",
        "TT#######################~~~~################::#####TT",
        "TT...r......T.......T....~~~~ssssnsnss..,....::.....TT",
        r#"TTx..#.""T""""...T......sGGGG~~~~~~~~."""""""::..T..TT"#,
        r#"TT####."""""""".........s~~~~~~~~~~~~~nn"""""::"....TT"#,
        r#"TT....."""""""S...A.....s~~~~~~~~e~~~~~s"""""::,....TT"#,
        "TT.......::::::::::::::::====::::::::::::::::::.....TT",
        "TT.T.....::::::::::::::::====::::::::::C:::::::.T...TT",
        "TT#######::##############~~~~#######################TT",
        "TT#######::#############~~~~~~######################TT",
        "TT...T...::::::::::::s~~~GGGG~nsn..,.l..T...........TT",
        r#"TT.T...nn::::::::::::==========sn..T..."""""".......TT"#,
        r#"TTnnn..nnnns.Z~~=~~~~~~~~~~~~~sn....."""""""""".T...TT"#,
        r#"TTnnnn.nn~~~~~~~t~~~~~~~~~~~~~.nn...""""""""""".....TT"#,
        r#"~~~~~~~~~~~~~HHHHHH~~~~~~~~~~nnn.....""""""""""...T.TT"#,
        r#"~~~~~~~~~~~~~HHHHHH~~~~~~~~~~~nn.T.....""""""""""...TT"#,
        r#"~~~~~~~~~~~~~~~~~~~~~~~~~~~~~snn......T...."""""""..TT"#,
        r#"~~~~~~~~~~~~~~~~~~~~~~~~~~~~~nn...T........."""""...TT"#,
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~s.................T....TT",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~TTTTTTTTTTTTTTTTTTTTTTTTTT",
        "~~~~~~~~~~~~~~~~~~~~~~~~~TTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    ],
    entities: &[
        ('t', '=', If(raft::TOP, '~', &Warp(RAFTERING, '7', DOWN))),
        ('H', '~', If(raft::TOP, '~', &Thing(&HULL))),
        ('Z', '.', Thing(&SLUICE_WHEEL)),
        ('D', 'D', Warp(SLUICES, '0', UP)),
        ('e', '=', Warp(EVENING, '1', UP)),
        ('G', '~', Thing(&STAIR_GATE)),
        ('J', ':', Thing(&ROOTS)),
        ('j', '.', Thing(&ROOTS)),
        ('A', '.', Keeper(WEIR, RIGHT)),
        ('C', ':', Keeper(DREGS, LEFT)),
        ('F', '.', Keeper(TADGE, LEFT)),
        ('B', '.', Npc(PATH_CUTTER_LOOK, RIGHT, PATH_CUTTER)),
        ('N', ':', Npc(look::ROSE, DOWN, WASHERWOMAN)),
        ('K', ':', Npc(look::MOSS, DOWN, DUCK_COUNTER)),
        ('l', '.', Npc(look::SAILOR, LEFT, STUCK_BOATMAN)),
        ('S', '.', Sign(
            "THE WATER STAIR\nThree locks up, three locks down. Boats have right of way. Towns have more.\nThe Sluice House is at the top. Wipe your feet, twice.",
        )),
        ('r', '.', Nook(nooks::ROCK, Snag(CRUMBLE))),
        ('x', '.', Nook(nooks::ROCK_BOX, Find(&[Prize::Charm(RIBBON), Prize::Item(BRIGHT, 4)]))),
        ('c', '.', Nook(nooks::TERRACE, Find(&[Prize::Item(LANTERN, 8)]))),
        ('i', 's', Nook(nooks::BASIN, Find(&[Prize::Item(BRIGHT, 6), Prize::Item(HONEY, 5)]))),
    ],
    ..RIVER
};

/// The Douters' barge, all one long hold under a grey awning.
const EVENING_MAP: Map = Map {
    name: "The Good Evening",
    tune: Tune::Vault,
    rows: &[
        "||||||||||||||||||||||||||",
        "|cccc_|_kk__kk__kk_|_k__k|",
        "|cc___|____________|_____|",
        "|c__________PQ________L__|",
        "|_____|____________|_____|",
        "|cc_x_|_ttt________|c____|",
        "|cccc_|____________|cc_cc|",
        "||||||||||||1|||||||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(WATERSTAIR, 'e', DOWN)),
        ('P', '_', Keeper(DIMMERS, DOWN)),
        ('Q', '_', Actor(DOUTER, DOWN, |g, _| g.meet_pair(DIMMERS))),
        ('L', '_', Thing(&LOG_BOOK)),
        ('c', '_', Thing(&BOUGHT_LIGHTS)),
        ('x', '_', Nook(nooks::HOLD, Find(&[Prize::Item(BRIGHT, 8)]))),
    ],
    ..ROOM
};

static HULL: maps::Thing = maps::Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, _| {
        g.say("Little Raftering, from the outside. Somebody waves a tea towel at you from an upstairs window. The gangway's just along there.")
    },
};
static STAIR_GATE: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::stair_gate,
    act: |g, _| {
        g.say("One of the lock gates of the Water Stair. A wooden step up the river, and it has been shut so long that there's a wren in it.")
    },
};
pub(super) static ROOTS: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::roots,
    act: |g, _| {
        g.say(
            "Roots as thick as your waist, and a leaf the size of a bedsheet, all grown right across the road. From somewhere behind it, a \
            long way off, comes the sound of a saw, and somebody singing to keep time.",
        )
    },
};
static MILL_WHEEL: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::mill_wheel,
    act: |g, _| {
        g.say("The mill wheel. The river comes right up to its middle, so it pushes just as hard one way as the other, and it hasn't gone round for years.")
    },
};
static MILLSTONE: maps::Thing = maps::Thing {
    solid: true,
    draw: river_art::millstone,
    act: |g, _| g.say("A millstone. It has ground nothing for years, and has gone quite smooth and thoughtful."),
};
static BOUGHT_LIGHTS: maps::Thing = maps::Thing {
    solid: true,
    draw: super::art::bought_lights,
    act: |g, _| {
        g.say(
            "Lanterns, night lights, a string of little paper lamps from somebody's garden. Every one of them has a label, with a price, and a \
            thank you. Every one of them is out.",
        )
    },
};
static LOG_BOOK: maps::Thing = maps::Thing { solid: true, draw: river_art::log_book, act: |g, _| g.read_the_log() };

fn the_book_is_open(g: &mut Game) {
    g.say("They fold their hands and look at the floor. The ship's log lies open on the desk at the end, and nobody is in front of it now.");
}

impl Game {
    fn read_the_log(&mut self) {
        if !self.flags[DIMMERS] {
            return self.say("A thick book, and two people in grey who would very much rather you didn't.");
        }
        let first = !self.flags[LOG];
        self.flags[LOG] = true;
        self.say(
            "LOG OF THE GOOD EVENING. Year one: took up three hundred and forty lights. Took none back. Year two: took up two hundred \
            and twelve. Took none back.\n\
            It goes on like that for eleven years, in the same neat hand. On the first of every year, one more line. \"Asked whether the \
            great lamp is ready. Was told: very nearly.\" Eleven times.\n\
            Next to the sixth, very small: \"One would have thought there'd be a glow in the sky by now.\" It has been crossed out, politely.",
        );
        self.say(
            "Tucked into the back is a list, in ink so dark that it seems to go down into the paper.\n\
            \"WANTED. All street lamps. All lighthouses. And one small green night light, with a chipped handle. Any price. DO NOT PUT IT \
            OUT.\"\n\
            That last line has been underlined so hard that the pen went through.",
        );
        if first {
            self.synth.sfx(Sfx::Chime);
            self.say(
                "A page near the front has been folded down. \"The River Light. Bought of H. Locke, at the Sluice House. Paid yearly. NOT \
                COLLECTED: she says it's no trouble to keep.\"\n\
                So one of them is still here.",
            );
            self.autosave();
        }
    }
}
