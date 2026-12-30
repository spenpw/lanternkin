//! Solmark's jungle, on the ground: the Tangle, a house that it has swallowed, and the Blooms.
//!
//! The way in is the road behind the Water Stair, where roots lay until the river had its light back (`RIVER_LIT`). From
//! there the red road leads round by the Long Sway and up to Overleaf (`treetop.rs`), and on through the Blooms to the
//! Ropewalk, where the Warden is (`ropewalk.rs`). A dune lies across the end of it until the jungle has its light (`desert.rs`).
//!
//! In both of the big places a drop cuts the short way off. The short bridges hang rolled up (`ROLLS`), and can only be let
//! down from the far side. Once down they stay down, so nobody is ever shut in: the long way round is always open.
//!
//! What the bargain here says is in the Rope Office (`CONTRACT`), and whether it still holds is in three knots (`KNOTS`).
use super::{jungle_art, jungle_people::*, people::CHILD_LOOK, places::JUNGLE, places::ROOM, river::keeper};
use crate::data::{
    look, Prize, BRIGHT, DEW, FERNHEART, HONEY, LANTERN, LAST_WICK, LOCKET, NIGHTHEART, THORN_BAND, WHETSTONE,
};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::{Thing::*, CRUMBLE, PRUNE};
use crate::features::Feature;
use crate::flags::{jungle::*, nooks::jungle as nooks, river::RIVER_LIT};
use crate::game::{Event, Game};
use crate::story::{Duel, Pair};
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    maps: &[TANGLE_MAP, SWALLOWED_MAP, BLOOMS_MAP],
    patches: &[
        Patch::Swap(WATERSTAIR, 'J', If(ROOTED, ':', &Thing(&super::river::ROOTS))),
        Patch::Swap(WATERSTAIR, 'j', If(ROOTED, '.', &Thing(&super::river::ROOTS))),
        Patch::Add(WATERSTAIR, &[(42, 0), (43, 0)], '1', ':', Warp(TANGLE, '1', UP)),
    ],
    duels: &[
        keeper(FERNANDA, FERN_COUNTER, (52, 90)),
        keeper(OLLIVANT, ROPE_WALKER, (52, 90)),
        Duel { pair: Pair::Two, ..keeper(SAWYERS, HACK_AND_HEW, (45, 88)) },
        keeper(TACET, DOUTER_TACET, (50, 88)),
        keeper(ORIEL, PETAL_CATCHER, (50, 90)),
        keeper(BASTIAN, BEE_KEEPER, (50, 90)),
        keeper(VESPER, DOUTER_VESPER, (50, 88)),
    ],
    lines: JUNGLE_LIT_UP,
    beckons: |g, x, y| {
        g.flags[CONTRACT]
            && g.this_map().raw(x, y) == 'k'
            && knot_here(g.map).is_some_and(|knot| !g.flags[KNOTS + knot])
    },
    stand: jungle_art::overgrown,
    ..Feature::PLAIN
};

/// The road in lies under roots until there's a light in the river country to cut by.
const ROOTED: When = When::before(&[RIVER_LIT]);

