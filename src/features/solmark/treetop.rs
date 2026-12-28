//! Overleaf, the town up in the trees, and what it agreed to.
//!
//! Every house here used to stand alone, each with a lamp of its own. The Douters gave one bridge for each lamp, and the
//! longest of all for the great light at the top. It was a good bargain and nobody is sorry. But the contract in the Rope
//! Office has a back (`CONTRACT`): the lights are the Douters' only for as long as their rope holds, and there's a grey
//! thread in all of their rope. After that it's a matter of looking at knots: see `jungle.rs`.
use super::{jungle::MOTHER_KNOT, jungle_art, jungle_people::*, people::CHILD_LOOK, people::DOUTER, places::*};
use crate::data::{look, Prize, BRIGHT, HONEY, LANTERN};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{jungle::*, nooks::jungle as nooks};
use crate::game::Game;
use crate::story::{Duel, Pair};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[TOWN_MAP, HEARTH_MAP, HOMES_MAP, OFFICE_MAP],
    duels: &[Duel {
        pair: Pair::Two,
        tune: Some(Tune::Warden),
        then: Some(the_frame_is_free),
        ..super::river::keeper(TALLIERS, HEM_AND_HAW, (45, 85))
    }],
    beckons: |g, x, y| g.map == ROPEOFFICE && g.this_map().raw(x, y) == 'C' && g.flags[TALLIERS] && !g.flags[CONTRACT],
    stand: jungle_art::landmarks,
    light: jungle_art::lights,
    ..Feature::PLAIN
};

const TOWN_MAP: Map = Map {
    name: "Overleaf",
    roof: 0x7a9a4a,
    lvls: (47, 50),
    rows: &[
        "###########################22######RRRRR######",
        "###########################==######RRRRR######",
        "#####RRRRRRR##########=========###=RRRRR==####",
        "#####RRRRRRR##########====g========WwWwW==####",
        "#####RRRRRRR##########=========###=Ww7wW==####",
        "#####WwWwWwW##########=========###========####",
        "#####WwW3WwW###############==#####=======y####",
        "###===========#############==#####========####",
        "###==========d#############==########RRRRRRR##",
        "###================########==########RRRRRRR##",
        "###===========####=########==########RRRRRRR##",
        "##################=########==########WwWwWwW##",
        "###RRRRR##########=########==########WwW5WwW##",
        "###RRRRR#########=====GGG======####==========#",
        "###RRRRR#########==============####=h========#",
        "###WwWwW#########===a========================#",
        "###Ww4wW#########k=============####==========#",
        "##x=================i========b=######RRRRR####",
        "##=========######========c=====######RRRRR####",
        "##=====e===######============Q=######RRRRR####",
        "##=========######==============######WwWwW####",
        "######=###############==##########===Ww6wW==##",
        "######=###############==##########==========##",
        "######=###############==##########=======B==##",
        "####=========#########==##########==========##",
        "####=========#########==############=#########",
        "####======f=============############=#########",
        "####=========#######======##########=#########",
        "####=========#######==================########",
        "####################====S=####################",
        "####################======####################",
        "######################==######################",
        "######################==######################",
        "######################11######################",
    ],
    entities: &[
        ('1', '=', Warp(TANGLE, '2', DOWN)),
        ('2', '=', Warp(BLOOMS, '1', UP)),
        ('3', 'D', Warp(HLEAF, '1', UP)),
        ('4', 'D', Warp(LEAFHOMES, '1', UP)),
        ('6', 'D', Warp(LEAFHOMES, '2', UP)),
        ('7', 'D', Warp(LEAFHOMES, '3', UP)),
        ('5', 'D', Warp(ROPEOFFICE, '1', UP)),
        ('G', '=', Thing(&GREAT_TREE)),
        ('k', '=', Thing(&MOTHER_KNOT)),
        ('a', '=', Npc(look::ROSE, DOWN, BRIDGE_COUNTER)),
        ('b', '=', Npc(look::ELDER, LEFT, WEDDING_AUNT)),
        ('c', '=', Npc(CHILD_LOOK, DOWN, BRIDGE_CHILD)),
        ('d', '=', Npc(look::SAILOR, RIGHT, EDGE_WATCHER)),
        ('e', '=', Npc(look::INDIGO, RIGHT, LAMP_MISSER)),
        ('f', '=', Npc(look::MOSS, UP, SKY_GARDENER)),
        ('g', '=', Npc(look::MINER, DOWN, PARROT_TRADER)),
        ('h', '=', Npc(look::KEEPER, RIGHT, OFFICE_NEIGHBOUR)),
        ('i', '=', Npc(look::ELDER, LEFT, KNOT_LOVER)),
        ('B', '=', Npc(HANDRAIL, LEFT, SCHOOL_RUN)),
        ('Q', '=', Asker(14, HANDRAIL, LEFT)),
        ('S', '=', Sign(
            "OVERLEAF\nFifty-four houses, and a bridge to every one.\nSouth, down to the Tangle. North, down to the Blooms. No jumping in the middle.",
        )),
        ('x', '=', Nook(nooks::BALCONY, Find(&[Prize::Item(LANTERN, 8), Prize::Item(HONEY, 4)]))),
        ('y', '=', Nook(nooks::FERRULE, Find(&[Prize::Item(BRIGHT, 5)]))),
    ],
    ..JUNGLE
};

