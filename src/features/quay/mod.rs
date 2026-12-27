//! Lanternquay, the harbour city past the Long Sound, and the lighthouse whose light somebody sells by the bottle.
//!
//! What happens, in order: the seller on the market is beaten (`TANSY`) and leaves a bottle behind. The harbour master
//! wants to see it, and hands over a key (`KEY`), which sends away whoever guards the lighthouse. Quart Marrable waits near the
//! top (`QUART`), and then the Warden (`WARDEN`), and with that the light is back (`QUAY_LIT`).
pub(super) mod art;
pub(super) mod people;

use super::Feature;
use crate::data::{look, Prize, BRIGHT, HONEY, LANTERN};
use crate::engine::audio::{Sfx, Tune};
use crate::features::skills::Thing::Find;
use crate::flags::{deeps::CALM, nooks::quay as nooks, quay::*};
use crate::game::{Event, Game};
use crate::story::{Duel, Gate};
use crate::world::maps::{self, Entity::*, *};
use crate::world::patches::Patch;
use people::*;

pub static FEATURE: Feature = Feature {
    maps: &[QUAY_MAP, HEARTH_MAP, PLAYHOUSE_MAP, SHIPYARD_MAP, LODGING_MAP, LIGHT_MAP, ROW_MAP],
    patches: &[Patch::Add(
        SOUND,
        &[(59, 11), (59, 12), (59, 13)],
        '2',
        '~',
        If(When::after(&[CALM]), '~', &Warp(QUAY, '1', RIGHT)),
    )],
    duels: &[
        Duel {
            late: true,
            then: Some(a_bottle_left_behind),
            ..Duel::new(TANSY, GILL_TANSY, (60, 95))
        },
        Duel { late: true, ..Duel::new(DECKHAND, DECKHAND_JORY, (60, 95)) },
        Duel { late: true, sight: 0, ..Duel::new(PLAYER, PLAYER_QUEEN, (55, 95)) },
        Duel { late: true, ..Duel::new(BIBB, GILL_BIBB, (60, 95)) },
        Duel { late: true, ..Duel::new(CORK, GILL_CORK, (60, 95)) },
        Duel {
            late: true,
            tune: Some(Tune::Warden),
            ..Duel::new(QUART, QUART_MARRABLE, (50, 92))
        },
        Duel {
            late: true,
            sight: 0,
            tune: Some(Tune::Warden),
            then: Some(the_light_comes_back),
            ..Duel::new(WARDEN, WARDEN_PELL, (45, 90))
        },
    ],
    gates: &[Gate {
        keeper: WARDEN,
        when: When::after(&[QUART]),
        text:
            "Did Marrable send you up? Tell them the lens is as low as it goes. I signed a paper, and I keep my word, \
            more's the pity. If somebody were to have a word with Marrable, though...",
    }],
    beckons: |g, x, y| g.map == HQUAY && g.this_map().raw(x, y) == 'H' && g.flags[TANSY] && !g.flags[KEY],
    stand: art::landmarks,
    paint: art::beam,
    light: art::glow,
    ..Feature::PLAIN
};

