//! Farwick, the Granary, Ada Farthing and Wickerlorn (docs/STORY.md sections 1, 3 and 6).
//! Flags 222 to 224, 229 to 233 and 240, nooks 68 to 71. Markers on old maps: `< > ?`. How to build it: see the top of
//! mod.rs.
//!
//! The way through the chapter: the fog at Starfall lifts (`OPEN`), the Granary has Mags, a dark corridor, Orrin, the
//! lids (`Lids`), Tibb and Sprake; Wilf opens the last door; Ada is beaten (231) and opens her own basket; that battle
//! (`BASKET`) is won by not fighting it (232); Farwick lights up (`DAWNING`) and everybody finds a job (`FEATURE.patches`
//! and `lines`).
//!
//! The Long Watch (watch.rs) leads back here: once 247 is set, the player is carrying Nana's reply. There is no flag
//! for that. Ada takes it from them the next time they talk (233), and after that Wickerlorn can be asked along from
//! the lamp (240). Nana's words at the lodge before and after are in `FEATURE.lines`. A later chunk's line for the same
//! person wins over these.
use super::{bushel, late, Duel, Feature, Gate, Line, Patch, Show, Trick};
use crate::battle::{Action, Battle, Foe, Outcome, Step};
use crate::data::*;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::skills::{self, PRUNE, SHINE};
use crate::flags::{
    bushel::{MAGS as MAGS_FIRST, ORRIN as ORRIN_FIRST, SKERRY, SKERRY_AGAIN, SPRAKE as SPRAKE_FIRST, WILF_AGAIN},
    corrie::{BASKET as CORRIE_FLATS, LANDING as CORRIE_LANDING},
    farwick::*,
    nooks::farwick as nooks,
    watch::WON as WATCH_WON,
};
use crate::game::{Ev, Game};
use crate::world::maps::*;
use crate::world::tiles::{hash, P};

// Other people's flags that matter here.

// Small things done, one bit each, on the `farwick` line of the save.
/// The player has walked into Farwick and looked around.
pub const SEEN: u8 = 1;
/// The way through the Granary's dark floor has been found, and stays lit.
pub const LIDS: u8 = 2;
/// Ada has realised who will mind the lamp.
pub const MINDED: u8 = 4;
/// Skerry has told how it went in Saltspire.
pub const KNOCKED: u8 = 8;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    pub done: u8,
    pub lids: Lids,
    /// For show: how bright each part of the floor is, out of 24.
    glow: [i32; 10],
}

impl State {
    pub fn did(&self, what: u8) -> bool {
        self.done & what != 0
    }
}

// ---------------------------------------------------------------- the lids
/// The store's floor is in nine numbered parts. Each is lit from one of these jars while its lid is up, and nobody can
/// walk where it's dark. The lids hang on strings in pairs. For each jar: the part it stands in (0 is the lit strip at
/// the front), the lid that goes up when it is pulled, and the lid that comes down.
pub const JARS: [(usize, usize, usize); 8] =
    [(0, 2, 1), (0, 1, 4), (1, 3, 2), (4, 6, 3), (6, 9, 8), (3, 8, 6), (2, 6, 5), (9, 4, 5)];
const FAR_DOOR: (i32, i32) = (10, 15);
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct Lids(pub u16);
impl Lids {
    pub const ALL: Lids = Lids(0x3ff);
    pub fn lit(self, part: usize) -> bool {
        part == 0 || self.0 >> part & 1 == 1
    }

    /// Pulls the string on a jar. None if that lid is up already.
    pub fn pull(self, jar: usize) -> Option<Lids> {
        let (_, up, down) = JARS[jar];
        (!self.lit(up)).then_some(Lids((self.0 | 1 << up) & !(1 << down)))
    }
}

/// Which part of the store's floor this is.
fn part(x: i32, y: i32) -> Option<usize> {
    ((4..16).contains(&x) && (16..25).contains(&y)).then(|| ((24 - y) / 3 * 3 + (x - 4) / 4 + 1) as usize)
}

fn jar_at(at: (i32, i32)) -> Option<usize> {
    match at {
        (5, 26) => Some(0),
        (14, 26) => Some(1),
        _ => part(at.0, at.1).and_then(|p| JARS.iter().position(|j| j.0 == p)),
    }
}

// ---------------------------------------------------------------- things to look at
static JAR: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        if let Some(i) = jar_at(at) {
            crock(c, g.story.farwick.lids.lit(JARS[i].1), t + at.0 * 7);
            if !g.story.farwick.did(LIDS) {
                tags(c, JARS[i].1, JARS[i].2);
            }
        }
    },
    act: |g, at| {
        let Some(i) = jar_at(at) else { return };
        if g.flags[LIT] {
            return g.say("An empty jar with its lid off. Somebody has already put flowers in it.");
        }
        if g.story.farwick.did(LIDS) {
            return g.say(
                "The lid is off and the string is slack. The light in the jar looks as if it has just sat up in bed.",
            );
        }
        let (_, up, down) = JARS[i];
        let was = g.story.farwick.lids;
        match was.pull(i) {
            None => {
                g.synth.sfx(Sfx::Bump);
                g.toast = (100, format!("Lid {up} is up already."));
            }
            Some(l) => {
                g.story.farwick.lids = l;
                g.synth.sfx(Sfx::Flicker);
                g.toast = (
                    150,
                    if was.lit(down) {
                        format!("Lid {up} up, lid {down} down.")
                    } else {
                        format!("Lid {up} goes up.")
                    },
                );
            }
        }
    },
};

static LEVERS: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| lever(c, g.story.farwick.lids.0 == 0),
    act: |g, _| {
        if g.story.farwick.did(LIDS) || g.flags[LIT] {
            return g.say("The lever isn't joined to anything any more.");
        }
        if g.story.farwick.lids.0 == 0 {
            return g.say("A lever marked 'ALL LIDS DOWN'. They are.");
        }
        g.story.farwick.lids = Lids::default();
        g.synth.sfx(Sfx::Clunk);
        g.toast = (120, "Every lid drops shut.".into());
    },
};

static RULES: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| paper(c),
    act: |g, _| {
        g.say(
            "THE BUSHEL. GRANARY FLOOR.\n\
            Every jar lights one part of the floor. The yellow tag says which lid goes UP. The blue tag says which \
            lid that string lets DOWN.\n\
            No walking in the dark. If you get in a muddle, pull the lever and start again. I do. O. Tibb, Peck.",
        )
    },
};

static NOTICE: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| paper(c),
    act: |g, _| {
        g.say(if g.flags[LIT] {
            "THE BUSHEL. GRANARY.\n\
            'Waste not, dark not' has been crossed out. Under it, in small, old-fashioned writing: 'Closed. Gone to \
            look at the lamp.'"
        } else {
            "THE BUSHEL. GRANARY.\n\
            Waste not, dark not. Lids stay ON. If a jar feels cold, put it at the back and do not mention it.\n\
            Tea is at four. Bring your own light."
        })
    },
};

static RACK: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| rack(c, at, t, g.flags[LIT]),
    act: |g, at| {
        g.say(if g.flags[LIT] {
            "Row on row of empty jars. The whole shelf looks a good deal lighter, and not only because it is."
        } else {
            match hash(at.0, at.1) % 3 {
                0 => "Jars, lidded and dated. 'GULLSTEP SHORE, ONE EVENING.' 'KILNROW, A TUESDAY.'",
                1 => "Jars as far up as you can see. A few still glow through the glass. The ones at the back don't.",
                _ => {
                    "This label is thirty years old, and the ink has been gone over again and again, so that it \
                    wouldn't fade."
                }
            }
        })
    },
};

static BARREL: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| bushel::barrel(c, 0, 0, ""),
    act: |g, _| g.say("A barrel of string. You'd be surprised how much string it takes to keep the dark out."),
};

static BOOKS: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| ledgers(c),
    act: |g, _| {
        g.say(if g.flags[LIT] {
            "Tibb's last page. 'Light out: all of it. Light in: see window.'\n\
            He has drawn a very small smile, and then dated it."
        } else {
            "Tibb's books. 'Light in: 9,204 pints. Light out: none. Light left when weighed: 6,011.'\n\
            The last number has been underlined so hard that it went through the page."
        })
    },
};

static CASE: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| suitcase(c, g.flags[LIT]),
    act: |g, _| {
        g.say(if g.flags[LIT] {
            "Sprake's suitcase, open and empty. He left it behind. It's the only thing here he paid for."
        } else {
            "A suitcase full of the brightest jars in the building, packed in somebody else's socks."
        })
    },
};

/// The oldest jars, on either side of Ada.
static OLDEST: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        c.ellipse(8, 14, 7, 2, INK, 0.3);
        bushel::jar(c, 8, 8, 0, !g.flags[LIT], t + at.0 * 9);
    },
    act: |g, _| {
        g.say(if g.flags[LIT] {
            "Only a jar. The fog has gone, now that nobody is keeping it in."
        } else {
            "One of the oldest jars. It's so cold that your lantern leans away from it."
        })
    },
};

static BOARDS: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| boards(c, g.flags[LIT]),
    act: |g, at| {
        g.say(match (g.flags[LIT], at.0) {
            (true, 24) => "The boards are off, and there's a kettle going inside. Somebody shouts, 'Mind the paint!'",
            (true, 5) => {
                "The door is open a crack. A small hand waves through it, and is told to come away and help with the \
                beds."
            }
            (true, _) => "A new lamp hangs by the door, waiting for the evening. There's a note on it: 'LIGHT ME.'",
            (_, 24) => {
                "The door is boarded up, very neatly. 'GONE TO MY SISTER'S AT CIDER ISLE. BACK WHEN THE LIGHT IS.'"
            }
            (_, 5) => {
                "Boarded up. A row of pencil marks climbs the door frame, each with a name and an age. 'ADA, 9' is \
                the highest. There isn't a 'ten'."
            }
            _ => "Boarded up. 'THE LAST ONE OUT, PLEASE TURN OFF THE' and then nothing. They must have seen the joke.",
        })
    },
};

static POST: Thing = Thing {
    solid: true,
    draw: |g, c, _, _| letterbox(c, g.flags[REPLY]),
    act: |g, _| {
        g.say(if g.flags[REPLY] {
            "The letter box. A brand new letter is sticking out, with far too many stamps on it.\n\
            'TO N. TALLOW. NUMBER FORTY-TWO.'"
        } else {
            "A letter box, painted by hand. 'POST FOR THE TALLOW LIGHT. COLLECTED TUESDAYS.'\n\
            Somebody has scratched a line on it for every letter. You count forty-one."
        })
    },
};

static LAMP: Thing = Thing {
    solid: true,
    draw: |g, c, _, t| lamp(c, g.flags[LIT], g.flags[LIT] && !g.flags[FRIEND], t),
    act: |g, _| {
        if !g.flags[LIT] {
            return g.say(
                "Farwick's own lamp. It hasn't been lit for forty years, but there isn't a speck of dust on the \
                glass.\n\
                Somebody still climbs up there and polishes it.",
            );
        }
        if g.flags[FRIEND] {
            return g.say("The Farwick lamp burns steadily. It learned how from somebody, and it hasn't forgotten.");
        }
        if !g.flags[REPLY] {
            return g.say(
                "Up in the lamp, Wickerlorn is looking at everything. It has found out about the sea, and can't get \
                over it.",
            );
        }
        g.ev.push_back(Ev::Ask(
            "Wickerlorn leans out of the lamp and holds on to your lantern with one twig. It has seen all of Farwick \
            now. It would like to see what's past it.\n\
            Take Wickerlorn along?"
                .into(),
            vec![Ev::Do(along)],
        ));
    },
};

static CHAIR: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| chair(c),
    act: |g, _| {
        g.say(if g.flags[LIT] {
            "A child's chair, facing the sea. There's a cushion on it now, and a cat-shaped dent in the cushion."
        } else {
            "A child's chair, set down where you can see the whole horizon. Far out, one white light comes and \
            goes.\n\
            It's the Tallow Light. It has been back for a while. Nobody was sitting here to see it."
        })
    },
};