const HEARTH_MAP: Map = Map {
    name: "The Hammock Hearth",
    rows: &[
        "||||||||||||||||||||||",
        "|kk__p__hh__hh__p_kk_|",
        "|_________2_____3____|",
        "|_______________ccc__|",
        "|p__rrrrrr__________p|",
        "|_tt_rrrrr__rrrrrr___|",
        "|_tt4_______rrrrrr__p|",
        "|_________________5tt|",
        "|p___p_______________|",
        "|||||||||1||||||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(OVERLEAF, '3', DOWN)),
        ('2', '_', Host(LEAF_HOST)),
        ('3', '_', Shop(look::MINER)),
        ('4', '_', Npc(look::SAILOR, LEFT, HAMMOCK_GUEST)),
        ('5', '_', Npc(look::ROSE, RIGHT, SOUP_ROUND)),
    ],
    ..ROOM
};

/// Three homes: two people with one bridge between them, the school, and the last couple to come over.
const HOMES_MAP: Map = Map {
    name: "Overleaf Houses",
    rows: &[
        "||||||||||||||||||||||||||||||||||||",
        "|kk__hh_bb||bb__bb_bb||bb_hh_kk_kk|",
        "|_________||__4______||_____8_____|",
        "|__6______||_________||___________|",
        "|_tt_7____||tt_tt_tt_||p_tt___9___|",
        "|_tt______||tt_tt_tt_||__tt_______|",
        "|p_______p||___5____p||p_________p|",
        "|||||1||||||||||2|||||||||||3||||||",
    ],
    entities: &[
        ('1', 'x', Warp(OVERLEAF, '4', DOWN)),
        ('2', 'x', Warp(OVERLEAF, '6', DOWN)),
        ('3', 'x', Warp(OVERLEAF, '7', DOWN)),
        ('6', '_', Npc(look::ROSE, DOWN, NEWLYWED)),
        ('7', '_', Npc(look::MOSS, LEFT, COAT_ON_A_PEG)),
        ('4', '_', Npc(look::KEEPER, DOWN, TEACHER)),
        ('5', '_', Npc(CHILD_LOOK, UP, PUPIL)),
        ('8', '_', Npc(look::ROSE, DOWN, HERMIT_WIFE)),
        ('9', '_', Npc(look::ELDER, LEFT, HERMIT_MAN)),
    ],
    ..ROOM
};