const QUAY_MAP: Map = Map {
    name: "Lanternquay",
    biome: Biome::Shore,
    tune: Tune::Quay,
    roof: 0x3f8f98,
    lit_by: QUAY_LIT,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTTTTT....................~~................TTTTTTT.TT",
        "TTTTTT.aRRRRRRRRR..RRRRR.d~~..RRRRRRRRRRR...TTTTTTT.TT",
        "TTTTTT..RRRRRRRRR..RRRRR..~~..RRRRRRRRRRR...TTTTTTT.TT",
        "TTTTTT..RRRRRRRRR..RRRRR..~~..RRRRRRRRRRR...TWWWWWT.TT",
        "TTTTTT..WwWwWwWwW..WwWwW..~~..RRRRRRRRRRR...TWWWWWT.TT",
        "TTTTTT..WwWW2WWwW..WW3WW..~~,.WwWwWwWwWwW...TWWWWWT.TT",
        "TTTTTT.:::::::::::::::::::==..WwWwW4WwWwW...ffW8Wff.TT",
        "TTTTTT.:::::::::::::::::::==:::::::::::::::::::G::..TT",
        "TTTTTT.L........::L.....K.~~::::::::::::::::::::::..TT",
        "TTTTTT..RRRRR...::..RRRRR.~~..L...::..L......L.::.b.TT",
        "TTTTTT.,RRRRR...::..RRRRR.~~.,.E..::.....,N....::...TT",
        "TTTTTT..RRRRR...::..RRRRR.g~......::...........::.,.TT",
        "TTTTTT..WwWwW.L.::.CWwWwW.~~~~~g~~==~~~~~~~~~~~==~~~TT",
        "TTTTTT..WW7WW...::..WW9WW.~~~~~~~~==~~~~~~g~~~~==~~~TT",
        "TTTTTT...::::::::::::::::.~~RRRRR.::.RRRRRRRRR.::...TT",
        "TTTTTT...::::::::::::::::.~~RRRRR.::.RRRRRRRRR.::...TT",
        "TTTTTT,..::$:::m::::M:i::.~~RRRRR.::.RRRRRRRRR.::.Q.TT",
        "TTTTTT.,.::::::::::::::::.~~WwWwW.::.WwWwWwWwW.::...TT",
        "TTTTTT...::::A::::y:::B::L~~WW5WW.::.WwWW6WWwW.::.L.TT",
        "TTTTTT.:::::::::::::::::::==::::::::::::::::::::::::TT",
        "TTTTTT.:::::::::::::::::::==::::::::::::::::::::::::TT",
        "TTTTTT..O.......::.,......~~.,....::.......,........TT",
        "TTTTTT....L..,..::S...L...~g.....L::....I.....L.....TT",
        "~~~~~~ssssssssss::ssssssss~~ssssss::ssssssssssssssssTT",
        "~~~~~~===============J==============================TT",
        "~~~~~~==============================================TT",
        "~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~===~~~~~~===~~~~~~~",
        "~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~===~~~~~~===~~~~~~~",
        "~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~===~~~~~~===~~~~~~~",
        "1~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~===~~~~~~=c=~~~~~~~",
        "~~~~~~~~~~~~~=F=~~~~~~~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~~~~=H=~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~===~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    ],
    entities: &[
        ('1', '~', Warp(SOUND, '2', LEFT)),
        ('2', 'D', Warp(HQUAY, '1', UP)),
        ('3', 'D', Warp(LODGING, '1', UP)),
        ('4', 'D', Warp(PLAYHOUSE, '1', UP)),
        ('5', 'D', Warp(LODGING, '2', UP)),
        ('6', 'D', Warp(SHIPYARD, '1', UP)),
        ('8', 'D', Warp(QUAYLIGHT, '1', UP)),
        ('7', 'D', Warp(MARKETROW, '1', UP)),
        ('9', 'D', Warp(MARKETROW, '2', UP)),
        ('G', ':', If(When::before(&[KEY]), ':', &Actor(look::SPRAKE, DOWN, |g, _| g.say(
            "Closed for improvements. We're improving it by taking the light out. It'll be much easier to clean.\n\
            By order of Quart Marrable. No key, no stairs.",
        )))),
        ('S', '.', Sign(
            "LANTERNQUAY\nNorth, the hearth. East over the canal, the playhouse, the shipyard and the light. South, everywhere \
            else in the world.",
        )),
        ('$', ':', Shop(look::ROSE)),
        ('m', ':', Thing(&LANTERN_STALL)),
        ('y', ':', Thing(&LANTERN_STALL)),
        ('i', ':', Thing(&LANTERN_STALL)),
        ('M', ':', Keeper(TANSY, DOWN)),
        ('I', '.', Keeper(DECKHAND, LEFT)),
        ('g', '~', Thing(&BARGE)),
        ('A', ':', Npc(look::INDIGO, RIGHT, SHOPPER)),
        ('B', ':', Npc(look::ELDER, LEFT, GRANDPARENT)),
        ('C', '.', Npc(look::MOSS, LEFT, GARDENER)),
        ('E', '.', Npc(look::KEEPER, DOWN, LOVER_OF_PLAYS)),
        ('N', '.', Npc(look::MINER, DOWN, LAMP_FITTER)),
        ('F', '=', Npc(look::ELDER, DOWN, ANGLER)),
        ('H', '=', Npc(look::SAILOR, DOWN, LOOKOUT)),
        ('J', '=', Npc(look::ROSE, UP, PORTER)),
        ('K', '.', Npc(look::SAILOR, DOWN, BRIDGE_KEEPER)),
        ('O', '.', Npc(look::MOSS, RIGHT, CHILD)),
        ('Q', '.', Npc(look::INDIGO, LEFT, NEIGHBOUR)),
        ('a', '.', Nook(nooks::BACK_OF_HEARTH, Find(&[Prize::Item(HONEY, 4)]))),
        ('b', '.', Nook(nooks::ROCK, Find(&[Prize::Item(BRIGHT, 4)]))),
        ('c', '=', Nook(nooks::PIER, Find(&[Prize::Item(LANTERN, 6)]))),
        ('d', '.', Nook(nooks::CANAL, Find(&[Prize::Charm(4)]))),
    ],
};