/// Low stones where a tree stood in front of the path.
static STONES: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.ellipse(8, 13, 8, 3, INK, 0.3);
        for (x, y, w, h) in [(1, 8, 18, 17), (15, 12, 16, 15), (7, 16, 15, 13)] {
            c.rounded(x, y, w, h, 6, INK);
            c.rounded(x + 1, y + 1, w - 2, h - 3, 5, 0x8a80a4);
            c.rounded(x + 3, y + 1, w - 7, 4, 2, 0xb4acc8);
        }
        for (x, y, w) in [(6, 13, 7), (5, 16, 9), (3, 19, 13)] {
            c.fine(x, y, w, 1, 0xfdf3e0);
        }
        for x in [5, 9, 13] {
            c.fine(x, 13, 1, 6, 0xfdf3e0);
        }
    },
    act: |g, _| {
        g.say(
            "Old boundary stones. A little basket is chalked on one of them. Under the moss it says 'FARWICK. NOT \
            FAR.'",
        )
    },
};

static BOAT: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        if g.flags[LIT] && at == (24, 14) {
            boat(c, t)
        }
    },
    act: |g, _| {
        g.say(if g.flags[LIT] {
            "Skerry's ferry boat, wet to the oarlocks. There's a new plate on the bow: 'FARWICK AND BACK.'"
        } else {
            "Mooring posts, worn smooth by a great many ropes. There aren't any boats. They all went the same way."
        })
    },
};

// ---------------------------------------------------------------- people
const fn who(
    name: &'static str,
    look: Look,
    intro: &'static str,
    beaten: &'static str,
    after: &'static str,
    pay: i32,
    skill: u32,
    team: &'static [(u16, u8)],
) -> Keeper {
    Keeper { name, look, intro, beaten, after, pay, skill, team, beacon: None }
}

const DUELS: &[Duel] = &[
    Duel {
        late: true,
        then: Some(old_business),
        ..Duel::new(
            MAGS,
            who(
                "Pint Mags",
                bushel::LOOK_MAGS,
                "Oh, not YOU. Do you know how many stairs there are in here? And they told me there wouldn't be any \
                barrels. It's worse! It's JARS!",
                "Right. That's my back gone.",
                "Orrin's on the other side of the dark. We don't go in the dark. We just sort of shout through it.\n\
                It comes out of the old jars. Nobody's supposed to mention it. So I didn't.",
                1300,
                72,
                &[(239, 40), (190, 40), (241, 40)],
            ),
            (75, 100),
        )
    },
    Duel {
        late: true,
        then: Some(old_business),
        ..Duel::new(
            ORRIN,
            who(
                "Pint Orrin",
                bushel::LOOK_ORRIN,
                "A visitor! I've got a form now! I made it myself! 'Name. Reason for visit. Are you going to beat us \
                up, yes or no.'\n\
                ...You've ticked yes. Oh. Well, thank you for being honest.",
                "I'll file it under 'yes'.",
                "Yellow tag goes up, blue tag goes down. It's all on the wall. I painted the numbers on the floor so \
                that Peck Tibb can find his way back to his desk.\n\
                He got stuck in number five once. He just did his sums there until morning.",
                1300,
                72,
                &[(121, 41), (171, 41), (242, 41)],
            ),
            (75, 100),
        )
    },
    Duel {
        late: true,
        sight: 2,
        tune: Some(Tune::Warden),
        then: Some(sums),
        ..Duel::new(
            TIBB,
            who(
                "Peck Tibb",
                look::TIBB,
                "You've had the lids off. In the wrong ORDER. I can hear it. Every single pint is going to have to \
                be weighed again!\n\
                I've had these jars for years. I know them all. Number forty hums. You can't just come in here and \
                let them go.",
                "...Forty stopped humming in the spring. I wrote it down as a rounding error.",
                "I weighed the whole store last week. A third of it has gone. It didn't leak. It just went cold.\n\
                I haven't told Ada. I've written her a memo. I've written it eleven times.",
                2100,
                84,
                &[(172, 42), (47, 42), (171, 42), (238, 42), (88, 43)],
            ),
            (55, 90),
        )
    },
    Duel {
        late: true,
        tune: Some(Tune::Warden),
        then: Some(psst),
        ..Duel::new(
            SPRAKE,
            who(
                "Peck Sprake",
                look::SPRAKE,
                "Evening! Don't mind me. I'm just taking these few hundred jars out for some air.\n\
                Oh, come on. It's all going cold anyway! Six months from now there'll be nothing here but fog and \
                good intentions. I call this a rescue.",
                "All right, all right! I'm putting them back! Look at me, putting them back!",
                "I could have been halfway to Kilnrow by now. Nice and warm, Kilnrow. Lots of lamp posts.\n\
                ...Do you think they'd have me? Not for stealing. Just generally.",
                2400,
                84,
                &[(193, 42), (134, 42), (249, 42), (229, 43), (97, 43)],
            ),
            (55, 90),
        )
    },
    Duel {
        late: true,
        sight: 0,
        tune: Some(Tune::Warden),
        then: Some(basket),
        ..Duel::new(
            ADA,
            who(
                "Ada Farthing",
                look::ADA,
                "Have you eaten? You look as if you ran here.\n\
                I was nine when the Tallow Light went out. I wrote to ask when it would be back. I was very polite. \
                I wrote forty-one times.\n\
                There were sixty of us, and then there were thirty, and then there was me, and a lamp with nobody to \
                light it.\n\
                So I don't wait for lamps any more, dear. I keep them.",
                "Well. You're very good. I expect they answer your letters.",
                "",
                4000,
                90,
                &[(200, 43), (67, 43), (39, 43), (85, 44), (76, 45)],
            ),
            (40, 60),
        )
    },
];

/// Someone who was never met in the Cooperage has now been met here instead, and pays what they owe.
fn old_business(g: &mut Game) {
    for (now, then, name) in [(MAGS, MAGS_FIRST, "Mags"), (ORRIN, ORRIN_FIRST, "Orrin")] {
        if g.flags[now] && !g.flags[then] {
            g.flags[then] = true;
            g.say(&format!(
                "Pint {name}: And you walked straight past me in the Cooperage. I saw you. That counts as beating me \
                too, I suppose. Here."
            ));
            g.ev.push_back(Ev::Pay(220));
        }
    }
}

fn sums(g: &mut Game) {
    g.say(
        "Peck Tibb: She's upstairs. She's always upstairs. Would you tell her? About the numbers?\n\
        She's never once been cross with me. I think that's why I can't.",
    );
}

fn psst(g: &mut Game) {
    g.say("Somebody by the far door coughs. It's a very small cough, with a basket on its head.");
}

/// Wilf, beside the last door.
fn wilf(g: &mut Game, _: (i32, i32)) {
    if g.flags[DOOR_OPEN] {
        return g.say(
            "Pint Wilf: I did that. That was me. I'm going to stand here for a bit, and feel what it's like.\n\
            It's dark up there, by the way. I went and looked. I only screamed a little.",
        );
    }
    if !g.flags[SPRAKE] {
        return g.say(
            "Pint Wilf: I'm not here! ...Peck Sprake says I haven't seen anything. He says it again every time I \
            look at him.",
        );
    }
    if !g.flags[WILF_AGAIN] {
        g.say(
            "Pint Wilf: It's you! I waited for you at Rimeholm! It was on the rota! 'Wilf, bout, snow.' I practised \
            my line and everything.\n\
            Can we do it now? Please? Then I can hand in the form.",
        );
        return if g.party.iter().any(|k| k.alive()) {
            g.duel(WILF_AGAIN)
        };
    }
    g.flags[DOOR_OPEN] = true;
    g.say(
        "Pint Wilf: I'm Door Pint now. It's the highest I've ever been. I've got the key, and I'm not to open it for \
        anybody.\n\
        I joined for the lamp. You know that. You get your own lamp, and you're allowed to sleep with it on.\n\
        Mine went cold last week.\n\
        I told Ada. She gave me her blanket. She didn't even look at the lamp. I don't think she can.",
    );
    g.say(
        "Pint Wilf: So I'm not opening it for you. I'm opening it for her. All right?\n\
        He takes three tries to find the keyhole. The last door swings open.\n\
        Pint Wilf: Be nice. She always asks if you've eaten. Nobody ever asks her.",
    );
    g.synth.sfx(Sfx::Solve);
    g.autosave();
}

/// Ada has been beaten, and opens the first basket.
fn basket(g: &mut Game) {
    g.say(
        "Ada Farthing: You think I've been hoarding. Everyone does. Sit down, and I'll show you what it was for.\n\
        She puts the covered basket on the table, very gently.\n\
        Ada: When the last boat went, I found one small light left. It was asleep in the lamp. I thought, if I keep \
        it close, and I keep it covered, then nothing can ever happen to it.\n\
        Forty years, dear. Nothing ever has.",
    );
    lift(g);
}

/// The lid comes off, now or once more.
fn lift(g: &mut Game) {
    for k in &mut g.party {
        k.heal_full();
    }
    g.say(
        "There's a pot of soup by the shelves. She fills your bowl first, and then one for each of your kin, and \
        waits until you've finished.\n\
        Everyone is rested and glowing.\n\
        Then she lifts the lid.",
    );
    g.say(
        "It's dark inside. It's not empty. It's DARK, all the way down, and something in there is holding the lid \
        shut from below.\n\
        Ada: ...No. No, I kept it safe. I kept it safe!\n\
        Wickerlorn doesn't want to hurt anybody. It wants to be left covered. Whoever hits it will only prove it \
        right.",
    );
    let mut team = [(WICKERLORN, 44)];
    late(&mut team, g.party.iter().map(|k| k.lvl));
    let team = g.rivals(&team);
    g.ev.push_back(Ev::Fight(Foe::Rare(LIT), team));
}

// ---------------------------------------------------------------- sitting with Wickerlorn
/// How often the lid has to be loosened.
const TURNS: i32 = 6;
/// Whether the player's turn was a kind one: bracing, resting, mending, or anything out of the bag.
fn gentle(b: &Battle) -> bool {
    b.took[1] == 0
        && match b.acts[0] {
            Some(Action::Brace | Action::Item(..)) => true,
            Some(Action::Move(_)) => {
                b.used[0].is_some_and(|m| matches!(MOVES[m as usize].fx, Fx::Mend(_) | Fx::Cleanse))
            }
            _ => false,
        }
}

const BASKET: Trick = Trick {
    flag: LIT,
    start: |b| {
        b.set_sky(Weather::Fog);
        b.say("It isn't coming at you. It's holding its lid down with everything it has.");
    },
    // The looser the lid, the more often it forgets to fight.
    choose: |b, r| r.pct(b.notes[0] as u32 * 8).then_some(Action::Brace),
    after: |b, _| {
        let (n, harm, kind) = (b.notes[0], b.took[1] > 0, gentle(b));
        // Nothing done in anger lasts. The dark in the basket only closes over it.
        let (max, st) = (b.kin(1).max_hp(), b.kin(1).status);
        if st != Status::Fine {
            b.kin_mut(1).status = Status::Fine;
            b.steps.push(Step::Mood(1, Status::Fine));
        }
        if b.kin(1).hp < max {
            b.mend(1, max);
        }
        if harm {
            b.notes[0] = (n - 1).max(0);
            b.say(if n > 0 {
                "It flinches, and drags the lid shut again. Hurting it only teaches it to hold on."
            } else {
                "The harder it's hit, the tighter it holds the lid. The hurt just sinks into the dark.\n\
                Perhaps it only needs somebody to brace, and stay."
            });
        } else if kind {
            b.notes[0] = n + 1;
            b.steps.push(Step::Aura(1, 0xffc070));
            b.say(
                [
                    "The lid shifts a little. It wasn't expecting company.",
                    "One ember eye looks out through the weave.",
                    "It's listening. The lid lifts by the width of a finger.",
                    "It has noticed your lantern. It leans, very slightly, towards it.",
                    "It has almost let go. It's trying to remember what it was.",
                    "It lets go.",
                ][n.clamp(0, 5) as usize],
            );
            if b.notes[0] >= TURNS {
                b.set_sky(Weather::Clear);
                b.over = Some(Outcome::Won);
            }
        }
    },
    bond: |_, _, _| 0,
    gauge: |b| Some(("The lid".into(), b.notes[0] as f32 / TURNS as f32)),
    ..Trick::PLAIN
};

fn ended(g: &mut Game, b: &Battle) -> bool {
    if b.foe != Foe::Rare(LIT) {
        return false;
    }
    match b.over {
        Some(Outcome::Won) => {
            g.flags[LIT] = true;
            for k in &mut g.party {
                k.heal_full();
            }
            dawn(g);
        }
        Some(Outcome::Lost) => {
            g.go_home();
            g.say(
                "Your light gutters, and the dark in the basket pulls its lid shut again.\n\
                Somebody small carries you back to the hearth, complaining about the stairs. You haven't lost a \
                thing.\n\
                It isn't angry. It's only holding on. Next time, perhaps, just sit with it.",
            );
        }
        _ => g.say(
            "You step back. The lid snaps shut. It isn't going anywhere. It never has.\n\
            Ada: You'll try again, won't you? ...I would ask it myself, but I don't think it would believe me.",
        ),
    }
    true
}