/// Cards and coils of rope, and the agreement in a frame at the back, with two people in grey in front of it.
const OFFICE_MAP: Map = Map {
    name: "The Rope Office",
    rows: &[
        "||||||||||||||||||||",
        "|kk_kk||__C__||kk_k|",
        "|_____||_____||____|",
        "|_______PQ_________|",
        "|_ccc______________|",
        "|__4_______l___tt__|",
        "|_________y____tt_p|",
        "|p________________p|",
        "|||||||||1||||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(OVERLEAF, '5', DOWN)),
        ('C', '_', Thing(&THE_CONTRACT)),
        ('P', '_', Keeper(TALLIERS, DOWN)),
        ('Q', '_', Actor(DOUTER, DOWN, |g, _| g.meet_pair(TALLIERS))),
        ('4', '_', Npc(look::MOSS, DOWN, ROPE_CLERK)),
        ('l', '_', Thing(&PRICE_LIST)),
        ('y', '_', Thing(&ROPE_COIL)),
    ],
    ..ROOM
};

static GREAT_TREE: maps::Thing = maps::Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, _| {
        g.say(if g.flags[JUNGLE_LIT] {
            "The great tree. The town's light hangs from its lowest branch, on one very good piece of cord, just where all the bridges meet. \
            It's still in its jam jar. Nobody would hear of changing it."
        } else {
            "The great tree, that every bridge is tied to in the end. There's a bracket, high up, where a light used to stand. People have \
            hung their washing pegs on it."
        })
    },
};
static ROPE_COIL: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::rope_coil,
    act: |g, _| g.say("A coil of new rope, brown and gold. It smells of tar and summer. You can't see any grey in it."),
};
static PRICE_LIST: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::price_list,
    act: |g, _| {
        g.say(
            "The Douters' own notes, very neat. \"Overleaf: fifty-three lamps, and one great light. Paid in bridges. All sent on.\"\n\
            And at the bottom: \"One small green night light: not here either.\" Beside it somebody has answered, in ink so dark that it seems to \
            go down into the paper. \"Thank you for looking.\"\n\
            Nothing else on the page has a thank you from that side.",
        )
    },
};
static THE_CONTRACT: maps::Thing =
    maps::Thing { solid: true, draw: jungle_art::contract, act: |g, _| g.read_the_contract() };

fn the_frame_is_free(g: &mut Game) {
    g.say("They step to either side of the frame, like a pair of curtains, and look at the ceiling. Nobody is in front of the contract now.");
}

impl Game {
    fn read_the_contract(&mut self) {
        if !self.flags[TALLIERS] {
            return self.say("A piece of paper in a handsome frame. You can see the top line, between two grey shoulders. \"AGREEMENT, most happily made...\"");
        }
        let first = !self.flags[CONTRACT];
        self.flags[CONTRACT] = true;
        self.say(
            "\"AGREEMENT, most happily made. For every lamp in the trees, one bridge. For the great light at the top, the longest bridge of \
            all. Now everybody is next door to everybody.\"\n\
            Under it are fifty-three names, and some of them have drawn a little heart. At the very bottom, in small letters: See overleaf.",
        );
        self.say(
            "You turn the frame round.\n\
            \"The lights remain ours for as long as our rope holds. You will know our rope. There is one grey thread in all of it.\"",
        );
        if first {
            self.synth.sfx(Sfx::Chime);
            let seen = (KNOTS..KNOTS + 3).filter(|knot| self.flags[*knot]).count();
            self.say(match seen {
                3 => {
                    "A grey thread. You've seen all three of the great knots: creeper and fishing net, horsehair and ribbon, sailcloth and a red \
                    bootlace. There wasn't a grey thread in any of them.\n\
                    It's been mended so often that there's nothing left of the rope that they gave. The Warden ought to be told. They say that he's in \
                    the Ropewalk."
                }
                0 => {
                    "Every bridge has a mother knot. The three great ones are on the Long Sway, down in the Tangle, here in Overleaf, and at the far \
                    end of the Blooms. It would be interesting to look at them quite closely."
                }
                _ => {
                    "A grey thread. You've looked at some of the great knots already, and you can't remember one. It would be interesting to look at the rest: \
                    on the Long Sway, in Overleaf, and at the far end of the Blooms."
                }
            });
            self.autosave();
        }
    }
}