const fn room(
    name: &'static str,
    tune: Tune,
    rows: &'static [&'static str],
    entities: &'static [(char, char, Entity)],
) -> Map {
    Map {
        name,
        biome: Biome::Indoor,
        tune,
        roof: 0,
        lit_by: F_ALWAYS,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows,
        entities,
    }
}

const HEARTH_MAP: Map = room(
    "Lanternquay Hearth",
    Tune::Town,
    &[
        "||||||||||||||||||||||",
        "|kkp__kk__hh__kk__pkk|",
        "|__________2_______3_|",
        "|cc______________cccc|",
        "|_____rrrrrrrrrr_____|",
        "|_tt__rrrrrrrrrr__tt_|",
        "|_tt4_rrrrrrrrrr_5tt_|",
        "|_____rrrrrrrrrr_____|",
        "|p_H______________6_p|",
        "||||||||||1|||||||||||",
    ],
    &[
        ('1', 'x', Warp(QUAY, '2', DOWN)),
        ('2', '_', Host(look::KEEPER)),
        ('3', '_', Shop(look::SAILOR)),
        ('H', '_', Actor(HARBOUR_MASTER, RIGHT, |g, _| g.meet_harbour_master())),
        ('4', '_', Npc(look::MINER, LEFT, TRAVELLER)),
        ('5', '_', Npc(look::ROSE, RIGHT, COOK)),
        ('6', '_', Npc(look::ELDER, UP, OLD_KEEPER)),
    ],
);

const PLAYHOUSE_MAP: Map = room(
    "The Moth and Flame",
    Tune::Town,
    &[
        "||||||||||||||||||||",
        "|p_rrrrrrrrrrrrrr_p|",
        "|__rrrr3rrQrr4rrr__|",
        "|__rrrrrrrrrrrrrr__|",
        "|__________________|",
        "|__cccccc__cccccc__|",
        "|__cccccc__cccccc__|",
        "|_______5__________|",
        "|__cccccc__cccccc__|",
        "|k_____________6__k|",
        "|||||||||1||||||||||",
    ],
    &[
        ('1', 'x', Warp(QUAY, '4', DOWN)),
        ('Q', 'r', Keeper(PLAYER, DOWN)),
        ('3', 'r', Npc(look::MINER, RIGHT, MOTH)),
        ('4', 'r', Npc(look::ROSE, LEFT, FLAME)),
        ('5', '_', Npc(look::ELDER, UP, CRITIC)),
        ('6', '_', Npc(look::INDIGO, LEFT, USHER)),
    ],
);

const SHIPYARD_MAP: Map = room(
    "The Shipyard",
    Tune::Saltspire,
    &[
        "||||||||||||||||||",
        "|kk__tttttttt__kk|",
        "|____tttttttt____|",
        "|_2______________|",
        "|______________3_|",
        "|__ttt____ttt____|",
        "|_________4____p_|",
        "||||1|||||||||||||",
    ],
    &[
        ('1', 'x', Warp(QUAY, '6', DOWN)),
        ('2', '_', Npc(look::MINER, RIGHT, SHIPWRIGHT)),
        ('3', '_', Npc(look::INDIGO, LEFT, SAILMAKER)),
        ('4', '_', Npc(look::MOSS, UP, APPRENTICE)),
    ],
);

/// Two houses that turned out to be one, once somebody had moved the bookcase.
const LODGING_MAP: Map = room(
    "Canal Lodgings",
    Tune::Town,
    &[
        "||||||||||||||||||||||",
        "|kk_hh__bb|kkkk_hh_bb|",
        "|_______bb|________bb|",
        "|__3______|__tt______|",
        "|__tt_____|__tt__4___|",
        "|__tt___5____________|",
        "|p________|p________e|",
        "||||1|||||||||||2|||||",
    ],
    &[
        ('1', 'x', Warp(QUAY, '3', DOWN)),
        ('2', 'x', Warp(QUAY, '5', DOWN)),
        ('3', '_', Npc(look::KEEPER, DOWN, BOTTLE_BUYER)),
        ('4', '_', Npc(look::INDIGO, LEFT, MAP_MAKER)),
        ('5', '_', Npc(look::MOSS, RIGHT, LODGER)),
        ('e', '_', Nook(nooks::LODGING, Find(&[Prize::Item(BRIGHT, 2)]))),
    ],
);