/// It is calm, and the flag is set. What follows is only for looking at.
fn dawn(g: &mut Game) {
    g.say(
        "Nobody pulls the lid off. It just isn't needed any more.\n\
        At the bottom of the basket is an ember no bigger than a thumbnail. It looks at your lantern. It looks at \
        Ada. And it remembers that it's a light.\n\
        Ada: There you are. Oh, there you are. I never once looked. I was so afraid you'd have gone out.",
    );
    g.say(
        "Ada: All of them. Wilf! Mags, Orrin! Every lid in the place! NOW, please!\n\
        Below you, five hundred lids come off, one after another. It sounds like applause.",
    );
    g.ev.extend([Ev::Show(&DAWNING), Ev::Go(FARWICK, 15, 13, UP), Ev::Do(minding)]);
}

/// Who will mind it? Heard once, under the lamp, or from Ada later if the game was closed in between.
fn minding(g: &mut Game) {
    if g.story.farwick.did(MINDED) {
        return;
    }
    g.story.farwick.done |= MINDED;
    g.say(
        "Ada: Somebody will have to look after it, of course. Every single night, for years and years. Now, whoever \
        could we ask?\n\
        Nobody says anything. Wilf looks at you. You look at Wilf. Then everybody looks at Ada.\n\
        Ada: ...Oh. Oh dear. It's me, isn't it?",
    );
    g.say(
        "Ada: I've been sitting up in the dark for forty years. I may as well do it with the light on.\n\
        And the rest of you, go home. There isn't a lamp post on the isles that couldn't do with somebody. You'll be \
        terrible at it. You'll get better.\n\
        Have this, dear. Always carry a spare.",
    );
    g.ev.push_back(Ev::Give(BRIGHT, 5));
    g.autosave();
}

fn ada(g: &mut Game, _: (i32, i32)) {
    if !g.story.farwick.did(MINDED) {
        return minding(g);
    }
    if g.flags[REPLY] {
        return g.say(if g.flags[FRIEND] {
            "Ada: It writes to me, you know. Well, it scorches the corner of the page. I know what it means.\n\
            Have you eaten?"
        } else {
            "Ada: I've read it so often that it's coming apart at the folds. I'm keeping the pieces in the light.\n\
            I think somebody up in the lamp would like a word with you, dear. It's been watching your lantern all \
            morning."
        });
    }
    if g.flags[WATCH_WON] {
        return reply(g);
    }
    g.say(
        "Ada: Four minutes to sunset. I like to be early. Somebody might be looking.\n\
        I do wonder, now and then, what became of my letters. Forty-one of them, and I always put the right stamp \
        on. I expect they were lost.\n\
        Have you eaten?",
    );
}

/// The end of the story. Results first, as always.
fn reply(g: &mut Game) {
    g.flags[REPLY] = true;
    g.say(
        "You hold out an envelope. It's creased, and it smells of biscuits.\n\
        Ada: For me? Nobody writes to... \n\
        She reads the name on the back, and sits down on the step of the lamp.",
    );
    g.say(
        "'Dear Ada. I had every one of them. I read them all, and I put them in a biscuit tin, because I couldn't \
        bear to look at them and I couldn't bear to throw them away.\n\
        You asked when the light would be back. I ought to have written: when somebody goes up the stairs. I ought \
        to have gone up the stairs.\n\
        I was tired, and I thought that somebody else would do it. I've had forty years to find out that there isn't \
        a somebody else. There's only whoever is there.'",
    );
    g.say(
        "'I hear you have a lamp of your own now, and that you've never once been late. I'm not surprised. You \
        always did put the right stamp on.\n\
        I'm sorry, my love. It was a very good question. It deserved a better answer, and it deserved it on the \
        Tuesday.\n\
        Come to tea. Yours, Nana Tallow.'",
    );
    g.say(
        "Ada folds the letter along its folds. She looks at the lamp, and at the sea, and at the small white light \
        on the far side of it.\n\
        Ada: Forty-one. She kept all forty-one.\n\
        Ada: Wilf, dear, would you find me a pen? It's only manners. I owe her a letter.",
    );
    g.autosave();
}

fn along(g: &mut Game) {
    g.flags[FRIEND] = true;
    g.say(
        "Wickerlorn climbs down the post, one twig at a time. Behind it the lamp goes on burning. It knows how, \
        now.\n\
        Ada: Off you go, then. I won't tell you to be careful. You've been careful enough for anybody.",
    );
    if g.party.len() >= 6 {
        g.say("Your party is full, so Wickerlorn will be at the hearth lodge. Ask at any hearth to swap.");
    }
    g.ev.push_back(Ev::Join(WICKERLORN, 44));
    g.autosave();
}

fn wilf_home(g: &mut Game, _: (i32, i32)) {
    g.say(if g.flags[REPLY] {
        "Wilf: She asked me for a pen, and I HAD one. It's been a good week."
    } else {
        "Wilf: I'm Lamp Assistant. It isn't a promotion. There's only me and Ada, and she says I can't be promoted, \
        because I'm already somebody.\n\
        I sleep right under it. It's never off. It's NEVER OFF."
    });
}

fn skerry(g: &mut Game, _: (i32, i32)) {
    if !g.flags[MAREN] {
        return g.say(
            "Skerry: First boat back. Four families, two goats and a piano. I counted the heads. I'll always count \
            the heads.\n\
            There's a door in Saltspire that I ought to knock on, about somebody called Maren. I'll go. I'm just \
            waiting for the right tide.",
        );
    }
    g.story.bushel.done |= bushel::MAREN;
    if g.story.farwick.did(KNOCKED) {
        return g.say(
            "Skerry: Farwick to Saltspire and back, twice a week, whatever the weather. Well. Not whatever the \
            weather.\n\
            Maren says I fuss. She says it as if it were a nice thing to be told.",
        );
    }
    g.story.farwick.done |= KNOCKED;
    g.say(
        "Skerry: I knocked. I'd worked out a whole speech on the way over. Maren opened the door.\n\
        She looked at me for a bit, and then she said, 'You were right about the weather.'\n\
        ...That's all. That's the whole story. I've been laughing about it for three days, and I don't laugh.",
    );
    g.autosave();
}

/// Tibb, Sprake, Mags and Orrin in their new jobs.
fn tibb(g: &mut Game, _: (i32, i32)) {
    g.say(
        "Tibb: Lamp seven, full. Lamp eight, full, with a flicker over. I'm allowed to leave the flicker where it \
        is! It isn't anybody's! It's just LIGHT!\n\
        Oh, and I've been asked to a party. An actual one. I've weighed up what to bring, and I'm bringing a cake.",
    );
}

fn sprake(g: &mut Game, _: (i32, i32)) {
    g.say(
        "Sprake: Paid by the shine! You heard me. The shinier it is, the more they pay, and nobody can say it isn't \
        honest, because you can see your FACE in it.\n\
        ...I did the back as well. Nobody looks at the back. Don't tell anyone I did the back.",
    );
}

fn mags(g: &mut Game, _: (i32, i32)) {
    g.say(
        "Mags: Six lamp posts, all on the flat. Not ONE stair. I broke the first one, but I've stopped leaning on \
        them now.\n\
        The frogs keep a lookout. If one goes dim they shout until I get up. It's better than Orrin's forms.",
    );
}

fn orrin(g: &mut Game, _: (i32, i32)) {
    g.say(
        "Orrin: I'm labelling the lamp posts! 'ONE.' 'TWO.' It's a small village, so I thought I'd be done by \
        lunch.\n\
        Only, the book says Wickhollow paid for two. And I keep needing a 'THREE'. I've counted again. I'll count \
        again.",
    );
}

// ---------------------------------------------------------------- hooks
/// A at anything that isn't a person or a thing of its own.
fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    match (g.map, (x, y)) {
        (FARWICK, _) if g.tile(FARWICK, x, y) == 'h' => {
            g.say(if g.flags[LIT] {
                "The hearth in the house with no roof. There's a queue of kettles for it now. You and your kin rest \
                a while."
            } else {
                "The house around it lost its roof years ago, but the hearth is lit, and the ash is fresh. Somebody \
                has been keeping one fire going, in case anyone came back.\n\
                You and your kin rest a while."
            });
            g.ev.push_back(Ev::Heal);
            if !g.lodge.is_empty() || g.party.len() > 1 {
                g.ev.push_back(Ev::Ask(
                    "There's a kin lodge out at the back, dusty but dry. Would you like to visit it?".into(),
                    vec![Ev::Lodge],
                ));
            }
        }
        (FARWICK, _) if g.tile(FARWICK, x, y) == 'L' => g.say(if g.flags[LIT] {
            "A lamp post with a fresh coat of polish. It hums a little when you stand close."
        } else {
            "An old lamp post, cold and very clean."
        }),
        (GRANARY, LAST_DOOR) if !g.flags[DOOR_OPEN] => {
            g.say("The last door. It's locked. The keyhole has been polished by somebody very nervous.")
        }
        (GRANARY, _) if matches!(g.here(GRANARY, x, y), Some(Ent::Keeper(ADA, _))) && g.flags[ADA] => {
            g.say(
                "Ada: It's still in there. I've put the lid back on. I didn't know what else to do. I've never known \
                what else to do.\n\
                Will you sit with it? I'll warm the soup.",
            );
            g.ev.push_back(Ev::Ask("Stay, and open the basket again?".into(), vec![Ev::Do(lift)]));
        }
        (GRANARY, DARK)
            if !g.cleared[nooks::GRANARY_DARK] && !g.cut_off() && !(g.knows(SHINE) && g.helper(SHINE).is_ok()) =>
        {
            // Nobody to shine: there is a jar for that.
            g.ev.push_back(Ev::Ask(
                "The dark here is old and thick, and none of your kin can shine through it just now. But a jar with \
                a handle hangs on a nail: 'FOR EMERGENCIES. PLEASE SIGN.'\n\
                Sign for it?"
                    .into(),
                vec![Ev::Do(|g| {
                    g.cleared[nooks::GRANARY_DARK] = true;
                    g.synth.sfx(Sfx::Flicker);
                    g.say(
                        "Two names are on the list already. They both say 'Wilf'.\n\
                        You sign, and hold up the jar. It gives a small, polite glow. The dark shuffles its feet, \
                        and moves over.",
                    );
                    g.autosave();
                })],
            ));
        }
        (FOUNDRY, _) if g.flags[LIT] && g.m().raw(x, y) == '{' => {
            g.say("Skerry has loosened the lids on these. The fog inside is taking its time, but it's going.")
        }
        _ => return false,
    }
    true
}

const DARK: (i32, i32) = (10, 32);
const LAST_DOOR: (i32, i32) = (10, 6);
/// Whether the way through the store is found for good.
fn through(g: &Game) -> bool {
    g.story.farwick.did(LIDS) || g.flags[TIBB]
}

fn arrive(g: &mut Game) {
    if g.map == GRANARY {
        // Nobody wakes up in the dark: a save made among the jars goes on from in front of them.
        if !through(g) && g.y <= FAR_DOOR.1 {
            g.story.farwick.done |= LIDS;
        }
        let all = through(g);
        if !all && part(g.x, g.y).is_some() {
            (g.x, g.y) = (10, 25);
            (g.from, g.tail) = ((10, 25), (10, 25, g.dir));
        }
        let s = &mut g.story.farwick;
        (s.lids, s.glow) = if all { (Lids::ALL, [24; 10]) } else { (Lids::default(), [0; 10]) };
    }
    if (g.map, g.x, g.y) == (FARWICK, 1, 12) && !g.story.farwick.did(SEEN) {
        g.story.farwick.done |= SEEN;
        if !g.flags[LIT] {
            g.say(
                "No smoke, no voices, and no fog either. Even the Hush has nothing to do here.\n\
                Farwick. Somebody has swept the road.",
            );
        }
    }
}

fn step(g: &mut Game) -> bool {
    if g.map == GRANARY && (g.x, g.y) == FAR_DOOR && !through(g) {
        g.story.farwick.done |= LIDS;
        g.story.farwick.lids = Lids::ALL;
        g.synth.sfx(Sfx::Solve);
        g.toast = (150, "Every string goes slack!".into());
        g.autosave();
    }
    false
}