/// Red earth, creepers and a drop with a town above it. The short way north needs a bridge that hangs rolled up.
const TANGLE_MAP: Map = Map {
    name: "The Tangle",
    roof: 0x5a6a3a,
    wild: &[(291, 14), (293, 13), (295, 11), (297, 9), (298, 6), (286, 4), (110, 4)],
    lvls: (47, 50),
    rows: &[
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT22TTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT.::.TTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTT#####TTTTTTThTTTTTTTTT.::.TTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTT####TTTTTTTTeTTTTTTTTT.::.TTTTTTTT",
        r#"TTTTTRRRRRR....Z""TTTTTT####TTTTTTT....Z.......::..Z.TTTTT"#,
        r#"TTTTTRRRRRR...""""""TTTT####TTT.Z."""..........::.....TTTT"#,
        r#"TTTTTRRRRRR."""""""""TTT####...."""""""........::......TTT"#,
        r#"TTTTTWwWwWw""""""""""""T####.."""""""""""......::......TTT"#,
        r#"TTTT.WwHwWw."""""""""".#####.""""""""""""......::.......TT"#,
        r#"TTTT...:....."""""""""..####.""""""""""""......::.......TT"#,
        r#"TTTT...:......."".......####.."""""""""""......::......TTT"#,
        "TTTT...:................#####.......MN.........::.....TTTT",
        "TTT....::::::::::::::::::====::::::::::::::::::::....TTTTT",
        r#"TTT....::::::::::::::::::====::::::::::::::::::::"".TTTTTT"#,
        r#"TTcb....E.::.....B.......#####..........::""""""""""TTTTTT"#,
        r#"TTTT......::.....""""""".####...........::"""""""""TTTTTTT"#,
        r#"TTTT......::....""""""TT.####...........::""""""""TTTTTTTT"#,
        r#"TTTTT.....::.....""TTTTTT####TTTT.......::.""""""TTTTTTTTT"#,
        "TTTTTTTT..::k....TTTTTTTT####TTTTTT.....::P..F.TTTTTTTTTTT",
        "TTTT######::...TTTTTTTTTT####T########T.::.....TTTTTTTTTTT",
        "##########==######TTTTT#################jj##...TTTT#######",
        "##########==############################jj################",
        "##########==############################jj################",
        "##########==############################jj################",
        "#####TTTT#==####################TTTTT###jj################",
        "TTTTTTTTT.::#TTTT########TTTTTTTTTTTTTT#::###########ZTTTT",
        r#"TTTTTTTTT.::.TTTTTTTTTTTTZ..TTTTTTTTTTT.::.TTTTZ..""....TT"#,
        r#"TTTTTTTTT.::....Z....T....""""""T""..Z..::...T..."""""..TT"#,
        r#"TTTTTTTTT.::.............""""""""""""...::.......""""""aTT"#,
        r#"TTTTTT....::............."""""""""""....::......."""""..TT"#,
        r#"TTTTZ.....::::::::::::.A....""""""......::...Q....".....TT"#,
        r#"TTT.......::::::::::::::::::::::::::::::::::..."".......TT"#,
        r#"TT..................::::::::::::::::::::::::.""""""""..TTT"#,
        r#"TT...."""""""""""""..~~~~~~~~~...........S::"""""""""..TTT"#,
        r#"TT..""""""""""""""""~~~~~~~~~~~~..........::C"""""""""TTTT"#,
        r#"TTT..""""""""""""""~~~~~ssds~~~~~.........::"""""""""TTTTT"#,
        r#"TTTTT.."""""""""""..~~~~~ss~~~~~~~~.......::.""""""TTTTTTT"#,
        r#"TTTTTTTTTT...........~~~~~~~~~~~~~......T.::..""TTTTTTTTTT"#,
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT.::.TTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT11TTTTTTTTTTTTTT",
    ],
    entities: &[
        ('1', ':', Warp(WATERSTAIR, '1', DOWN)),
        ('2', ':', Warp(OVERLEAF, '1', UP)),
        ('H', 'D', Warp(SWALLOWED, '1', UP)),
        ('j', '=', If(When::after(&[ROLLS]), '#', &Thing(&SHORT_BRIDGE))),
        ('P', '.', Thing(&BRIDGE_POST)),
        ('k', '.', Thing(&MOTHER_KNOT)),
        ('S', '.', Sign(
            "THE TANGLE\nKeep to the red. To Overleaf: over the Long Sway, and up.\nThe short bridge is rolled up. Please shout. It won't help.",
        )),
        ('A', '.', Keeper(FERNANDA, DOWN)),
        ('B', '.', Keeper(OLLIVANT, UP)),
        ('M', '.', Keeper(SAWYERS, DOWN)),
        ('N', '.', Actor(HEW, DOWN, |g, _| g.meet_pair(SAWYERS))),
        ('Q', '.', Asker(13, look::KEEPER, LEFT)),
        ('C', '.', Npc(SISTER_LOOK, LEFT, SISTER)),
        ('E', '.', Npc(look::SAILOR, UP, LOST_POSTMAN)),
        ('F', '.', Npc(look::ROSE, LEFT, ROLL_WATCHER)),
        ('Z', '.', Thing(&FLOWER)),
        ('a', '.', Nook(nooks::FERNS, Find(&[Prize::Item(LANTERN, 8), Prize::Item(DEW, 5)]))),
        ('b', '.', Nook(nooks::CREEPER, Snag(PRUNE))),
        ('c', '.', Nook(nooks::CREEPER_BOX, Find(&[Prize::Charm(THORN_BAND), Prize::Item(BRIGHT, 5)]))),
        ('d', 's', Nook(nooks::ISLET, Find(&[Prize::Item(BRIGHT, 7)]))),
        ('e', '.', Nook(nooks::BOULDER, Snag(CRUMBLE))),
        ('h', '.', Nook(nooks::BOULDER_BOX, Find(&[Prize::Charm(WHETSTONE), Prize::Item(BRIGHT, 5)]))),
    ],
    ..JUNGLE
};