/// The two houses on the market, with their doors on either side of the street.
const ROW_MAP: Map = room(
    "Market Row",
    Tune::Town,
    &[
        "||||||||||||||||||||||",
        "|p_kk_hh_p||bb_hh_kkp|",
        "|_________||bb_______|",
        "|_tttt__3_||______5__|",
        "|_tttt____||_6__tt___|",
        "|_______4_||____tt___|",
        "|e________||_______p_|",
        "|||||1|||||||||2||||||",
    ],
    &[
        ('1', 'x', Warp(QUAY, '7', DOWN)),
        ('2', 'x', Warp(QUAY, '9', DOWN)),
        ('3', '_', Npc(look::ROSE, LEFT, LANTERN_PAINTER)),
        ('4', '_', Npc(look::MOSS, UP, PAINTERS_CHILD)),
        ('5', '_', Npc(look::ELDER, DOWN, RETIRED_SAILOR)),
        ('6', '_', Npc(look::SAILOR, RIGHT, SAILORS_FRIEND)),
        ('e', '_', Nook(nooks::ROW, Find(&[Prize::Item(LANTERN, 5)]))),
    ],
);

const LIGHT_MAP: Map = Map {
    name: "The Harbour Light",
    biome: Biome::Tower,
    tune: Tune::Tallow,
    roof: 0,
    lit_by: QUAY_LIT,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "%%%%%%%%%%%%%%%%%",
        "%%_____________%%",
        "%%______O____c_%%",
        "%%______P______%%",
        "%%_____________%%",
        "%%_____________%%",
        "%%_____________%%",
        "%%%__%%%%%%%%%%%%",
        "%%_____________%%",
        "%%____jjj____j_%%",
        "%%_____________%%",
        "%%_________Q___%%",
        "%%_____________%%",
        "%%%%%%%%%%%%__%%%",
        "%%_____________%%",
        "%%_____________%%",
        "%%_j___jjj__j__%%",
        "%%_____________%%",
        "%%___B_________%%",
        "%%%__%%%%%%%%%%%%",
        "%%_____________%%",
        "%%_____________%%",
        "%%_____jjj_____%%",
        "%%_____________%%",
        "%%_________A___%%",
        "%%%%%%%%%%%%__%%%",
        "%%_____________%%",
        "%%__jjj__jj____%%",
        "%%_____________%%",
        "%%_____________%%",
        "%%___S_________%%",
        "%%%%%%%%1%%%%%%%%",
        "%%%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('1', 'x', Warp(QUAY, '8', DOWN)),
        ('S', '_', Sign("THE HARBOUR LIGHT\nKeep to the stairs. Keep off the glass. Keep it lit.\nThe last line has been crossed out.")),
        ('j', '_', Thing(&BOTTLES)),
        ('A', '_', Keeper(BIBB, LEFT)),
        ('B', '_', Keeper(CORK, RIGHT)),
        ('Q', '_', Keeper(QUART, LEFT)),
        ('P', '_', Keeper(WARDEN, DOWN)),
        ('O', '_', Thing(&LENS)),
        ('c', '_', Nook(nooks::LENS, Find(&[Prize::Charm(11)]))),
    ],
};

static LANTERN_STALL: maps::Thing = maps::Thing {
    solid: true,
    draw: art::stall,
    act: |g, _| g.say("Paper lanterns in every colour. The price list goes on round the back."),
};
static BARGE: maps::Thing = maps::Thing { solid: false, draw: art::barge, act: |_, _| {} };
static BOTTLES: maps::Thing = maps::Thing {
    solid: true,
    draw: art::bottles,
    act: |g, _| {
        g.say(if g.flags[QUAY_LIT] {
            "Empty bottles, rinsed and stacked. The light went home by itself once somebody drew the corks."
        } else {
            "Bottles, packed in straw. In every one is a small piece of the lighthouse."
        });
    },
};
static LENS: maps::Thing = maps::Thing {
    solid: true,
    draw: art::lens,
    act: |g, _| {
        g.say(if g.flags[QUAY_LIT] {
            "The great lens turns, and the light goes out over the harbour, over the Sound, and on to places that nobody here \
            has a map of."
        } else {
            "A lens as tall as a house. Behind it burns something the size of a candle."
        });
    },
};

fn a_bottle_left_behind(g: &mut Game) {
    g.synth.sfx(Sfx::Clunk);
    g.say(
        "One of the bottles has rolled away from the stall. It's warm, and it turns: a flash, a pause, a flash. That is no \
        candle. That's a lighthouse.\n\
        The harbour master at the hearth ought to see this.",
    );
}

