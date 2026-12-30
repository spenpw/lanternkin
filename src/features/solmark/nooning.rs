//! Nooning, the town round the pool, and the light that it sold for a well.
//!
//! It was a fair bargain, and it still holds: nobody here is sorry, and nothing is taken back. What was never in it is how
//! much water there is. The Warden, Ida Welling, is afraid to know, and she won't have a light while she is (`wellhouse.rs`).
//! The bottom of her well is in the city under the Dry Reach (`evernoon.rs`).
//!
//! The cook at the hearth has kept a supper warm for Mabel Tarry for eleven years. Once there's a light to eat it by, he
//! hands over an invitation (`INVITED`), and that is the way to the second Warden (`halfway.rs`).
use super::{
    caravan::TIMETABLE, desert_art, desert_people::MABEL, hours::*, nooning_people::*, people::CHILD_LOOK, places::*,
};
use crate::data::look;
use crate::features::Feature;
use crate::flags::desert::*;
use crate::game::Game;
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[TOWN_MAP, HEARTH_MAP, HOMES_MAP],
    beckons: |g, x, y| g.map == HNOON && g.this_map().raw(x, y) == '4' && g.flags[WELL_LIT] && !g.flags[INVITED],
    ..Feature::PLAIN
};

const TOWN_MAP: Map = Map {
    name: "Nooning",
    roof: 0xd98a3f,
    wild: &[(303, 10), (307, 10), (309, 8), (293, 4)],
    lvls: (50, 52),
    rows: &[
        "&&&&&&&&&&&&&&&&&&&&&&&&&&33&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&::&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&::&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&::&####&&&&&&&&&&&&&&...&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&&&::######&&&&&&&&&&&.......&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&....::##..##.......&&.........&&&&",
        "&&&&&&&&&&&&&&&&&&&&......::........................&&&&",
        "&&&&&&#&&&&&&RRRRRRRRR....::................T.......&&&&",
        "&&&&########&RRRRRRRRR....::...RRRRRR...............&&&&",
        "&&&########&&RRRRRRRRR....::...RRRRRR...............&&&&",
        "&&######&&&&&RRRRRRRRR....::...RRRRRR................&&&",
        r#"&&####&&&&&&&WwWwWwWwW....::...WwWwWw......"""""""..&&&&"#,
        r#"&&&&&&&&&&&&.WWWW4WWWW....::...WW5WWW......""""""""&&&&&"#,
        r#"&&&&&&&&&&&......:........::.....:........""""""..&&&&&&"#,
        "&&&&&&&&&&.......:..d.....::h....:..............T.&&&&&&",
        "&&&&&&&&&........:........::.....:...............&&&&&&&",
        "&&&&&&&&....::::::::::::::::::::::::::::::.f.....&&&&&&&",
        "&&&&&&......::::::::::::::::::::::::::::::.......&&&&&&&",
        "&...........::..........................:::::::::::::::2",
        "&...........::.......................,,.:::::::::::::::2",
        "&..T........::..P....P....~~~~~~P...P,,,::...Y..&&&&&&&&",
        "&...........::...~~~~~~~~~~~~~~~~.....,,::......&&&&&&&&",
        "&..........,::,.~~~~~~~~~~~~~~~~~~......::..RRRRRR&&&&&&",
        "&.....T..P..::,~~~~~~~~~~~~~~~~~~~~~....::..RRRRRR&&&&&&",
        "&&&.........::,~~~~~~~~~~~I~~~~~~~~~~c..::..RRRRRR&&&&&&",
        "&&&.........::,~~~~~~~~~~~~~~~~~~~~~~~..::..WwWwWw&&&&&&",
        "&&&.RRRRRR..::,.~~~~~~~~~~~~~~~~~~~~~...::..WW6WWW&&&&&&",
        "&&&&RRRRRR..::.....~.....~~~~~~~~~~~n.P.::....:&&&&&&&&&",
        "&&&&RRRRRR..::...nnn......~~~~~~~~nnn...:::::::&&&&&&&&&",
        "&&&&WwWwWw..::.nnnnnn........~~.....n...::.....&&&&&&&&&",
        "&&&&WWW7WW..::...Pnnn.......,,,.........::.......&&&&&&&",
        "&&&&&..:....::..g....a....u,,t,,,.P.....::.....b...&&&&&",
        "&&&&&..:::::::..........::...,,,,.......::.Q.......&&&&&",
        "&&&&.....e..::::::::::::::::::::::::::::::..........&&&&",
        r#"&&&&........::::::::::::::::::::::::::::::.."".......&&&"#,
        r#"&&&&....................::...RRRRRRR......""""""""...&&&"#,
        r#"&&&&&...................::...RRRRRRR......"""""""""..&&&"#,
        r#"&&&&&&&&&...............::...RRRRRRR........"""""""..&&&"#,
        "&&&&&&&&&&..............::...WwWwWwW..........T..#####&&",
        "&&&&&&&&&&..............::...WWW8WWW&&&.........######&&",
        "&&&&&&&&&&&.......&&&...::S...&&:&&&&&&&......&########&",
        "&&&&&&&&&&&&&..&&&&&&&&i:::::::::&&&&&&&&&&&#########&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&::&&&&&&&&&&&&&&&&&&&####&&&&&&&",
        "&&&&&&&&&&&&&&&&&&&&&&&&11&&&&&&&&&&&&&&&&&&&&&&&&&&&&&&",
    ],
    entities: &[
        ('1', ':', Warp(SANDS, '2', DOWN)),
        ('2', ':', Warp(RIVERBED, '2', RIGHT)),
        ('3', ':', Warp(REDSTAIRS, '1', UP)),
        ('4', 'D', Warp(HNOON, '1', UP)),
        ('5', 'D', Warp(NOONHOMES, '1', UP)),
        ('6', 'D', Warp(NOONHOMES, '2', UP)),
        ('7', 'D', Warp(NOONHOMES, '3', UP)),
        ('8', 'D', Warp(WELLHOUSE, '0', UP)),
        ('I', '.', Thing(&TOWN_LIGHT)),
        ('P', '.', Thing(&PALM)),
        ('Y', '.', Thing(&AWNING)),
        ('b', '.', Thing(&NIGHT_BUD)),
        ('t', '.', Thing(&TIMETABLE)),
        ('a', '.', Npc(look::ELDER, UP, THIRSTY_ONCE)),
        ('c', '.', Npc(CHILD_LOOK, LEFT, POOL_CHILD)),
        ('d', '.', If(BY_DAY, '.', &Npc(look::MINER, DOWN, SHADE_SELLER))),
        ('e', '.', Npc(look::ROSE, UP, DOORSTEP_WAITER)),
        ('f', '.', If(BY_DAY, '.', &Npc(look::MOSS, DOWN, POOL_GARDENER))),
        ('g', '.', If(BY_DARK, '.', &Npc(look::KEEPER, UP, NIGHT_WASHER))),
        ('h', '.', If(BY_DARK, '.', &Npc(look::INDIGO, LEFT, NIGHT_STROLLER))),
        ('i', '.', Npc(look::SAILOR, RIGHT, GATE_WATCHER)),
        ('u', '.', Thing(&TROUGH)),
        ('Q', '.', Asker(17, POTTER, LEFT)),
        ('S', '.', Sign(
            "NOONING\nPlease close the gate, please use a cup, and please don't ring at noon. We're asleep.\nThe Well House: the last door before the south gate.",
        )),
    ],
    ..OASIS
};