/// The last house that stood on its own. The people have gone and the jungle has moved in, and it kept their floors.
const SWALLOWED_MAP: Map = Map {
    name: "The Swallowed House",
    biome: Biome::Cave,
    tune: Tune::Grotto,
    dark: true,
    wild: &[(298, 13), (295, 11), (299, 10), (187, 7), (234, 5)],
    lvls: (48, 51),
    rows: &[
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
        "%%%____%%%%%%%%%%oooooo%%%%%",
        "%%_l_l__%%%%%%%ooouuuooo%%%%",
        "%%______oooo%%oouuuuuuoo%%%%",
        "%%______%%ooooouuuuuuuooo%%%",
        "%%%__l_%%%%%oooouuuuooo%%%%%",
        "%%%%%_%%%%%%%oooouuooo%%%%%%",
        "%%%%%o%%%%%%%%%oooo%%%%%%%%%",
        "%%%oouuo%%%%%%%%oo%%%%%%%%%%",
        "%%oouuuuoo%%%%%ooooo%%____%%",
        "%%ouuuuuuoooooooooAoooo__b_%",
        "%%oouuuuoo%%%%%oooo%%_____%%",
        "%%%oouuoo%%%%%%%oo%%%%_c_%%%",
        "%%%%oooo%%%%%___oo__%%%%%%%%",
        "%%%%%oo%%%%%%________%%%%%%%",
        "%%%%%aoooooooo_______%%%%%%%",
        "%%%%%%%%%%%%%__S__%%%%%%%%%%",
        "%%%%%%%%%%%%%%1%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', '_', Warp(TANGLE, 'H', DOWN)),
        (
            'S',
            '_',
            Sign("Scratched into the wall: NO BRIDGES. Under it, a good while later: WELL, PERHAPS A SMALL ONE."),
        ),
        ('A', 'o', Keeper(TACET, DOWN)),
        ('l', '_', Thing(&LONELY_CHAIR)),
        ('c', '_', Thing(&SMALL_LAMP)),
        ('a', 'o', Nook(nooks::STAIRHEAD, Find(&[Prize::Item(NIGHTHEART, 1), Prize::Item(HONEY, 5)]))),
        ('b', '_', Nook(nooks::PANTRY, Find(&[Prize::Charm(LAST_WICK), Prize::Item(BRIGHT, 6)]))),
    ],
    ..ROOM
};