fn tick(g: &mut Game) {
    if g.map != GRANARY {
        return;
    }
    let s = &mut g.story.farwick;
    for p in 1..10 {
        let want = if s.lids.lit(p) { 24 } else { 0 };
        s.glow[p] += (want - s.glow[p]).signum() * 2;
    }
}

/// Walking up to the edge of the dark says why it stops you.
fn shove(g: &mut Game, x: i32, y: i32, _: u8) -> Option<bool> {
    let p = if g.map == GRANARY && !through(g) { part(x, y)? } else { return None };
    if g.story.farwick.lids.lit(p) {
        return None;
    }
    if g.toast.0 == 0 {
        g.synth.sfx(Sfx::Bump);
        g.toast = (90, format!("Part {p} is dark. Lift lid {p}."));
    }
    Some(false)
}

fn blocks(g: &Game, x: i32, y: i32) -> bool {
    g.map == GRANARY
        && ((x, y) == LAST_DOOR && !g.flags[DOOR_OPEN]
            || !through(g) && part(x, y).is_some_and(|p| !g.story.farwick.lids.lit(p)))
}

// ---------------------------------------------------------------- drawing. `c` works in real pixels here: 32 to a
// tile.
fn at_tile(c: &mut Canvas, x: i32, y: i32, f: impl FnOnce(&mut Canvas)) {
    let o = c.org;
    c.org = (o.0 + x * P, o.1 + y * P);
    f(c);
    c.org = o;
}

/// A big store jar. The lid hangs on its string, up or down.
fn crock(c: &mut Canvas, open: bool, t: i32) {
    c.ellipse(8, 14, 8, 2, INK, 0.3);
    if open {
        c.ellipse(8, 5, 13, 13, 0xffe08a, 0.20 + 0.04 * (t as f32 * 0.07).sin());
    }
    c.rounded(3, -2, 26, 32, 8, INK);
    c.rounded(5, 0, 22, 28, 7, if open { 0xffd870 } else { 0x55608a });
    if open {
        c.rounded(10, 6 + t / 20 % 2, 12, 14, 6, 0xfffbe0);
    } else {
        c.rounded(11, 12, 10, 9, 4, 0x8a8a78);
    }
    c.fine(8, 3, 2, 18, 0xf0f4ff);
    let up = if open { 14 } else { 0 };
    c.fine(15, -46, 2, 38 - up, 0xc0a880);
    c.fine(5, -7 - up, 22, 7, INK);
    c.fine(6, -6 - up, 20, 5, 0x9a6440);
    c.fine(6, -6 - up, 20, 1, 0xd8a070);
    c.fine(13, -10 - up, 6, 4, INK);
    c.fine(14, -9 - up, 4, 3, 0xd8a070);
}

fn tags(c: &mut Canvas, up: usize, down: usize) {
    for (x, n, k) in [(0, up, 0xffc84a), (17, down, 0x86b4f0)] {
        c.fine(x, 17, 15, 17, INK);
        c.fine(x + 1, 18, 13, 15, k);
        c.fine(x + 1, 18, 13, 1, 0xffffff);
        let o = c.org;
        c.org = (o.0 + x, o.1);
        c.text_flat(4, 9, &n.to_string(), INK);
        c.org.0 += 1;
        c.text_flat(4, 9, &n.to_string(), INK);
        c.org = o;
    }
}

fn lever(c: &mut Canvas, down: bool) {
    c.ellipse(8, 14, 6, 2, INK, 0.3);
    c.rounded(7, 16, 18, 14, 3, INK);
    c.rounded(8, 17, 16, 11, 2, 0x6a7890);
    c.fine(8, 17, 16, 2, 0xa8b4c8);
    for i in 0..18 {
        let x = 15 + if down { i / 2 } else { -i / 2 };
        c.fine(x - 1, 18 - i, 5, 2, INK);
        c.fine(x, 18 - i, 3, 2, 0xc8a058);
    }
    let x = if down { 21 } else { 4 };
    c.rounded(x, -6, 10, 10, 5, INK);
    c.rounded(x + 1, -5, 8, 8, 4, 0xd0584a);
}

fn paper(c: &mut Canvas) {
    c.fine(3, -12, 26, 40, INK);
    c.fine(4, -11, 24, 38, 0x8a5a40);
    c.fine(7, -8, 18, 28, 0xfdf3e0);
    for i in 0..7 {
        c.fine(9, -4 + i * 3, 14 - i % 3 * 3, 1, if i == 0 { 0x5a4a60 } else { 0x8a7fa0 });
    }
}

fn rack(c: &mut Canvas, at: (i32, i32), t: i32, empty: bool) {
    c.fine(0, -24, 32, 55, INK);
    c.fine(1, -23, 30, 53, 0x7a5040);
    c.fine(3, -21, 26, 49, 0x33243a);
    for r in 0..2 {
        for i in 0..2 {
            let h = hash(at.0 * 2 + i, at.1 + r) as i32 & 7;
            let cold = !empty && h > 4;
            bushel::jar(c, 5 + i * 6, -3 + r * 13, if empty || cold { 0 } else { h + 1 }, cold, t + h * 7);
        }
        c.fine(2, 3 + r * 26, 28, 3, 0xa87450);
    }
}

fn ledgers(c: &mut Canvas) {
    c.fine(0, 6, 32, 25, INK);
    c.fine(1, 7, 30, 13, 0xc88d58);
    c.fine(1, 7, 30, 2, 0xecc08c);
    c.fine(1, 20, 30, 10, 0xa0683f);
    for (i, k) in [0x4a7fc0, 0xc65a45, 0x5fa060, 0xe0b050].into_iter().enumerate() {
        let y = 3 - i as i32 * 5;
        let d = [0, 2, -1, 1][i];
        c.fine(3 + d, y, 18, 6, INK);
        c.fine(4 + d, y + 1, 16, 4, k);
        c.fine(17 + d, y + 1, 3, 4, 0xfdf3e0);
    }
    c.fine(23, 9, 6, 7, INK);
    c.fine(24, 10, 4, 5, 0x3a3460);
    c.fine(27, -1, 2, 11, 0xf0f0f0);
}

fn suitcase(c: &mut Canvas, empty: bool) {
    c.ellipse(8, 14, 9, 2, INK, 0.3);
    c.rounded(0, -4, 32, 16, 3, INK);
    c.rounded(1, -3, 30, 14, 2, 0x7a3f4a);
    c.fine(3, -1, 26, 10, 0x4a2a38);
    if !empty {
        for i in 0..4 {
            c.ellipse(3 + i * 3, 4, 4, 4, 0xffe08a, 0.2);
            bushel::jar(c, 3 + i * 3, 4 - i % 2, 5, false, i * 9);
        }
    }
    c.rounded(0, 11, 32, 18, 3, INK);
    c.rounded(1, 12, 30, 15, 2, 0xa8505a);
    c.fine(1, 12, 30, 2, 0xd8808a);
    for x in [6, 23] {
        c.fine(x, 11, 4, 8, INK);
        c.fine(x + 1, 12, 2, 6, 0xe0b030);
    }
}

/// Planks over a front door, or a lantern beside it once people are back. The house is drawn with the ground.
fn boards(c: &mut Canvas, home: bool) {
    if home {
        c.fine(-9, -12, 2, 10, INK);
        c.ellipse(-4, -1, 7, 7, 0xffd070, 0.25);
        c.rounded(-13, -4, 10, 13, 4, INK);
        c.rounded(-11, -2, 6, 9, 3, 0xffe08a);
        return;
    }
    c.fine(1, -18, 30, 48, 0x2f2434);
    for (y, l) in [(-13, 2), (1, -2), (15, 1)] {
        for x in 0..36 {
            let yy = y + x * l / 18;
            c.fine(x - 2, yy - 1, 1, 10, INK);
            c.fine(x - 2, yy, 1, 8, if x % 13 == 5 { 0x5a4038 } else { 0xa07a58 });
            c.fine(x - 2, yy, 1, 2, 0xc8a078);
        }
    }
}

fn letterbox(c: &mut Canvas, full: bool) {
    c.ellipse(8, 14, 5, 2, INK, 0.3);
    c.fine(13, 6, 6, 24, INK);
    c.fine(14, 6, 4, 23, 0x7a5040);
    if full {
        c.fine(8, -20, 16, 12, INK);
        c.fine(9, -19, 14, 10, 0xfdf3e0);
        for i in 0..3 {
            c.fine(17 - i * 4, -18, 3, 3, [0xc65a45, 0x4a7fc0, 0x5fa060][i as usize]);
        }
    }
    c.rounded(4, -12, 24, 21, 6, INK);
    c.rounded(5, -11, 22, 18, 5, 0xc65a45);
    c.rounded(6, -11, 20, 5, 3, 0xe88a70);
    c.fine(9, -4, 14, 3, INK);
    for i in 0..5 {
        c.fine(9 + i * 3, 1, 1, 4, 0xfdf3e0);
    }
}

/// The village lamp, three tiles tall, with somebody in it for a while.
fn lamp(c: &mut Canvas, lit: bool, home: bool, t: i32) {
    c.ellipse(8, 14, 12, 3, INK, 0.35);
    if lit {
        let k = 0.03 * (t as f32 * 0.05).sin();
        c.ellipse(8, -28, 42, 36, 0xffd880, 0.12 + k);
        c.ellipse(8, -28, 22, 20, 0xffe8a0, 0.20 + k);
    }
    c.rounded(0, 18, 32, 13, 4, INK);
    c.rounded(1, 19, 30, 10, 3, 0x9a90a8);
    c.fine(3, 19, 26, 2, 0xc8c0d4);
    c.rounded(6, 9, 20, 12, 3, INK);
    c.rounded(7, 10, 18, 10, 2, 0x8a8098);
    c.fine(12, -36, 8, 48, INK);
    c.fine(13, -36, 6, 47, 0x6a5a88);
    c.fine(14, -36, 2, 47, 0x9a8ab8);
    for y in [-10, -30] {
        c.fine(10, y, 12, 4, INK);
        c.fine(11, y + 1, 10, 2, 0xc8a058);
    }
    c.fine(4, -40, 24, 5, INK);
    c.fine(5, -39, 22, 3, 0xc8a058);
    c.rounded(1, -76, 30, 38, 7, INK);
    c.rounded(3, -74, 26, 34, 6, if lit { 0xffc85a } else { 0x4a5478 });
    if lit {
        c.rounded(7, -68, 18, 26, 8, 0xffeaa0);
    }
    if home {
        // A small round basket with its lid pushed back, looking out.
        c.rounded(7, -58, 18, 16, 6, INK);
        c.rounded(8, -57, 16, 14, 5, 0xb98a50);
        for i in 0..3 {
            c.fine(9, -53 + i * 4, 14, 1, 0x8a5f3c);
        }
        c.fine(6, -61, 20, 4, INK);
        c.fine(7, -60, 18, 2, 0xd8b070);
        if t / 8 % 24 != 0 {
            c.rounded(12, -55, 8, 7, 3, INK);
            c.rounded(13, -54, 6, 5, 2, 0xff9a30);
            c.fine(15, -53, 2, 3, 0xfff6c0);
        }
    } else if lit {
        c.rounded(12, -60, 8, 14, 4, 0xfffdf0);
    }
    c.fine(6, -72, 2, 26, if lit { 0xffffff } else { 0x9aa6c8 });
    c.fine(15, -74, 2, 6, 0xc8a058);
    for i in 0..9 {
        c.fine(1 + i * 2 - 2, -78 - i, 34 - i * 4, 2, if i == 0 { INK } else { 0x5a4a78 });
    }
    c.fine(13, -90, 6, 6, INK);
    c.fine(14, -89, 4, 4, 0xc8a058);
}

fn chair(c: &mut Canvas) {
    c.ellipse(8, 14, 6, 2, INK, 0.3);
    for x in [6, 22] {
        c.fine(x, -4, 5, 33, INK);
        c.fine(x + 1, -3, 3, 31, 0xa87450);
    }
    for y in [-2, 5] {
        c.fine(8, y, 18, 5, INK);
        c.fine(8, y + 1, 18, 3, 0xc88d58);
    }
    c.fine(5, 14, 23, 7, INK);
    c.fine(6, 15, 21, 5, 0xd8a068);
    c.fine(6, 15, 21, 1, 0xf0cfa4);
}