/// Everybody here has a nap at noon, so there are more cushions than chairs.
const HEARTH_MAP: Map = Map {
    name: "The Long Nap",
    rows: &[
        "||||||||||||||||||||||",
        "|kk__bb__hh__bb__kkpk|",
        "|________2_________3_|",
        "|_________________ccc|",
        "|p_rrrrrr____________|",
        "|_trrrrrr______4tt5__|",
        "|_t6rrrrr_______tt___|",
        "|__rrrrrr___________p|",
        "|p__________________p|",
        "|||||||||1||||||||||||",
    ],
    entities: &[
        ('1', 'x', Warp(NOONING, '4', DOWN)),
        ('2', '_', Host(POOL_HOST)),
        ('3', '_', Shop(look::MOSS)),
        ('4', '_', Actor(COOK, DOWN, |g, _| g.meet_the_cook())),
        ('5', '_', If(When::after(&[SANDS_LIT]), '_', &Npc(MABEL, LEFT, MABEL_AT_SUPPER))),
        ('6', '_', Npc(look::SAILOR, LEFT, NAP_GUEST)),
    ],
    ..ROOM
};

/// Three homes: the man who helped to dig the well; a baker and her boy; and whoever counts the buckets.
const HOMES_MAP: Map = Map {
    name: "Nooning Houses",
    rows: &[
        "||||||||||||||||||||||||||||||||||||",
        "|kk__hh_bb||kk__hh__kk||bb_hh_kk_kk|",
        "|_______bb||__________||bb_________|",
        "|__4______||___6______||____8______|",
        "|_tt___5__||_tttt__7__||_tt________|",
        "|_tt______||p________p||_tt________|",
        "|p_______p||_________p||p_________p|",
        "||||||1||||||||||2|||||||||||3||||||",
    ],
    entities: &[
        ('1', 'x', Warp(NOONING, '5', DOWN)),
        ('2', 'x', Warp(NOONING, '6', DOWN)),
        ('3', 'x', Warp(NOONING, '7', DOWN)),
        ('4', '_', Npc(look::ELDER, DOWN, OLD_WELL_DIGGER)),
        ('5', '_', Npc(look::ROSE, LEFT, DIGGERS_WIFE)),
        ('6', '_', Npc(look::KEEPER, DOWN, NIGHT_BAKER)),
        ('7', '_', Npc(CHILD_LOOK, LEFT, SLEEPY_BOY)),
        ('8', '_', Npc(look::INDIGO, DOWN, WATER_COUNTER)),
    ],
    ..ROOM
};