/// Flowers taller than houses, a pond, and the Ropewalk. At the far end the desert has sat down in the road.
const BLOOMS_MAP: Map = Map {
    name: "The Blooms",
    roof: 0x8a5a3a,
    wild: &[(299, 13), (301, 11), (297, 9), (298, 8), (294, 5), (296, 5), (292, 4)],
    lvls: (49, 52),
    rows: &[
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT::TTTTTT",
        "TTTTTTTTTTTTTcTTTTTTTTTTTT#####TTTTTTTTTTTTTTTTTTTT.::.TTTTT",
        "TTTTTTTTTTTTTbTTTTTTTTTTTT#####TTTTTTTTTTTTTTTTTTTTDDDDTTTTT",
        "TTTTTTTTT.Z.....Z.TTTTTTTT#####TTTTTTTTTTTTTTTTTTTT.::.TTTTT",
        "TTTTTTT............TTTTTT######TTTTTTTTTTTTTTTTTTTT.::.TTTTT",
        "TTTTTT.a............TTTTT######TTTTTTTTTTTTTZ...TTT.::..TTTT",
        r#"TTTTT..........""""""TTTT#####TTTTTT"""""""".....ZT.::E..TTT"#,
        r#"TTTT..........."""""""TTT#####TTTT""""""""""........::...TTT"#,
        r#"TTTT...........""""""""TT#####TTZ.."RRRRRRRRRRRR....::....TT"#,
        r#"TTTT.....~~~~.."""""""..T#####T.....RRRRRRRRRRRR....::....TT"#,
        r#"TTTT...~~~~~~~~~"""""....######.....WwWwWwWwWwWW....::....TT"#,
        r#"TTT....~~~~~~~~~~""......T#####..P..WwWwWwWwHwWW....::....TT"#,
        "TTT....~~~sds~~~~.::::::::jjjjj:::::........::......::....TT",
        "TTT....~~~~s~~~~..::::::::jjjjj:::::..C.....::.F....::....TT",
        "TTT.....~~~~~~~~..::......######.:::::::::::::::::::::....TT",
        "TTT.....~~~~~~....::......######.:::::::::::::::::::::....TT",
        r#"TTTT..............::...TTTT#####......""""""""""....::....TT"#,
        r#"TTTT..............::....TTT#####T....""""""""""""...::....TT"#,
        r#"TTTT.."...........::.....T######TTTTTTT"""""""""TT.k::...TTT"#,
        r#"TTT.""""..........::......######TTTTTTTTT....#######==#..TTT"#,
        r#"TTT.""""""........::.G...T###########TTT############==######"#,
        r#"TTTT""""""........::.....T##########################==######"#,
        r#"TTTTT"""".........::....TTTT########################==######"#,
        r#"TTTTTT""".........::....TTTT########################==######"#,
        "TTTTT...........::::.TTTTTTTTT#################TTTT#==######",
        "TTTT............::::.TTTTTTTTTTTTTT#######T...Z..T..::#TTTTT",
        r#"TTTT.......Q....::....T.....Z...""""""".Z...........::..TTTT"#,
        r#"TTT.....::::S:::::.............""""""""""...........::B..TTT"#,
        r#"TTT.....::::::::::......A.......""""""".............::....TT"#,
        r#"TTT.....::""::""""""::::::::::::::::::::::::::::::::::....TT"#,
        r#"TT......::""::""""""::::::::::::::::::::::::::::::::::....TT"#,
        r#"TTT.....::""::::::::::.."""""""""""""....."""""""""""""...TT"#,
        r#"TTT.....::."::::::::::.""""""""""""""....""""""""""""""...TT"#,
        r#"TTTT....::....""........"""""""""""""....."""""""""""""..TTT"#,
        r#"TTTTTTT.::............TTTTT"""""""......TT.."""""""""..TTTTT"#,
        "TTTTTTT.::.TTTTTTTTTTTTTTTTTTT....TTTTTTTTTTT......TTTTTTTTT",
        "TTTTTTT.::.TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTT11TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    ],
    entities: &[
        ('1', ':', Warp(OVERLEAF, '2', DOWN)),
        ('H', 'D', Warp(ROPEWALK, '0', UP)),
        ('j', '=', If(When::after(&[ROLLS + 1]), '#', &Thing(&SHORT_BRIDGE))),
        ('P', '.', Thing(&BRIDGE_POST)),
        ('k', '.', Thing(&MOTHER_KNOT)),
        ('D', ':', Thing(&DUNE)),
        ('S', '.', Sign(
            "THE BLOOMS\nEast, over the bridge: the Ropewalk. The short way is rolled up.\nBeyond that, the great desert. Please keep it there.",
        )),
        ('A', '.', Keeper(ORIEL, DOWN)),
        ('B', '.', Keeper(BASTIAN, LEFT)),
        ('C', '.', Keeper(VESPER, DOWN)),
        ('Q', '.', Asker(15, look::ELDER, DOWN)),
        ('E', '.', Npc(SWEEP, LEFT, SAND_SWEEPER)),
        ('F', '.', Npc(look::ROSE, DOWN, ROPEWALK_NEIGHBOUR)),
        ('G', '.', Npc(CHILD_LOOK, LEFT, FLOWER_LISTENER)),
        ('Z', '.', Thing(&FLOWER)),
        ('a', '.', Nook(nooks::PETAL, Find(&[Prize::Item(FERNHEART, 1), Prize::Item(HONEY, 5)]))),
        ('b', '.', Nook(nooks::THICKET, Snag(PRUNE))),
        ('c', '.', Nook(nooks::THICKET_BOX, Find(&[Prize::Charm(LOCKET), Prize::Item(BRIGHT, 6)]))),
        ('d', 's', Nook(nooks::POOL, Find(&[Prize::Item(BRIGHT, 8)]))),
    ],
    ..JUNGLE
};

static FLOWER: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::flower,
    act: |g, _| {
        g.say(if g.flags[JUNGLE_LIT] {
            "A flower as tall as a house. It has turned its whole face to the light over the treetops, and it looks very pleased with itself."
        } else {
            "A flower as tall as a house. It smells of cake. It bends down to look at your lantern, and then, politely, straightens up again."
        })
    },
};
static LONELY_CHAIR: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::lonely_chair,
    act: |g, _| g.say("A chair, with a fern sitting in it. It faces the window. All of the chairs face the window."),
};
static SMALL_LAMP: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::small_lamp,
    act: |g, _| {
        g.say(
            "A small brass lamp, on a shelf, between two jars of plums. There's still oil in it. Somebody has polished it, not long ago, \
            and left a card: FOUND. NOT WRITTEN DOWN.\n\
            You leave it where it is. It belongs to somebody.",
        )
    },
};
pub(super) static DUNE: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::dune,
    act: |g, _| {
        g.say(
            "Sand, right across the road, and higher than your head. It's warm, and it hums a little. It's come a long way to sit here. Next to it \
            is a very neat pile where somebody has made a start.",
        )
    },
};