fn boat(c: &mut Canvas, t: i32) {
    let b = t / 40 % 2;
    c.ellipse(20, 12, 24, 4, 0x2f5f95, 0.5);
    for i in 0..20 {
        let w = 44 - i * i / 14;
        c.fine(
            40 - w,
            2 + b + i,
            w * 2,
            1,
            if i == 19 {
                INK
            } else if i < 4 {
                0x7fb0d0
            } else {
                0x4a86b4
            },
        );
        c.fine(40 - w - 1, 2 + b + i, 2, 1, INK);
        c.fine(40 + w - 1, 2 + b + i, 2, 1, INK);
    }
    c.fine(-5, -1 + b, 90, 5, INK);
    c.fine(-4, b, 88, 3, 0xe8dcd0);
    for x in [14, 50] {
        c.fine(x, -3 + b, 14, 4, INK);
        c.fine(x + 1, -2 + b, 12, 2, 0xa87450);
    }
}

/// Fog that has nothing left to do, drifting about before the lamp is lit.
fn paint(g: &Game, c: &mut Canvas, t: i32) {
    if g.map != FARWICK || g.flags[LIT] {
        return;
    }
    for i in 0..9 {
        let h = hash(i, 77) as i32;
        let (x, y) = ((h % 480 + t / 5) % 520 - 20, 24 + i * 38 + (h >> 9) % 20);
        c.ellipse(x, y, 34 + h % 14, 8, 0xb8c0dc, 0.09);
        c.ellipse(x + 12, y + 3, 20, 6, 0xd0d6ec, 0.08);
    }
}

/// The dark parts of the store, and the last door.
fn floor(g: &Game, c: &mut Canvas, t: i32) {
    if g.map != GRANARY {
        return;
    }
    let s = &g.story.farwick;
    let solved = through(g);
    for p in 1..10usize {
        let (x, y) = (4 + (p as i32 - 1) % 3 * 4, 22 - (p as i32 - 1) / 3 * 3);
        let lit = if solved { 24 } else { s.glow[p] };
        at_tile(c, x, y, |c| {
            if lit < 24 {
                let k = ((24 - lit) * 236 / 24) as u32;
                for yy in 0..P * 3 {
                    for xx in 0..P * 4 {
                        c.blend_dot(xx, yy, 0x130e28, k);
                    }
                }
            }
            if lit > 0 && !g.flags[LIT] {
                c.ellipse(32, 22, 26, 18, 0xffe08a, 0.10 * lit as f32 / 24.0 + 0.01 * (t as f32 * 0.05).sin());
            }
            c.text_big(45, 16, &p.to_string(), 2, mix(0x6a6296, 0xfff0c0, lit as f32 / 24.0));
            // Chalk lines between the parts.
            for i in 0..8 {
                c.fine(i * 16 + 4, 0, 8, 1, 0xb8a890);
            }
            for i in 0..6 {
                c.fine(0, i * 16 + 4, 1, 8, 0xb8a890);
            }
        });
    }
    if !g.flags[DOOR_OPEN] {
        at_tile(c, LAST_DOOR.0, LAST_DOOR.1, |c| {
            c.fine(0, 0, 32, 32, INK);
            for i in 0..4 {
                c.fine(1 + i * 8, 1, 7, 29, if i % 2 == 0 { 0x6a4a6a } else { 0x7a567a });
            }
            for y in [5, 22] {
                c.fine(1, y, 30, 4, 0x4a4458);
                c.fine(1, y, 30, 1, 0x9a94ac);
            }
            c.rounded(21, 12, 8, 9, 3, INK);
            c.rounded(22, 13, 6, 7, 2, 0xe0b030);
            c.fine(24, 15, 2, 3, INK);
        });
    }
}

/// Farwick lights up: the lamp, then the windows, then every light that was ever put away goes home over the sea.
static DAWNING: Show = Show { draw: dawning, len: 760, tune: Some(Tune::Dawn) };
/// The closing scene, for the picture gallery.
pub fn dawn_for_pictures() -> &'static Show {
    &DAWNING
}

fn dawning(g: &mut Game, t: i32) {
    let k = |from: i32, len: i32| ((t - from) as f32 / len as f32).clamp(0.0, 1.0);
    let warm = k(130, 170);
    let who = [(look::ADA, 292, 0usize), (bushel::LOOK_WILF, 352, 2), (look::HERO, 262, 2)]
        .map(|(l, x, d)| (g.figure(l)[d][0].clone(), x));
    let c = &mut g.cv;
    c.org = (0, 0);
    for y in 0..300 {
        let f = y as f32 / 300.0;
        c.fine(0, y, PW, 1, mix(mix(0x141034, 0x2c2858, f), mix(0x2a2460, 0xf09a78, f), warm * 0.8));
    }
    for i in 0..70 {
        let h = hash(i, 3) as i32;
        let (x, y) = (h % 640, (h >> 10) % 220);
        if (h >> 5) % 3 != t / 30 % 3 {
            c.fine(x, y, 2, 2, mix(0x8a88b8, 0xfff6d8, warm));
        }
    }

    // The sea, and the one light on the far side of it.
    for y in 300..350 {
        c.fine(
            0,
            y,
            PW,
            1,
            mix(mix(0x1c2450, 0x4a5a98, warm), 0xffc890, warm * 0.25 * ((y * 7 + t / 6) % 11 < 3) as i32 as f32),
        );
    }
    c.fine(566, 286, 5, 14, INK);
    let b = 0.5 + 0.5 * (t as f32 * 0.04).sin();
    c.ellipse(284, 142, 4 + (b * 5.0) as i32, 4, 0xfffbe0, 0.35 + 0.4 * b);
    c.fine(566, 282, 5, 5, 0xfffbe0);
    let ground = mix(0x2a2648, 0x6a5a8c, warm);
    for y in 340..PH {
        c.fine(0, y, PW, 1, mix(ground, INK, (y - 340) as f32 / 500.0));
    }

    // The village, one window at a time.
    for (i, (x, w, h, roof)) in [
        (18, 96, 60, 0x5f8a9a),
        (128, 84, 50, 0xa8606a),
        (420, 100, 62, 0x6a7fb8),
        (536, 88, 54, 0xb8806a),
        (74, 110, 70, 0x7a6aa0),
        (470, 116, 72, 0x5f9a80),
    ]
    .into_iter()
    .enumerate()
    {
        let base = 352 + (i as i32 / 4) * 46;
        let on = k(190 + i as i32 * 36, 24);
        let tone = |c: u32| mix(mix(0x2a2744, c, 0.12), c, warm.min(0.35 + on * 0.65));
        c.fine(x - 2, base - h - 2, w + 4, h + 4, INK);
        c.fine(x, base - h, w, h, tone(0xe8dcc8));
        for r in 0..34 {
            let z = r * (w / 2 + 6) / 34;
            c.fine(x + w / 2 - z - 3, base - h - 34 + r, z * 2 + 6, 1, INK);
            c.fine(
                x + w / 2 - z,
                base - h - 34 + r,
                z * 2,
                1,
                if r % 7 == 6 { tone(mix(roof, INK, 0.25)) } else { tone(roof) },
            );
        }
        c.fine(x + w / 2 - 9, base - 34, 18, 34, INK);
        c.fine(x + w / 2 - 7, base - 32, 14, 32, tone(0x7a5040));
        for wx in [x + 12, x + w - 30] {
            if on > 0.0 {
                c.ellipse((wx + 9) / 2, (base - h / 2 - 4) / 2, 14, 12, 0xffd070, 0.25 * on);
            }
            c.fine(wx - 2, base - h / 2 - 14, 22, 22, INK);
            c.fine(wx, base - h / 2 - 12, 18, 18, mix(0x35335a, 0xffdf88, on));
            c.fine(wx + 8, base - h / 2 - 12, 2, 18, INK);
        }
    }

    // Everything that was in the jars.
    if t > 300 {
        for i in 0..150 {
            let h = hash(i, 19) as i32 & 0xffffff;
            let (h2, a) = (hash(i, 40) as i32 & 0xffff, t - 300 - (hash(i, 41) % 200) as i32);
            if a <= 0 {
                continue;
            }
            let f = a as f32;
            let (x, y) = (
                320.0
                    + ((h >> 3) % 90 - 45) as f32
                    + f * (h2 % 200 - 100) as f32 / 90.0
                    + (f * 0.05 + i as f32).sin() * 9.0,
                400.0 - f * (1.0 + (h >> 6 & 7) as f32 * 0.09),
            );
            let col = [0xfff0b0, 0xd8ffb8, 0xffd090, 0xe0f4ff][h as usize & 3];
            if y > -10.0 {
                c.ellipse(x as i32 / 2, y as i32 / 2, 4, 4, col, 0.22);
                c.rounded(x as i32 - 2, y as i32 - 2, 5, 5, 2, col);
            }
        }
    }
    let glow = k(70, 90);
    if glow > 0.0 {
        for i in 1..9 {
            let r = (i * i * 2 + 14) as f32 * glow;
            c.ellipse(160, 150, r as i32, (r * 0.86) as i32, 0xffd880, 0.055 * glow);
        }
    }
    let o = c.org;
    c.org = (304, 374);
    lamp(c, t > 70, t > 70, t);
    c.org = o;
    for (s, x) in &who {
        c.ellipse(x / 2 + 4, 209, 7, 2, INK, 0.3);
        c.blit(s, x / 2 - s.w / 4 + 4, 211 - s.h / 2, false);
    }
    if t < 24 {
        c.fade(0x0a0820, 1.0 - t as f32 / 24.0);
    }
    if t > 520 {
        c.panel(20, 8, 280, 40);
        c.text_center(160, 15, "For the first time in forty years,", CREAM);
        c.text_center(160, 30, "Farwick has a light in the window.", AMBER);
    }
}

// ---------------------------------------------------------------- everything
use Ent::{Actor, If, Keeper as K, Mist, Nook, Npc, Shop, Sign, Thing as It, Warp};