static TOWN_LIGHT: maps::Thing = maps::Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, _| {
        g.say(if g.flags[WELL_LIT] {
            "A lamp in a bucket, on a post, in the middle of the water. It was left on for somebody who was late, and it still is. There's a card on it: \
            STAYING WITH US FOR A WHILE."
        } else {
            "A bare post on a very small island. This is where the light was, when there wasn't any water round it."
        })
    },
};
static PALM: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::date_palm,
    act: |g, _| g.say("A date palm. The shade of it is for sale."),
};
static TROUGH: maps::Thing = maps::Thing {
    solid: true,
    draw: desert_art::trough,
    act: |g, _| {
        g.say(if g.flags[WELL_LIT] {
            "A stone trough, right up to the brim. Somebody has crossed out ONE CUP EACH and written: GO ON, THEN."
        } else {
            "A stone trough, half full, with a cup on a chain. ONE CUP EACH. THANK YOU. I. W."
        })
    },
};

impl Game {
    fn meet_the_cook(&mut self) {
        if !self.flags[WELL_LIT] || self.flags[SANDS_LIT] {
            return self.say(&format!("Tarrant: {}", self.latest(COOK_WAITS)));
        }
        if self.flags[INVITED] {
            return self.say(&if self.flags[ASKED] {
                "Tarrant: She took it? She *read* it? The Halfway House, up on the Red Stairs... Go on, then! Go on! I'll put the plate in.".to_string()
            } else {
                format!(
                    "Tarrant: Have you still got it? Don't bend it. The caravan's at {} today, and by the morning it won't be. There's a timetable by the pool.",
                    super::caravan::caravan_today(self)
                )
            });
        }
        self.flags[INVITED] = true;
        self.say(
            "Tarrant: That's a light! I can see the plate! I can see what I've been *giving* her. Oh, no. That's a terrible plate.\n\
            Listen, you go about. I've written this out every week for eleven years, and I've never had the nerve to put it in the post. It's only an \
            invitation. It's only supper. Would you give it to her? Into her hand?",
        );
        self.say(&format!(
            "You've got a stiff white envelope. It smells of thyme.\n\
            Tarrant: She'll be with her caravan, and that's at {} today. It moves on every morning. There's a timetable by the pool, and it's never been wrong. \
            That's rather the trouble with it.",
            super::caravan::caravan_today(self)
        ));
        self.events.push_back(crate::game::Event::Do(Game::autosave));
    }
}