// ---------------------------------------------------------------- bridges that roll up

static SHORT_BRIDGE: maps::Thing = maps::Thing { solid: false, draw: |_, _, _, _| {}, act: |_, _| {} };
static BRIDGE_POST: maps::Thing =
    maps::Thing { solid: true, draw: jungle_art::bridge_post, act: |g, _| g.stand_at_the_roll() };

/// Which rolled-up bridge hangs on this map.
pub(super) fn roll_here(map: usize) -> usize {
    ROLLS + usize::from(map == BLOOMS)
}

/// Everything goes dark for a moment, and then it hangs there. Nobody can be in its way: where it goes there was only a drop.
fn let_it_down(g: &mut Game) {
    g.flags[roll_here(g.map)] = true;
    g.synth.sfx(Sfx::Clunk);
    let (map, x, y, dir) = (g.map, g.x, g.y, g.dir);
    g.events.push_back(Event::Go(map, x, y, dir));
    g.events.push_back(Event::Do(Game::autosave));
    g.say(
        "You pull out the peg. The bridge goes off over the edge like a dropped scarf, plank after plank after plank, and somewhere on \
        the other side something goes CLONK.\n\
        That's the short way open. It's staying open.",
    );
}

impl Game {
    fn stand_at_the_roll(&mut self) {
        if self.flags[roll_here(self.map)] {
            return self.say(
                "A stout post, with a peg beside it on a string. The short bridge hangs from it, and sways a little.",
            );
        }
        self.events.push_back(Event::Ask(
            "A rope bridge, rolled up as neatly as a pair of socks, and held by one wooden peg. Pull the peg out?"
                .into(),
            vec![Event::Do(let_it_down)],
        ));
    }
}

// ---------------------------------------------------------------- the knots

/// Tied round a tree at one end of every bridge. Three are big enough to read.
pub(super) static MOTHER_KNOT: maps::Thing =
    maps::Thing { solid: true, draw: jungle_art::mother_knot, act: |g, _| g.read_the_knot() };

/// Everything that has to be known before the Warden can be asked about it.
pub(super) const NOTHING_LEFT: When = When::after(&[CONTRACT, KNOTS, KNOTS + 1, KNOTS + 2]);

/// Which of the three knots is on this map.
pub(super) fn knot_here(map: usize) -> Option<usize> {
    [TANGLE, OVERLEAF, BLOOMS].iter().position(|m| *m == map)
}

impl Game {
    fn read_the_knot(&mut self) {
        let Some(knot) = knot_here(self.map) else { return };
        let ready = NOTHING_LEFT.holds(&self.flags);
        self.flags[KNOTS + knot] = true;
        self.say(
            [
                "The mother knot of the Long Sway, as big as a beehive. It's plaited out of brown creeper, with a bit of fishing net, and some \
                of it is still growing.",
                "The mother knot of the Overleaf bridges. It's horsehair, mostly, and washing line. There's a length of white ribbon worked \
                into the middle, from a wedding.",
                "The mother knot at the far end of the jungle. Bark string, sailcloth, and one long red bootlace, tied off with a bow. Somebody \
                was in a hurry, and did it properly all the same.",
            ][knot],
        );
        if !self.flags[CONTRACT] {
            return self.say("Every strand has been mended by somebody. You can nearly tell who.");
        }
        self.say("You look for a grey thread. You look all the way round. There isn't one.");
        if !ready && NOTHING_LEFT.holds(&self.flags) {
            self.synth.sfx(Sfx::Chime);
            self.say(
                "That's all three. Every bridge in the trees has been mended, one strand at a time, until there wasn't an inch left of the rope that they \
                were given.\n\
                \"For as long as our rope holds.\" It wore out years ago, and nobody noticed. The Warden ought to be told. They say that he's in the \
                Ropewalk.",
            );
        } else if !ready {
            self.say(match (KNOTS..KNOTS + 3).filter(|knot| !self.flags[*knot]).count() {
                2 => "Two more to look at. The big knots are on the Long Sway, in Overleaf, and at the far end of the Blooms.",
                _ => "One more to look at. The big knots are on the Long Sway, in Overleaf, and at the far end of the Blooms.",
            });
        }
    }
}