/// The road to Farwick is clear.
const OPEN: When = When::after(&[F_END, SKERRY_AGAIN, SPRAKE_FIRST, CORRIE_FLATS]);
const HUSHED: When = When::before(&[LIT]);
const HOME: When = When::after(&[LIT]);
pub static FEATURE: Feature = Feature {
    maps: &[
        Map {
            name: "Farwick",
            biome: Biome::Star,
            tune: Tune::Night,
            roof: 0x6f86b8,
            lit_by: LIT,
            dark: false,
            wild: &[],
            lvls: (0, 0),
            rows: &[
                "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
                "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
                "TTTTg,.TTT.RRRRRRR.TTTTTTTTTTT",
                "TTT.,i.TT..RRRRRRR..TTRRRRRTTT",
                "TTT....TT,.RRRRRRR.,..RRRRRTTT",
                "TTTTTdTTT..WwWwWwW....WwWwWTTT",
                "TT........,WwWDWwW.,..WwbwwTTT",
                "TT.||hh||..L..:.......L.:..~~~",
                "TT.__rr__.....:.......:::..~~~",
                "TT,__rr__,....:..,....:...~~~~",
                "TT.._:_..,.::::::::...:C..~~~~",
                "TT....:.S..::::E::::::::..~~~~",
                "1::::::::::::::A::::::::====~~",
                "1::::::::::::2::::::::::==K=~~",
                "TT,...:...M:::::::......Y~~~~~",
                "TT.........::::::.,.....~~~~~~",
                "TT.RRRRR...:.L.:...RRRRR~~~~~~",
                "TT.RRRRR.,.:...:.Q.RRRRR~~~~~~",
                "TT.WwWwW...:..,:...WwWwW~~~~~~",
                "TT.WwbwW...:...:...Wwbww~~~~~~",
                "TT,H.:::::::...::::::.,.~~~~~~",
                "TTT....,...Z..,.....,..~~~~~~~",
                "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
            ],
            ents: &[
                ('1', ':', Warp(STAR, '>', LEFT)),
                ('D', 'D', Warp(GRANARY, '1', UP)),
                ('d', '.', Nook(nooks::FARWICK_HEDGE, skills::Thing::Snag(PRUNE))),
                (
                    'g',
                    '.',
                    Nook(nooks::FARWICK_BOX, skills::Thing::Find(&[Prize::Item(DAYHEART, 1), Prize::Item(HONEY, 3)])),
                ),
                (
                    'i',
                    '.',
                    Nook(nooks::FARWICK_JAR, skills::Thing::Find(&[Prize::Item(EMBERSEED, 3), Prize::Item(DEW, 5)])),
                ),
                ('b', 'w', It(&BOARDS)),
                ('E', ':', It(&LAMP)),
                ('M', '.', It(&POST)),
                ('C', '.', It(&CHAIR)),
                ('Y', '~', It(&BOAT)),
                (
                    'S',
                    '.',
                    Sign(
                        "FARWICK\n\
                        The number of people living here has been painted over a great many times. The last number \
                        is a one.",
                    ),
                ),
                ('A', ':', If(HOME, ':', &Actor(look::ADA, DOWN, ada))),
                ('2', ':', If(HOME, ':', &Actor(bushel::LOOK_WILF, UP, wilf_home))),
                ('K', '=', If(HOME, '=', &Actor(look::SKERRY, UP, skerry))),
                ('Q', '.', If(HOME, '.', &Shop(look::MOSS))),
                (
                    'Z',
                    '.',
                    If(
                        HOME,
                        '.',
                        &Npc(
                            look::KEEPER,
                            UP,
                            &[
                                (
                                    F_ALWAYS,
                                    "I was seven when we left. I've told my children about this road so often that \
                                    they knew the way from the jetty.\n\
                                    It's shorter than I said.",
                                ),
                                (
                                    REPLY,
                                    "Ada read us the letter, under the lamp. Nobody spoke for a bit. Then the goat \
                                    ate the envelope.",
                                ),
                            ],
                        ),
                    ),
                ),
                (
                    'H',
                    '.',
                    If(
                        HOME,
                        '.',
                        &Npc(
                            look::ROSE,
                            RIGHT,
                            &[
                                (
                                    F_ALWAYS,
                                    "We're having our old house back! It's got a tree in it. We're keeping the tree.",
                                ),
                                (
                                    REPLY,
                                    "I can see the lamp from my bed. Mum says it's so that boats don't bump into us. \
                                    I think it's so that we know we're here.",
                                ),
                            ],
                        ),
                    ),
                ),
            ],
        },
        Map {
            name: "The Granary",
            biome: Biome::Indoor,
            tune: Tune::Hush,
            roof: 0,
            lit_by: F_ALWAYS,
            dark: false,
            wild: &[],
            lvls: (0, 0),
            rows: &[
                "|||||||||||||||||||||",
                "|||||jjjjjjjjjjj|||||",
                "|||||___________|||||",
                "|||||l__l_A_l__l|||||",
                "|||||___________|||||",
                "|||||_____r_____|||||",
                "||||||||||_||||||||||",
                "|||||jj__W_____j|||||",
                "|||||_____S____j|||||",
                "|||||_________sj|||||",
                "|||||j_________j|||||",
                "||||||||||_||||||||||",
                "|||||jj_______tt|||||",
                "|||||j____T____j|||||",
                "|||||B_________B|||||",
                "||||||||||_||||||||||",
                "||||____________|||||",
                "||||_________J__|||||",
                "||||____________|||||",
                "||||____________|||||",
                "||||_J_______J__|||||",
                "||||____________|||||",
                "||||____________|||||",
                "||||_J___J___J__|||||",
                "||||____________|||||",
                "||||____________|||||",
                "||||_J_N____V_J_|||||",
                "||||||||||_||||||||||",
                "|||||jj_____jjjj|||||",
                "|||||___________|||||",
                "|||||B_________B|||||",
                "|||||j______O__j|||||",
                "||||||||||X||||||||||",
                "|||||jjj_____jjj|||||",
                "|||||jjjM____njj|||||",
                "||||||||||_||||||||||",
                "||||||||||_||||||||||",
                "||||||||||1||||||||||",
            ],
            ents: &[
                ('1', 'x', Warp(FARWICK, 'D', DOWN)),
                ('M', '_', If(HUSHED, '_', &K(MAGS, RIGHT))),
                ('O', '_', If(HUSHED, '_', &K(ORRIN, LEFT))),
                ('T', '_', If(HUSHED, '_', &K(TIBB, DOWN))),
                ('S', '_', If(HUSHED, '_', &K(SPRAKE, DOWN))),
                ('A', '_', If(HUSHED, '_', &K(ADA, DOWN))),
                ('W', '_', If(HUSHED, '_', &Actor(bushel::LOOK_WILF, DOWN, wilf))),
                ('X', '_', Nook(nooks::GRANARY_DARK, skills::Thing::Snag(SHINE))),
                ('J', '_', It(&JAR)),
                ('V', '_', It(&LEVERS)),
                ('N', '_', It(&RULES)),
                ('n', '_', It(&NOTICE)),
                ('j', '_', It(&RACK)),
                ('B', '_', It(&BARREL)),
                ('t', '_', It(&BOOKS)),
                ('s', '_', It(&CASE)),
                ('l', '_', It(&OLDEST)),
            ],
        },
    ],
    patches: &[
        Patch::Add(
            STAR,
            &[(34, 12)],
            '<',
            ':',
            Mist(
                OPEN,
                "A narrow path, and a bank of fog as solid as a wall. A little basket is chalked on the nearest \
                tree.\n\
                It's waiting for a light from the far side of the sea, and for everyone who knows this road to have \
                told you all of it.",
            ),
        ),
        Patch::Add(STAR, &[(33, 11)], '?', '.', It(&STONES)),
        Patch::Add(STAR, &[(35, 12)], '>', ':', If(OPEN, 'T', &Warp(FARWICK, '1', RIGHT))),
        // Those who moved into the Granary have left their old posts, and what they still had to settle is settled
        // there.
        Patch::Swap(COOPERAGE, 'M', If(When::before(&[SKERRY_AGAIN]), '_', &K(MAGS_FIRST, UP))),
        Patch::Swap(COOPERAGE, 'O', If(When::before(&[SKERRY_AGAIN]), '_', &K(ORRIN_FIRST, UP))),
        Patch::Swap(COOPERAGE, 'T', If(When::before(&[SKERRY_AGAIN]), '_', &K(225, DOWN))),
        Patch::Swap(RIME, '(', If(When::after(&[SKERRY]).until(&[DOOR_OPEN]), '.', &K(WILF_AGAIN, UP))),
        Patch::Swap(CIDER, ')', If(When::after(&[SKERRY]).until(&[CORRIE_LANDING, MAGS]), '.', &K(SPRAKE_FIRST, DOWN))),
        Patch::Swap(FOUNDRY, ')', If(When::after(&[SKERRY]).until(&[LIT]), '.', &K(SKERRY_AGAIN, DOWN))),
        // Everybody goes home, and minds a lamp.
        Patch::Add(LOW, &[(10, 6)], '<', '.', If(HOME, '.', &Actor(look::TIBB, RIGHT, tibb))),
        Patch::Add(KILN, &[(11, 5)], '<', '.', If(HOME, '.', &Actor(look::SPRAKE, RIGHT, sprake))),
        Patch::Add(MOSS, &[(15, 7)], '<', '.', If(HOME, '.', &Actor(bushel::LOOK_MAGS, RIGHT, mags))),
        Patch::Add(WICK, &[(13, 5)], '<', '.', If(HOME, '.', &Actor(bushel::LOOK_ORRIN, RIGHT, orrin))),
    ],
    duels: DUELS,
    gates: &[Gate {
        keeper: SPRAKE,
        when: When::after(&[TIBB]),
        text: "I'm not here. You're not here. Tibb isn't here either, if he asks.",
    }],
    lines: &[
        // The rest of the Bushel have found a lamp wherever they were standing.
        Line {
            map: CELLAR,
            mark: 'B',
            when: HOME,
            text: "I'm still on lookout, but for boats now. I hang a lamp in the cave mouth, and they wave. I wave \
                back.\n\
                Being seen is much nicer than looking out.",
        },
        Line {
            map: CELLAR,
            mark: 'L',
            when: HOME,
            text: "I took the whole measure off the shelf and gave it back to the shore. All at once. No shares.\n\
                Then I went and told Gran. She stood up to hear it.",
        },
        Line {
            map: CIDER,
            mark: '(',
            when: HOME,
            text: "I mind the orchard lamps now. There's a queue some evenings, just to look. It's free. I'm VERY \
                firm about that.",
        },
        Line {
            map: FOUNDRY,
            mark: '(',
            when: HOME,
            text: "Five hundred lids, and nobody wants them! So I'm turning them into reflectors. You put one behind \
                a lamp and it goes twice as far.\n\
                They're hot, though. I checked.",
        },
        Line {
            map: ASH,
            mark: '(',
            when: HOME,
            text: "I look after the lamp on the crater path. A proper lamp, with a proper handle. I haven't been \
                singed for days.\n\
                I miss it a bit.",
        },
        // People who had something to do with it all along.
        Line {
            map: LOW,
            mark: '6',
            when: HOME,
            text: "I told you that folk out here never lost their lights. That wasn't true, was it? There was \
                Farwick. We all knew. We just never said it.\n\
                I rowed over with some lamp oil. It's not much. It's forty years late.",
        },
        Line {
            map: STAR,
            mark: 'C',
            when: When::after(&[LIT]),
            text: "A boat came round the point, and the woman rowing it couldn't look at me. So I got in.\n\
                I'm going home for a while. The stars will keep. They've been very patient so far.",
        },
        Line {
            map: SALT,
            mark: '4',
            when: When::after(&[MARLO, MAREN, LIT]),
            text: "Maren's asleep upstairs, and Skerry's asleep in a chair with her boots on, and I'm standing up \
                here with a lamp that nobody needs to be guided by tonight.\n\
                I've lit it anyway. I'll always light it.",
        },
        Line {
            map: LODGE,
            mark: '2',
            when: When::after(&[LIT]).until(&[WATCH_WON]),
            text: "Farwick? You've been to Farwick? ...And there was a girl there. Ada Farthing.\n\
                I need to sit down, love. No, I am sitting down. There's a biscuit tin on the top shelf that I ought \
                to tell you about. Not today. When you've seen the stairs I came down.",
        },
        Line {
            map: LODGE,
            mark: '2',
            when: When::after(&[LIT, WATCH_WON]).until(&[REPLY]),
            text: "You've still got my letter, love? It's for Ada. It took me forty years to write, so don't leave \
                it in a coat.\n\
                Past Starfall, down the narrow path. She'll be under the lamp.",
        },
        Line {
            map: LODGE,
            mark: '2',
            when: When::after(&[REPLY]),
            text: "She wrote back! Number forty-two! It's eleven pages long, and it's mostly about a goat.\n\
                She's coming to tea on Tuesday. I've baked everything I know how to bake.",
        },
    ],
    tricks: &[BASKET],
    arrive,
    step,
    tick,
    poke,
    shove,
    blocks,
    floor,
    paint,
    ended,
    save: |g| {
        if g.story.farwick.done > 0 {
            format!("farwick {}\n", g.story.farwick.done)
        } else {
            String::new()
        }
    },
    load: |g, k, n| {
        if let ("farwick", Some(v)) = (k, n.first()) {
            g.story.farwick.done = (*v).clamp(0, 255) as u8;
        }
    },
    ..Feature::PLAIN
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Kin, Rng};
    use crate::game::Pad;
    use std::collections::{HashMap, HashSet, VecDeque};

    const BTN: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];
    /// Has crumbled, shone and pruned before.
    const ABLE: &[u16] = &[5, 19, 11];
    /// Suits nothing at all.
    const DUFFER: &[u16] = &[4];
    /// Everything that has happened by the time the fog lifts.
    const READY: &[usize] = &[
        F_START,
        F_BEACON,
        F_BEACON + 1,
        F_BEACON + 2,
        F_END,
        8,
        213,
        214,
        215,
        218,
        225,
        226,
        227,
        228,
        CORRIE_FLATS,
    ];
    const BEATEN: &[usize] = &[MAGS, ORRIN, TIBB, SPRAKE, DOOR_OPEN, ADA];

    fn resume(s: &str) -> Game {
        let mut g = Game::new(9, Some(&format!("{s}\ncorrie 1\n")));
        assert!(g.has_save(), "refused: {s}");
        g.drawing = false;
        press(&mut g, Pad::A);
        run(&mut g, 0, 40);
        g
    }

    fn save_at(g: &Game, map: usize, x: i32, y: i32, d: u8) -> String {
        g.to_save()
            .lines()
            .map(|l| if l.starts_with("pos") { format!("pos {map} {x} {y} {d}") } else { l.into() })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn at(map: usize, x: i32, y: i32, d: u8, team: &[u16], flags: &[&[usize]], done: u8) -> Game {
        let mut g = Game::new(9, None);
        g.party = team.iter().map(|s| Kin::new(*s, 44)).collect();
        for f in flags.concat() {
            g.flags[f] = true;
        }
        g.coins = 1000;
        g.story.farwick.done = done;
        resume(&save_at(&g, map, x, y, d))
    }

    fn run(g: &mut Game, b: u16, n: i32) {
        for _ in 0..n {
            g.tick(b);
        }
    }

    fn press(g: &mut Game, b: u16) {
        g.tick(b);
        g.tick(0);
    }

    /// Reads on and says yes until the world is quiet. Wins any battle, and returns whom against.
    fn read(g: &mut Game) -> Vec<Foe> {
        let mut met = vec![];
        for _ in 0..30_000 {
            if g.in_battle() {
                met.push(g.arena().unwrap().b.foe);
                g.finish(Outcome::Won);
            }
            if g.idle() {
                return met;
            }
            press(g, Pad::A);
        }
        panic!("still busy: {}", g.debug())
    }

    /// Reads on until a battle begins.
    fn until_battle(g: &mut Game) {
        for _ in 0..30_000 {
            if g.in_battle() {
                return;
            }
            press(g, Pad::A);
        }
        panic!("no battle: {}", g.debug())
    }

    fn near(p: (i32, i32), q: (i32, i32)) -> Option<u8> {
        (0..4).find(|d| (p.0 + delta(*d).0, p.1 + delta(*d).1) == q)
    }

    /// Everywhere to walk to from here without leaving the map.
    fn region(g: &Game) -> HashMap<(i32, i32), Vec<u8>> {
        let (mut seen, mut q) = (HashMap::from([((g.x, g.y), vec![])]), VecDeque::from([(g.x, g.y)]));
        while let Some(p) = q.pop_front() {
            if matches!(g.here(g.map, p.0, p.1), Some(Warp(..))) && p != (g.x, g.y) {
                continue;
            }
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if !seen.contains_key(&n) && !g.blocked(g.map, n.0, n.1) {
                    let mut v = seen[&p].clone();
                    v.push(d);
                    seen.insert(n, v);
                    q.push_back(n);
                }
            }
        }
        seen
    }

    /// Walks there on the buttons, beating whoever steps in.
    fn walk(g: &mut Game, to: (i32, i32)) -> Vec<Foe> {
        let (map, mut met) = (g.map, vec![]);
        while g.map == map && (g.x, g.y) != to {
            let d = region(g)
                .get(&to)
                .unwrap_or_else(|| panic!("no way to {to:?} from {},{} on {}", g.x, g.y, g.m().name))[0];
            let was = (g.x, g.y);
            for _ in 0..40 {
                g.tick(BTN[d as usize]);
                if (g.x, g.y) != was {
                    break;
                }
            }
            run(g, 0, 40);
            met.extend(read(g));
        }
        met
    }

    /// Goes up to something and faces it.
    fn face(g: &mut Game, to: (i32, i32)) -> Vec<Foe> {
        let r = region(g);
        let (p, _) = r
            .iter()
            .filter(|(p, _)| near(**p, to).is_some())
            .min_by_key(|(p, v)| (v.len(), **p))
            .unwrap_or_else(|| panic!("can't get to {to:?} on {}", g.m().name));
        let met = walk(g, *p);
        let d = near((g.x, g.y), to).unwrap();
        for _ in 0..6 {
            if g.dir == d {
                break;
            }
            g.tick(BTN[d as usize]);
            g.tick(0);
        }
        run(g, 0, 20);
        met
    }

    fn touch(g: &mut Game, to: (i32, i32)) -> Vec<Foe> {
        let mut met = face(g, to);
        press(g, Pad::A);
        met.extend(read(g));
        met
    }

    fn mark(map: usize, c: char) -> (i32, i32) {
        MAPS[map].find(c).unwrap()
    }

    // ------------------------------------------------------------ the lids
    fn spot(jar: usize) -> (i32, i32) {
        (0..40)
            .flat_map(|y| (0..21).map(move |x| (x, y)))
            .find(|p| MAPS[GRANARY].raw(p.0, p.1) == 'J' && jar_at(*p) == Some(jar))
            .unwrap()
    }

    fn beside(a: usize, b: usize) -> bool {
        let at = |p: usize| ((p as i32 - 1) % 3, (p as i32 - 1) / 3);
        if a == 0 || b == 0 {
            return (1..=3).contains(&(a + b));
        }
        let (a, b) = (at(a), at(b));
        (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1
    }

    fn reach(l: Lids, from: usize) -> Vec<usize> {
        let mut seen = vec![from];
        let mut i = 0;
        while i < seen.len() {
            for p in 0..10 {
                if l.lit(p) && !seen.contains(&p) && beside(seen[i], p) {
                    seen.push(p);
                }
            }
            i += 1;
        }
        seen.sort();
        seen
    }

    /// Every state from here, with the jars pulled on the shortest way to it.
    fn states() -> HashMap<(Lids, Vec<usize>), Vec<usize>> {
        let start = (Lids::default(), reach(Lids::default(), 0));
        let (mut seen, mut q) = (HashMap::from([(start.clone(), vec![])]), VecDeque::from([start]));
        while let Some(s) = q.pop_front() {
            for (i, j) in JARS.iter().enumerate() {
                let Some(l) = s.0.pull(i).filter(|_| s.1.contains(&j.0)) else { continue };
                assert!(l.lit(j.0), "jar {i} puts out the light its own puller stands in");
                let n = (l, reach(l, j.0));
                if !seen.contains_key(&n) {
                    let mut v = seen[&s].clone();
                    v.push(i);
                    seen.insert(n.clone(), v);
                    q.push_back(n);
                }
            }
        }
        seen
    }

    fn answer() -> Vec<usize> {
        states()
            .into_iter()
            .filter(|(s, _)| s.1.contains(&8))
            .map(|(_, v)| v)
            .min_by_key(|v| v.len())
            .expect("no way through the lids")
    }

    #[test]
    fn the_lids_can_always_be_solved() {
        let all = states();
        assert_eq!(answer().len(), 7);
        // From anywhere, more pulling leads back to the lever or on to the far door.
        let mut fine: HashSet<_> = all.keys().filter(|s| s.1.contains(&0) || s.1.contains(&8)).cloned().collect();
        loop {
            let more: Vec<_> = all
                .keys()
                .filter(|s| {
                    !fine.contains(*s)
                        && JARS.iter().enumerate().any(|(i, j)| {
                            s.1.contains(&j.0) && s.0.pull(i).is_some_and(|l| fine.contains(&(l, reach(l, j.0))))
                        })
                })
                .cloned()
                .collect();
            if more.is_empty() {
                break;
            }
            fine.extend(more);
        }
        assert_eq!(fine.len(), all.len(), "somewhere among the jars there is no way on or back");
        // Each jar can only be reached from its own part of the floor.
        for (i, j) in JARS.iter().enumerate() {
            let p = spot(i);
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                assert!(solid(MAPS[GRANARY].tile(n.0, n.1)) || part(n.0, n.1).unwrap_or(0) == j.0);
            }
        }
        assert_eq!(MAPS[GRANARY].rows.iter().flat_map(|r| r.chars()).filter(|c| *c == 'J').count(), JARS.len());
    }

    // ------------------------------------------------------------ the whole chapter
    #[test]
    fn from_starfall_to_the_end() {
        // The road opens only once everything that leads there has happened, in any order.
        let mut g = at(STAR, 32, 12, RIGHT, ABLE, &[READY], 0);
        for f in [F_END, 228, 227, CORRIE_FLATS] {
            g.flags[f] = false;
            assert!(g.blocked(STAR, 34, 12));
            g.flags[f] = true;
        }
        g.flags[CORRIE_FLATS] = false;
        touch(&mut g, (34, 12));
        touch(&mut g, (33, 11));
        g.flags[CORRIE_FLATS] = true;
        walk(&mut g, (35, 12));
        assert_eq!((g.map, g.x, g.y), (FARWICK, 1, 12));
        read(&mut g);
        assert!(g.story.farwick.did(SEEN));
        for c in ['S', 'E', 'M', 'C'] {
            touch(&mut g, mark(FARWICK, c));
        }
        for p in [(24, 6), (5, 19), (21, 19), (11, 7)] {
            touch(&mut g, p);
        }
        // One hearth to rest at.
        g.party[0].hp = 1;
        face(&mut g, (5, 7));
        press(&mut g, Pad::A);
        for _ in 0..4000 {
            if g.idle() {
                break;
            }
            let b = if g.asked() { Pad::B } else { Pad::A };
            press(&mut g, b);
        }
        assert!(g.party[0].hp > 1 && g.home.0 == FARWICK && resume(&g.to_save()).home.0 == FARWICK);
        // The garden behind the brambles.
        for f in 0..skills::N_SKILLS {
            g.flags[skills::F_SKILL + f] = true;
        }
        for c in ['d', 'i', 'g'] {
            touch(&mut g, mark(FARWICK, c));
        }
        assert!((69..72).all(|n| g.cleared[n]));
        walk(&mut g, mark(FARWICK, 'D'));
        assert_eq!((g.map, g.x, g.y), (GRANARY, 10, 36));
        // Mags can't be walked round, and the dark stands behind her.
        assert_eq!(walk(&mut g, (10, 33)), [Foe::Keeper(MAGS)]);
        touch(&mut g, mark(GRANARY, 'n'));
        assert!(!region(&g).contains_key(&(10, 31)));
        touch(&mut g, DARK);
        assert!(g.cleared[nooks::GRANARY_DARK]);
        assert_eq!(walk(&mut g, (10, 28)), [Foe::Keeper(ORRIN)]);
        // The lids: nothing but the front strip is lit, the edge explains itself, and the lever undoes everything.
        for c in ['N', 'V'] {
            touch(&mut g, mark(GRANARY, c));
        }
        walk(&mut g, (10, 25));
        run(&mut g, Pad::UP, 30);
        assert!((g.x, g.y) == (10, 25) && g.toast.1.contains("Part 2 is dark"), "{}", g.toast.1);
        run(&mut g, 0, 100);
        let way = answer();
        touch(&mut g, spot(way[0]));
        assert!(g.story.farwick.lids != Lids::default());
        touch(&mut g, mark(GRANARY, 'V'));
        assert!(g.story.farwick.lids == Lids::default());
        for (n, i) in way.iter().enumerate() {
            touch(&mut g, spot(*i));
            // A save made here goes on from in front of the jars.
            if n == 4 {
                let h = resume(&g.to_save());
                assert!(
                    (h.x, h.y) == (10, 25) && region(&h).contains_key(&mark(GRANARY, '1')) || part(g.x, g.y).is_none()
                );
            }
        }
        // Tibb sees you in the doorway.
        assert_eq!(walk(&mut g, FAR_DOOR), [Foe::Keeper(TIBB)]);
        assert!(g.story.farwick.did(LIDS) && region(&g).contains_key(&mark(GRANARY, '1')));
        for c in ['T', 't', 'B', 'J', 'V'] {
            touch(&mut g, mark(GRANARY, c));
        }
        assert_eq!(walk(&mut g, (10, 10)), [Foe::Keeper(SPRAKE)]);
        for c in ['S', 's'] {
            touch(&mut g, mark(GRANARY, c));
        }
        assert!(!region(&g).contains_key(&(10, 5)));
        touch(&mut g, LAST_DOOR);
        assert!(!g.flags[DOOR_OPEN]);
        touch(&mut g, mark(GRANARY, 'W'));
        touch(&mut g, mark(GRANARY, 'W'));
        assert!(g.flags[DOOR_OPEN] && resume(&g.to_save()).flags[DOOR_OPEN]);
        touch(&mut g, mark(GRANARY, 'l'));
        // Ada, and then the basket. The bout with her is kept, whatever happens next.
        face(&mut g, mark(GRANARY, 'A'));
        press(&mut g, Pad::A);
        until_battle(&mut g);
        assert_eq!(g.arena().unwrap().b.foe, Foe::Keeper(ADA));
        g.party.clear();
        g.finish(Outcome::Won);
        let mut h = resume(&g.to_save());
        assert!(h.flags[ADA] && !h.flags[LIT] && h.coins == g.coins + 4000);
        until_battle(&mut g);
        assert!(
            g.arena().unwrap().b.foe == Foe::Rare(LIT) && g.arena().unwrap().b.mine.iter().all(|k| k.hp == k.max_hp())
        );
        // Someone who stopped there asks Ada, and it goes on. Stepping back or losing costs nothing.
        for o in [Outcome::Fled, Outcome::Lost] {
            face(&mut h, mark(GRANARY, 'A'));
            press(&mut h, Pad::A);
            until_battle(&mut h);
            let had = h.coins;
            h.finish(o);
            read(&mut h);
            assert!(h.coins == had && !h.flags[LIT] && h.map == if o == Outcome::Lost { FARWICK } else { GRANARY });
        }
        g.finish(Outcome::Won);
        // It's lit before a word is read.
        let mut h = resume(&g.to_save());
        assert!(h.flags[LIT] && region(&h).contains_key(&mark(GRANARY, '1')));
        let had = g.bag[BRIGHT];
        read(&mut g);
        assert!(
            (g.map, g.x, g.y) == (FARWICK, 15, 13) && g.story.farwick.did(MINDED) && g.bag[BRIGHT] == had + 5,
            "{}",
            g.debug()
        );
        // Whoever missed that hears it from Ada, once.
        walk(&mut h, mark(GRANARY, '1'));
        for _ in 0..2 {
            touch(&mut h, mark(FARWICK, 'A'));
        }
        assert!(h.story.farwick.did(MINDED) && h.bag[BRIGHT] == had + 5);
        for c in ['A', '2', 'K', 'Z', 'H', 'E', 'Y', 'M', 'C'] {
            touch(&mut g, mark(FARWICK, c));
        }
        for p in [(24, 6), (5, 19), (21, 19), (5, 7), (11, 7)] {
            face(&mut g, p);
            press(&mut g, Pad::A);
            for _ in 0..4000 {
                if g.idle() {
                    break;
                }
                let b = if g.asked() { Pad::B } else { Pad::A };
                press(&mut g, b);
            }
        }
        assert!(!g.flags[REPLY] && !g.flags[FRIEND]);
        // Nana's answer, after the Long Watch.
        g.flags[WATCH_WON] = true;
        touch(&mut g, mark(FARWICK, 'A'));
        assert!(g.flags[REPLY] && resume(&g.to_save()).flags[REPLY]);
        touch(&mut g, mark(FARWICK, 'A'));
        let n = g.party.len();
        face(&mut g, mark(FARWICK, 'E'));
        press(&mut g, Pad::A);
        for _ in 0..4000 {
            if g.idle() {
                break;
            }
            let b = if g.asked() { Pad::START } else { Pad::A };
            press(&mut g, b);
        }
        assert!(
            g.flags[FRIEND] && g.party.len() == n + 1 && g.party[n].sp == WICKERLORN && g.friend[WICKERLORN as usize],
            "{}",
            g.debug()
        );
        for c in ['E', 'A', '2', 'Z', 'H', 'M'] {
            touch(&mut g, mark(FARWICK, c));
        }
        assert_eq!(resume(&g.to_save()).party.iter().filter(|k| k.sp == WICKERLORN).count(), 1);
        walk(&mut g, mark(FARWICK, '1'));
        assert_eq!((g.map, g.x, g.y), (STAR, 34, 12));
    }

    /// Nobody to shine or prune, nothing learned, and nobody met before: the way in is still open, and nothing is lost.
    #[test]
    fn without_any_help_and_without_having_met_them() {
        let mut g = at(GRANARY, 10, 36, UP, DUFFER, &[READY], 1);
        for f in [214, 215, 218] {
            g.flags[f] = false;
        }
        let had = g.coins;
        assert_eq!(walk(&mut g, (10, 33)), [Foe::Keeper(MAGS)]);
        assert!(g.flags[MAGS_FIRST] && g.coins == had + 1300 + 220);
        touch(&mut g, DARK);
        assert!(g.cleared[nooks::GRANARY_DARK]);
        assert_eq!(walk(&mut g, (10, 28)), [Foe::Keeper(ORRIN)]);
        assert!(g.flags[ORRIN_FIRST]);
        let mut g = at(GRANARY, 10, 10, UP, DUFFER, &[READY, BEATEN], 3);
        g.flags[WILF_AGAIN] = false;
        g.flags[DOOR_OPEN] = false;
        assert!(matches!(g.here(RIME, 25, 17), Some(K(WILF_AGAIN, _))));
        assert_eq!(touch(&mut g, mark(GRANARY, 'W')), [Foe::Keeper(WILF_AGAIN)]);
        assert!(!g.flags[DOOR_OPEN]);
        touch(&mut g, mark(GRANARY, 'W'));
        assert!(g.flags[DOOR_OPEN] && g.here(RIME, 25, 17).is_none());
    }

    /// A save from any tile of either map, at any point of the chapter, loads and leads back out.
    #[test]
    fn nobody_is_shut_in() {
        for (n, done) in [(0, 1), (2, 1), (3, 3), (4, 3), (5, 3), (6, 3)] {
            for lit in [false, true] {
                if lit && n < 6 {
                    continue;
                }
                for (map, out) in [(GRANARY, mark(GRANARY, '1')), (FARWICK, mark(FARWICK, '1'))] {
                    let g = at(
                        map,
                        1.max(if map == GRANARY { 10 } else { 1 }),
                        if map == GRANARY { 36 } else { 12 },
                        UP,
                        DUFFER,
                        &[READY, &BEATEN[..n], if lit { &[LIT] } else { &[] }],
                        done,
                    );
                    let m = &MAPS[map];
                    for y in 0..m.h() {
                        for x in 0..m.w() {
                            // Upstairs of what has been opened so far, nobody can have saved.
                            if solid(m.tile(x, y))
                                || m.ent(x, y).is_some()
                                || map == GRANARY && (y <= 15 && n < 2 || y <= 11 && n < 3 || y <= 6 && n < 5)
                            {
                                continue;
                            }
                            let mut h = resume(&save_at(&g, map, x, y, DOWN));
                            if map == GRANARY && !through(&h) && part(x, y).is_some() {
                                assert_eq!((h.x, h.y), (10, 25));
                            } else {
                                assert_eq!((h.x, h.y), (x, y));
                            }
                            read(&mut h);
                            for _ in 0..2 {
                                if region(&h).contains_key(&out) {
                                    break;
                                }
                                let snag = m.ents.iter().find(|e| {
                                    matches!(e.2, Nook(i, skills::Thing::Snag(_)) if !h.cleared[i])
                                        && region(&h).keys().any(|p| near(*p, mark(map, e.0)).is_some())
                                });
                                touch(
                                    &mut h,
                                    mark(map, snag.unwrap_or_else(|| panic!("shut in at {x},{y} on {}", m.name)).0),
                                );
                            }
                            assert!(region(&h).contains_key(&out), "{} {x},{y}", m.name);
                        }
                    }
                }
            }
        }
    }

    /// Where everybody goes, and that they are never in two places, nor on top of a player who saved there.
    #[test]
    fn everybody_finds_a_lamp() {
        let g = at(WICK, 6, 9, DOWN, ABLE, &[READY, BEATEN, &[LIT, 33, 216, 217, 219, 220, 221]], 7);
        for (m, c) in [(LOW, '<'), (KILN, '<'), (MOSS, '<'), (WICK, '<')] {
            let (x, y) = mark(m, c);
            let mut h = resume(&save_at(&g, m, x, y, DOWN));
            assert!((h.x, h.y) != (x, y) && region(&h).len() > 12);
            touch(&mut h, (x, y));
        }
        for (m, c) in [
            (COOPERAGE, 'M'),
            (COOPERAGE, 'O'),
            (COOPERAGE, 'T'),
            (RIME, '('),
            (CIDER, ')'),
            (FOUNDRY, ')'),
            (GRANARY, 'A'),
            (GRANARY, 'W'),
            (GRANARY, 'T'),
        ] {
            let p = mark(m, c);
            assert!(g.here(m, p.0, p.1).is_none(), "{} {c}", MAPS[m].name);
        }
        for l in FEATURE.lines {
            let p = mark(l.map, l.mark);
            assert!(g.here(l.map, p.0, p.1).is_some());
            assert!(l.text.chars().all(|c| c == '\n' || has_glyph(c)), "{}", l.text);
        }
        assert!(super::super::line(LODGE, '2', &g.flags).unwrap().contains("biscuit tin"));
        // Before any of this, everyone is where they were.
        let g = at(WICK, 6, 9, DOWN, ABLE, &[&[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, 226]], 0);
        for (m, c) in [(COOPERAGE, 'M'), (COOPERAGE, 'O'), (COOPERAGE, 'T'), (RIME, '('), (CIDER, ')'), (FOUNDRY, ')')]
        {
            let p = mark(m, c);
            assert!(matches!(g.here(m, p.0, p.1), Some(K(..))), "{} {c}", MAPS[m].name);
        }
        assert!(!g.to_save().contains("farwick"));
        let mut g = resume(&g.to_save().replace("\nparty", "\nfarwick oops\nfarwick -4 9\nparty"));
        assert_eq!(g.story.farwick.done, 0);
        // Skerry has something to tell once Maren has been met.
        g.flags[LIT] = true;
        let mut g = resume(&save_at(&g, FARWICK, 25, 12, DOWN));
        touch(&mut g, mark(FARWICK, 'K'));
        g.flags[MAREN] = true;
        for _ in 0..2 {
            touch(&mut g, mark(FARWICK, 'K'));
        }
        assert!(g.story.farwick.did(KNOCKED) && g.story.bushel.did(bushel::MAREN));
    }

    // ------------------------------------------------------------ Wickerlorn
    /// How often a way of playing opens the lid, in per cent, and how many turns it takes.
    fn sit(lvl: u8, n: usize, how: impl Fn(&Battle, &mut Rng) -> Action) -> (i32, f32) {
        let r = &mut Rng(77);
        let (mut won, mut turns) = (0, 0);
        for round in 0..600usize {
            let mine = (0..n)
                .map(|i| {
                    let l = lvl - i as u8 / 2;
                    Kin::new(super::super::grown([50, 59, 65, 68, 71, 56, 62, 98][(round + i * 3) % 8], l), l)
                })
                .collect();
            let mut b = Battle::new(Foe::Rare(LIT), mine, vec![Kin::new(WICKERLORN, 44)]);
            while b.over.is_none() && b.turns < 200 {
                if b.need_swap {
                    let i = b.mine.iter().position(|k| k.alive()).unwrap();
                    b.send_in(i);
                    continue;
                }
                let a = how(&b, r);
                b.turn(a, r);
                b.steps.clear();
                assert!(b.over.is_some() || b.kin(1).hp == b.kin(1).max_hp(), "harm lasted");
            }
            won += (b.over == Some(Outcome::Won)) as i32;
            turns += b.turns;
        }
        ((won + 3) / 6, turns as f32 / 600.0)
    }

    fn hit(b: &Battle) -> Action {
        let k = b.kin(0);
        (0..k.moves.len())
            .filter(|&i| b.affordable(0, i))
            .max_by_key(|&i| b.estimate(0, &MOVES[k.moves[i] as usize]) as i32)
            .map_or(Action::Brace, Action::Move)
    }

    #[test]
    fn wickerlorn_wants_company_not_a_fight() {
        let brace = sit(44, 4, |_, _| Action::Brace);
        let weak = sit(36, 2, |_, _| Action::Brace);
        let one = sit(44, 1, |_, _| Action::Brace);
        let mixed = sit(44, 4, |b, r| if r.pct(30) { hit(b) } else { Action::Brace });
        let fight = sit(44, 4, |b, _| hit(b));
        let honey = sit(44, 2, |b, _| {
            if b.kin(0).hp * 2 < b.kin(0).max_hp() {
                Action::Item(HONEY, b.side[0].at)
            } else {
                Action::Brace
            }
        });
        eprintln!(
            "Wickerlorn: bracing {brace:?}, two at 36 {weak:?}, one alone {one:?}, three kind turns in ten wasted \
            {mixed:?}, two with honey {honey:?}, only hitting {fight:?}"
        );
        assert!(
            brace.0 >= 90 && mixed.0 >= 50 && fight.0 == 0 && weak.0 >= 15,
            "{brace:?} {mixed:?} {fight:?} {weak:?}"
        );
        // Mending counts, a lantern does no harm but never catches it, and neither does the dark last.
        let mut b = Battle::new(Foe::Rare(LIT), vec![Kin::new(5, 50)], vec![Kin::new(WICKERLORN, 44)]);
        b.mine[0].moves = vec![94, 0];
        let r = &mut Rng(3);
        b.turn(Action::Move(0), r);
        assert_eq!(b.notes[0], 1);
        b.turn(Action::Item(BRIGHT, 0), r);
        assert!(b.notes[0] == 2 && b.over.is_none() && b.bond_chance(BRIGHT) == 0);
        b.steps.clear();
        assert_eq!((BASKET.gauge)(&b).unwrap().1, 2.0 / 6.0);
    }
}