fn the_light_comes_back(g: &mut Game) {
    g.flags[QUAY_LIT] = true;
    g.synth.sfx(Sfx::Beacon);
    g.say(
        "One after another the corks fly out. The light runs up the stairs like water going the wrong way, and the great lens \
        begins to turn.\n\
        Down in the harbour somebody rings a bell. Then everybody does.\n\
        The Harbour Light is burning!",
    );
}

impl Game {
    fn meet_harbour_master(&mut self) {
        if self.flags[QUAY_LIT] && self.flags[F_END] {
            return self.say(
                "Crake: Signed, stamped and ready to sail. Captain Fairlead takes the Second Candle across whenever there's somebody \
                to take. She's at the end of the far pier, and her mate's in front of her, waving at everyone.\n\
                I'll see that the light stays on. That's my end of it.",
            );
        }
        if self.flags[QUAY_LIT] {
            return self.say(
                "Crake: Every ship in the harbour wants to know who lit it. I tell them it was the wind. I thought you'd like to \
                finish your supper in peace.\n\
                The big ship in the yard sails when she's finished. Come and see me then. There's a lot of world past that light.",
            );
        }
        if self.flags[KEY] {
            return self
                .say("Crake: Up the steps past the playhouse, and mind the bottles. Bring me back my lighthouse.");
        }
        if !self.flags[TANSY] {
            return self.say(
                "Crake: Harbour Master Crake, and there's no harbour to be master of. The light is going out. A little less every \
                night.\n\
                Marrable has a paper with the Warden's name on it, all quite legal. Improvements! I can't act on a feeling. I need \
                something I can put on a table.\n\
                Have you seen that new stall on the market? The one that sells bottles?",
            );
        }
        self.say(
            "Crake: What have you got there? Put it on the table. ...A flash. A pause. A flash.\n\
            Thirty years I've steered by that. I'd know it in my sleep. They're selling my lighthouse by the pint!\n\
            Here's the spare key. The one on the door works for Marrable, not for me, so they won't argue with this.",
        );
        self.events.push_back(Event::Do(|g| {
            g.flags[KEY] = true;
            g.synth.sfx(Sfx::Level);
            g.say("You got the key to the lighthouse!");
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    /// Everywhere that can be walked to in the city from a spot.
    fn about(g: &Game, from: (i32, i32)) -> HashSet<(i32, i32)> {
        let (mut seen, mut queue) = (HashSet::from([from]), VecDeque::from([from]));
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in (0..4).map(delta) {
                let on = (x + dx, y + dy);
                if !g.blocked(g.map, on.0, on.1) && seen.insert(on) {
                    queue.push_back(on);
                }
            }
        }
        seen
    }

    #[test]
    fn everything_in_the_city_can_be_walked_to() {
        for map in [QUAY, HQUAY, PLAYHOUSE, SHIPYARD, LODGING, QUAYLIGHT, MARKETROW] {
            let mut g = Game::new(1, None);
            (g.map, g.x, g.y) = (map, 0, 0);
            // With the ship at the pier as well.
            for flag in [KEY, QUAY_LIT, F_END] {
                g.flags[flag] = true;
            }
            let from = if map == QUAY {
                (14, 27)
            } else {
                MAPS[map].find('1').map(|(x, y)| (x, y - 1)).unwrap()
            };
            let mut seen = about(&g, from);
            // Market Row is two houses.
            if let Some((x, y)) = MAPS[map].find('2').filter(|_| map == MARKETROW) {
                seen.extend(about(&g, (x, y - 1)));
            }
            for (mark, ..) in MAPS[map].entities.iter().filter(|e| !matches!(e.1, '~')) {
                let (x, y) = MAPS[map].find(*mark).unwrap();
                assert!(
                    (0..4).map(delta).any(|(dx, dy)| seen.contains(&(x + dx, y + dy))),
                    "{} {mark}",
                    MAPS[map].name
                );
            }
        }
    }

    #[test]
    fn the_guard_goes_once_there_is_a_key() {
        let mut g = Game::new(1, None);
        g.map = QUAY;
        let (x, y) = MAPS[QUAY].find('G').unwrap();
        assert!(g.blocked(QUAY, x, y));
        g.flags[TANSY] = true;
        g.meet_harbour_master();
        while let Some(event) = g.events.pop_front() {
            if let Event::Do(act) = event {
                act(&mut g);
            }
        }
        assert!(g.flags[KEY] && !g.blocked(QUAY, x, y));
        the_light_comes_back(&mut g);
        assert!(g.flags[MAPS[QUAY].lit_by]);
    }
}
