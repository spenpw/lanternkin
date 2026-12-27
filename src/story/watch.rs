//! The Long Watch: five masters between dusk and sunrise (docs/STORY.md section 7).
//! Flags 242 to 247, nooks 80 to 83. Markers on old maps: `*`, `'` and the backtick. The save line is `climb`. How to
//! build it: see the top of mod.rs.
//!
//! The stairs behind Umbrahart's old place lead to the foot of the climb. Untying the rope there starts it (`begin`,
//! flag `CLIMB`); from then on the way back is closed to everything but the stairs down, and the bag gives five things
//! at most. A climb ends in one of two ways. `settle` gives back what was used and forgets who was beaten: after
//! losing, on walking down, and for any save that is found somewhere else. `won` is for Nana Tallow: 247 is set, and
//! the player carries her letter to Ada, which farwick.rs takes from there.
//!
//! Nobody is ever sent further than the foot of the stairs, and every result is in the save before anything is said.
use super::{first_kin, grown, third_kin, Duel, Feature, Line, Patch, Show};
use crate::battle::arena::weather;
use crate::battle::{Battle, Foe, Outcome};
use crate::data::*;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::skills::{self, PRUNE, SHINE};
use crate::flags::{
    farwick::{LIT as FARWICK_LIT, REPLY},
    nooks::watch as nooks,
    watch::*,
};

use crate::game::{Event, Game};
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{self, hash, P};
use std::sync::LazyLock;

// Other people's flags that matter here.

/// How many things from the bag a whole climb allows.
pub const RATION: i32 = 5;
/// How much of its health a flask of tea gives each kin still standing, in per cent.
pub const TEA: i32 = 30;
/// The foot of the stairs, where every climb begins and where a lost one ends.
const FOOT: (usize, i32, i32) = (LONGWATCH, 9, 43);
/// The last step before the way out.
const WAY_DOWN: i32 = 45;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    /// Nights watched through to sunrise.
    pub nights: i32,
    /// Nana's biscuit tin has been opened, and the morning after it seen.
    pub tin: bool,
    /// What this climb has taken out of the bag, by item.
    pub used: [i32; N_BATTLE],
    /// The bag as it was when the present battle began.
    before: Option<[i32; N_ITEMS]>,
    /// The master being asked for a battle, and the part of the night last announced.
    next: usize,
    hour: usize,
}

impl State {
    pub fn left(&self) -> i32 {
        (RATION - self.used.iter().sum::<i32>()).max(0)
    }
}

// ---------------------------------------------------------------- the masters
const HOURS: [&str; 6] = [
    "Nightfall",
    "The first watch: dusk",
    "The second watch: midnight",
    "The third watch: the small hours",
    "The last watch: first grey",
    "Sunrise",
];

const JOSSE: Look = look::wear(look::CAP, [0xe0b030, 0xd8a030, 0x9a6a4a, 0x2f4a66]);
const MAUD: Look = look::wear(look::LONG, [0x8a3a2a, 0x4a5f52, 0xf0c8a4, 0x3a3444]);
const AVIS: Look = look::wear(look::CAP, [0x2f4a8a, 0xb0404a, 0x8a5a3c, 0x2a2f4a]);
const fn who(
    name: &'static str,
    look: Look,
    intro: &'static str,
    beaten: &'static str,
    after: &'static str,
    skill: u32,
    team: &'static [(u16, u8)],
) -> Keeper {
    Keeper { name, look, intro, beaten, after, pay: 0, skill, team, beacon: None }
}

const DUELS: &[Duel] = &[
    Duel {
        sight: 0,
        again: true,
        sky: Some(Weather::Rain),
        tune: Some(Tune::Warden),
        ..Duel::new(
            MASTER,
            who(
                "Josse Kellaway",
                JOSSE,
                "Evening. Mind the puddle. That one's an old friend.\n\
                Forty years I rowed the ferry, and it rained on every single one of them. You get to talking. It's a \
                good listener, rain. Always comes back to you.\n\
                I've got the dusk. That's the part where people wonder if anyone's coming. So you come early, and \
                you stand where they can see you.",
                "Hear that? It's stopped for a moment. That's applause, that is.",
                "I'm staying up, never fear. That's the whole trick of a watch. You don't go home when your part's \
                over. You just get to sit down.\n\
                It says you did well, by the way. The rain. It's mostly talking about you.",
                86,
                &[(29, 44), (143, 44), (94, 45)],
            ),
            (75, 100),
        )
    },
    Duel {
        sight: 0,
        again: true,
        sky: Some(Weather::Fog),
        tune: Some(Tune::Warden),
        ..Duel::new(
            MASTER + 1,
            who(
                "Maud Nettleship",
                MAUD,
                "Ooh, company! At midnight! I don't get much of that, in my line. I dig graves. Lovely job. Out in \
                the air, and nobody ever complains.\n\
                People think midnight's the sad bit. It isn't! It's the middle. You've got as much night behind you \
                as you've got in front, and somebody's brought a flask.\n\
                I've put daisies round the top of the stairs. I put daisies round everything. Shall we?",
                "Well, you've buried ME. Ha! I've been saving that one since May.",
                "Up you go! And don't be glum up there. Avis gets glum about four.\n\
                I'll be here. I'm going to sit by the daisies and tell them how it went.",
                86,
                &[(187, 44), (162, 45), (73, 46)],
            ),
            (55, 100),
        )
    },
    Duel {
        sight: 0,
        again: true,
        sky: Some(Weather::Sun),
        tune: Some(Tune::Warden),
        ..Duel::new(
            MASTER + 2,
            who(
                "Dorcas Crumb",
                look::KEEPER,
                "Three in the morning! Best part of the day. The dough's asleep and nobody wants anything.\n\
                You've still got one of my paper lanterns. Look at it, all creased. It's been everywhere, hasn't \
                it?\n\
                I told you that I folded them to calm my nerves. I never told you what I was nervous about. I live \
                in the first house, dear. I see everyone who sets out. I'd just like them all to have a light on the \
                way home.\n\
                Come on, then. I've got loaves in at four.",
                "There! Risen beautifully. You, I mean. Not the bread.",
                "The first batch is yours. Mind, it's hot. No, you can't use it in a battle. It's a bun.\n\
                Who did you think would be up at this hour, dear? It's always been the bakers.",
                86,
                &[(13, 45), (198, 45), (103, 46), (100, 46)],
            ),
            (40, 95),
        )
    },
    Duel {
        sight: 0,
        again: true,
        sky: Some(Weather::Gale),
        tune: Some(Tune::Warden),
        ..Duel::new(
            MASTER + 3,
            who(
                "Avis Penhallow",
                AVIS,
                "Post doesn't stop for weather. Or for a door that nobody opens.\n\
                I brought forty-one letters up these stairs, a long time ago. All in the same hand. All with the \
                right stamp. After the twentieth I started knocking. After the thirtieth I started leaving \
                biscuits.\n\
                It isn't my place to ask what's in a letter. I've wished ever since that I'd asked.\n\
                She's up there now. You'll have to be quicker than the wind.",
                "Signed for. Go on up. Knock, would you? She'll open it this time.",
                "First grey. It's the hardest watch. The night's as good as over, and it hasn't told you yet.\n\
                If there should happen to be a letter to take back the other way, I'd like it to be you who carries \
                it.",
                88,
                &[(159, 46), (209, 46), (91, 46), (106, 47)],
            ),
            (40, 95),
        )
    },
    Duel {
        sight: 0,
        again: true,
        sky: Some(Weather::Clear),
        tune: Some(Tune::Hush),
        team: Some(nana_team),
        ..Duel::new(
            WON,
            who(
                "Nana Tallow",
                look::ELDER,
                "Mind the step, love. I've been minding it all night.\n\
                You'll be wondering how I got up here. Slowly. With a good deal of language.\n\
                My knees said it wasn't me. That was true. But they'd been saying it for forty years, and I let \
                them.\n\
                Now then. Show me what you do with a light.",
                "Oh, well done. Well DONE. Look, love. Look behind you. You've brought the morning up.",
                "",
                92,
                &[],
            ),
            (30, 65),
        )
    },
];

/// Nana's own four, and the one of the three that stayed by her hearth.
fn nana_team(g: &Game) -> Vec<(u16, u8)> {
    NANA_TEAM.iter().copied().chain([(grown(third_kin(first_kin(g)), 50), 50)]).collect()
}

const NANA_TEAM: [(u16, u8); 4] = [(76, 47), (212, 48), (236, 48), (200, 47)];

/// Which part of the night this row of the stairs is in: 0 at the foot, then one for each master.
pub fn watch_at(y: i32) -> usize {
    if y >= 37 {
        0
    } else {
        4 - (y.max(1) as usize - 1) / 9
    }
}

/// Whether this row is above the doorway of the master with this number, from 0.
fn past(map: usize, y: i32, i: usize) -> bool {
    map == LAMPROOM || y < 31 - 9 * i as i32
}

/// A master stands in the doorway until beaten, and beside it afterwards.
fn master(g: &mut Game, at: (i32, i32)) {
    let k = MASTER + watch_at(at.1).max(1) - 1;
    let Some(d) = super::duel(k) else { return };
    if g.flags[k] {
        return g.say(&format!("{}: {}", d.who.name, d.who.after));
    }
    g.story.watch.next = k;
    g.events.push_back(Event::Ask(
        format!(
            "{} is keeping {}. Are your kin ready?",
            d.who.name,
            ["the dusk", "midnight", "the small hours", "the first grey"][k - MASTER]
        ),
        vec![Event::Do(face)],
    ));
}

fn face(g: &mut Game) {
    let k = g.story.watch.next;
    if g.party.iter().any(|k| k.alive()) {
        g.duel(k);
    }
}

fn nana(g: &mut Game, _: (i32, i32)) {
    if !g.flags[CLIMB] {
        return tin(g);
    }
    g.story.watch.next = WON;
    g.events.push_back(Event::Ask(
        "Somebody is sitting in front of the great lamp, in a chair, under a blanket. She looks up, and holds out a \
        biscuit.\n\
        Take the biscuit?"
            .into(),
        vec![Event::Do(face)],
    ));
}

// ---------------------------------------------------------------- the climb
const RULES: &str = "THE LONG WATCH. On the longest night, four lamplighters each kept a quarter of it, so that \
    nobody had to sit up alone.\n\
    Your kin are mended here, at the foot. After that there's no hearth until morning. On each landing there's a \
    flask of tea for everyone still standing.\n\
    Take five things out of your bag, and no more, in the whole climb. No crafting, no bells, and nobody new from \
    the lodge.\n\
    Go down whenever you like. It costs nothing, and you get back what you used. But the night begins again at dusk.";
/// The rope across the first stair.
fn rope(g: &mut Game, _: (i32, i32)) {
    if !g.flags[WON] {
        g.say("A rope hangs across the stairs, with a card on it.");
        g.say(RULES);
    }
    g.events.push_back(Event::Ask(
        if g.flags[WON] {
            "The rope is up again, and the flasks are full. Watch another night through?"
        } else {
            "Untie the rope, and begin the Long Watch?"
        }
        .into(),
        vec![Event::Do(begin)],
    ));
}

fn begin(g: &mut Game) {
    settle(g);
    g.flags[CLIMB] = true;
    g.synth.sfx(Sfx::Heal);
    g.say("You untie the rope and hang it on its hook. Everyone is mended, and ready for the night.");
    g.autosave();
}

/// Ends a climb that wasn't won: what was used goes back into the bag, the masters are forgotten, and everyone is
/// mended.
fn settle(g: &mut Game) {
    for (b, u) in g.bag.iter_mut().zip(&mut g.story.watch.used) {
        *b = (*b + std::mem::take(u)).min(99);
    }
    for f in MASTER..=CLIMB {
        g.flags[f] = false;
    }
    (g.story.watch.before, g.story.watch.hour) = (None, 0);
    for k in &mut g.party {
        k.heal_full();
    }
}

/// Down to the foot of the stairs, with the climb already settled.
fn down(g: &mut Game) {
    settle(g);
    let (m, x, y) = FOOT;
    g.say(
        "You take the stairs down, with a hand on the wall. Somebody calls 'Mind how you go!' from every landing.\n\
        What you used is back in your bag, and everyone is mended.",
    );
    g.events.push_back(Event::Go(m, x, y, DOWN));
    g.autosave();
}

const ASK_DOWN: &str =
    "Go down? It costs nothing, and you get back what you used. But the climb starts again from dusk.";

fn ready(g: &mut Game, battle: &mut Battle) {
    if !g.flags[CLIMB] {
        return;
    }
    battle.ration = Some(g.story.watch.left());
    g.story.watch.before = Some(g.bag);
}

fn used(g: &mut Game, it: usize) {
    if g.flags[CLIMB] && it < N_BATTLE {
        g.story.watch.used[it] += 1;
    }
}

fn ended(g: &mut Game, battle: &Battle) -> bool {
    let Some(k) = battle.foe.flag().filter(|k| {
        g.flags[CLIMB] && matches!(battle.foe, Foe::Keeper(_)) && ((MASTER..CLIMB).contains(k) || *k == WON)
    }) else {
        return false;
    };
    if let Some(was) = g.story.watch.before.take() {
        for i in 0..N_BATTLE {
            g.story.watch.used[i] += (was[i] - g.bag[i]).max(0);
        }
    }
    let Some(d) = super::duel(k) else { return false };
    match battle.over {
        Some(Outcome::Won) if k == WON => won(g, d),
        Some(Outcome::Won) => {
            g.flags[k] = true;
            for k in &mut g.party {
                if k.alive() {
                    k.hp = (k.hp + k.max_hp() * TEA / 100).min(k.max_hp());
                }
            }
            g.synth.play(Tune::Win);
            g.say(&format!("{}: {}", d.who.name, d.who.beaten));
            g.say(
                [
                    "Josse unscrews a flask, and holds the lid over it to keep the rain out. The stairs are clear.",
                    "Maud pours, and puts a daisy in every cup. The stairs are clear.",
                    "Dorcas has brought her own cups, and her own saucers, and a cloth. The stairs are clear.",
                    "Avis pours without spilling a drop, in a wind that would take your hat off. The stairs are clear.",
                ][k - MASTER],
            );
            g.toast = (150, "Tea! Everyone standing feels better.".into());
        }
        Some(Outcome::Lost) => {
            settle(g);
            let home = std::mem::replace(&mut g.home, FOOT);
            g.go_home();
            g.home = home;
            g.say(if k == WON {
                "Nana Tallow: There, now. Nobody gets to the top of a night like that at the first go. I didn't.\n\
                She tucks her own blanket round you, and four people carry you down, arguing about who has the feet."
            } else {
                "Your lights gutter, one after another. Somebody puts a cup into your hands, and somebody else has \
                you by the elbow, and it's all downstairs from there."
            });
            g.say(
                "Nothing is lost. What you used is back in your bag, and everyone is mended.\n\
                There'll be another dusk. There always is.",
            );
        }
        _ => {}
    }
    true
}

/// Sunrise. Everything that matters is settled before a word is said.
fn won(g: &mut Game, d: &Duel) {
    let first = !g.flags[WON];
    g.story.watch.used = Default::default(); // well spent
    settle(g);
    g.flags[WON] = true;
    g.story.watch.nights = (g.story.watch.nights + 1).min(9999);
    g.synth.play(Tune::Dawn);
    g.say(&format!("{}: {}", d.who.name, d.who.beaten));
    if first {
        g.events.extend([Event::Pay(5000), Event::Charm(LAST_WICK), Event::Give(HONEY, 5)]);
    } else {
        g.events.extend([Event::Pay(1500), Event::Give(HONEY, 2)]);
    }
    tin(g);
}

/// The biscuit tin, and the morning. Plays again if the game was closed before the end of it.
fn tin(g: &mut Game) {
    if g.story.watch.tin {
        g.say(
            "Nana Tallow: Again! And not one of us fell asleep. Well. Josse did. We don't mention it.\n\
            Sit down, love. Have a biscuit. The sun's doing its best bit.",
        );
    } else {
        g.say(
            "Nana Tallow: Sit down here by me. There's something I have to show you, before I lose my nerve.\n\
            She takes the biscuit tin off the ledge. There aren't any biscuits in it. It's full of letters, tied up \
            with lamp wick.",
        );
        g.say(
            "Nana Tallow: Forty-one. She was nine when she started. Look at the handwriting. It gets better as it \
            goes.\n\
            'Dear Lamplighter, please when will the light be back.' That's all. Every one of them. Ever so polite.\n\
            I read them all. I couldn't bear to answer. I thought that somebody would go up in my place, and then \
            I'd have something to tell her. And nobody did. And I went on not telling her for forty years.",
        );
        g.say(
            "Nana Tallow: You think you've put a thing away, and all you've done is leave a child sitting in the \
            dark, with a lid on.\n\
            She takes an envelope out of her apron. It's creased already, and it smells of biscuits.\n\
            Nana Tallow: I wrote it tonight. Four watches, and I got through nine sheets of paper. Would you take it \
            to her? To Ada, in Farwick. I'd go myself, but it had better get there before I lose heart. I'll come \
            along behind.",
        );
        g.say("You put Nana Tallow's letter inside your coat, next to the lantern.");
    }
    g.events.extend([Event::Show(&MORNING), Event::Do(seen), Event::Go(TALLOW, 6, 3, DOWN)]);
}

fn seen(g: &mut Game) {
    if !g.story.watch.tin {
        g.say(if g.flags[REPLY] {
            "You walk down in broad daylight. The stairs are a good deal shorter this way."
        } else {
            "You walk down in broad daylight. The stairs are a good deal shorter this way.\n\
            There's a letter in your coat, and it's for Ada Farthing."
        });
    }
    g.story.watch.tin = true;
    g.autosave();
}

// ---------------------------------------------------------------- hooks
/// Won, but the game was closed before the end of the scene. It waits in the lamp room.
fn unseen(g: &Game) -> bool {
    g.flags[WON] && !g.flags[CLIMB] && !g.story.watch.tin && g.map == LAMPROOM
}

fn loaded(g: &mut Game) {
    let up = matches!(g.map, LONGWATCH | LAMPROOM);
    // Nobody has got past a master who isn't beaten. If a save says so, that climb is over.
    let sound = up && !(0..4).any(|i| !g.flags[MASTER + i] && past(g.map, g.y, i));
    if g.flags[CLIMB] && sound || unseen(g) {
        return;
    }

    // Nothing is under way, so nobody belongs further up than the rope.
    if g.flags[CLIMB] || (MASTER..CLIMB).any(|f| g.flags[f]) || g.story.watch.left() < RATION {
        settle(g);
    }
    if g.map == LAMPROOM || g.map == LONGWATCH && watch_at(g.y) > 0 {
        (g.map, g.x, g.y) = FOOT;
        (g.from, g.tail) = ((g.x, g.y), (g.x, g.y, g.dir));
    }
}

fn arrive(g: &mut Game) {
    if unseen(g) {
        return tin(g);
    }
    if !g.flags[CLIMB] {
        return;
    }
    if g.map == LAMPROOM {
        return hour(g, 5);
    }
    if g.map == LONGWATCH {
        return hour(g, watch_at(g.y));
    }
    settle(g);
    g.say(
        "You're down again before the kettle has boiled. What you used is back in your bag, and everyone is mended.\n\
        There'll be another dusk. There always is.",
    );
}

/// Says which part of the night this is, once on the way up.
fn hour(g: &mut Game, n: usize) {
    if g.story.watch.hour != n {
        g.story.watch.hour = n;
        if g.toast.0 == 0 {
            g.toast = (130, HOURS[n].into());
        }
    }
}

fn step(g: &mut Game) -> bool {
    if g.map != LONGWATCH || !g.flags[CLIMB] {
        return false;
    }
    if g.y == WAY_DOWN {
        g.events.push_back(Event::Ask(ASK_DOWN.into(), vec![Event::Do(down)]));
        return true;
    }
    hour(g, watch_at(g.y));
    false
}

fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    if (g.map, x, y) != (TALLOW, 6, 0) || !g.flags[F_END] {
        return false;
    }
    g.say(if OPEN.holds(&g.flags) {
        "The door to the upper stairs stands open. Somebody has oiled the hinges, and propped it with a flask."
    } else {
        "A narrow door behind where the Hush stood. A card is pinned to it, brown with age.\n\
        'UPPER STAIRS. The Long Watch is not being kept this year, for want of keepers.' And under that, in fresh \
        ink: 'Ask again when every Warden has a light, and Farwick too.'"
    });
    true
}

fn bars(g: &Game, entry: &str) -> Option<&'static str> {
    if !g.flags[CLIMB] {
        return None;
    }
    match entry {
        "Bag" if g.story.watch.left() == 0 => Some("That's five. The bag stays shut."),
        "Craft" => Some("No crafting before morning."),
        _ => None,
    }
}

// ---------------------------------------------------------------- things to look at
static ROPE: Thing = Thing { solid: true, draw: |_, c, at, t| cord(c, at.0 == 9, true, t), act: rope };
/// The other half of a doorway with a master in it.
static CORD: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| cord(c, false, false, t),
    act: |g, _| g.say("A cord, with a little lantern on it. Whoever is keeping this watch decides when it comes down."),
};

static CARD: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| board(c),
    act: |g, _| {
        g.say(RULES);
        let n = g.story.watch.nights;
        if n > 0 {
            g.say(&format!("Under it, in chalk: 'NIGHTS WATCHED THROUGH TO SUNRISE: {n}.'"));
        }
    },
};

static BELL: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| bell(c),
    act: |g, _| {
        if !g.flags[CLIMB] {
            return g.say("A bell rope, going all the way down.");
        }
        g.say("A bell rope. 'RING IF YOU'VE HAD ENOUGH. NOBODY WILL MIND. EVERYBODY HAS.'");
        g.events.push_back(Event::Ask(
            ASK_DOWN.into(),
            vec![Event::Do(|g| {
                g.synth.sfx(Sfx::Bell);
                down(g)
            })],
        ));
    },
};

static FLASK: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| flask(c, g.flags[MASTER + watch_at(at.1).max(1) - 1], t),
    act: |g, at| {
        let k = MASTER + watch_at(at.1).max(1) - 1;
        g.say(if g.flags[k] {
            "The flask is empty, and still warm to hold. There's nothing like tea out of a lid."
        } else {
            "A flask of tea and a row of tin cups. It's for afterwards. That's how you know there'll be an afterwards."
        });
    },
};

/// What each master has brought to pass the time.
static BITS: Thing = Thing {
    solid: true,
    draw: |_, c, at, t| bits(c, watch_at(at.1), t),
    act: |g, at| {
        g.say(match watch_at(at.1) {
            1 => {
                "A bucket, set out to catch the rain. There's a small paper boat in it, going round and round.\n\
                Josse Kellaway makes a new one every night. He says you never know who might need to get across."
            }
            2 => {
                "A barrow full of daisies, and a spade with a ribbon on it.\n\
                The label says: 'For the living. The other lot get tulips.'"
            }
            3 => {
                "A little iron oven, with its door open a crack. Four loaves are in there, minding their own \
                business.\n\
                It's the warmest spot on the whole stairs."
            }
            _ => {
                "A post bag, buckled tight against the wind. It's as good as empty. There's only one thing in it.\n\
                It's a biscuit wrapper, forty years old, folded up small."
            }
        })
    },
};

static GREAT_LAMP: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        if at.0 == 9 {
            great_lamp(c, t, g.flags[CLIMB])
        }
    },
    act: |g, _| {
        g.say(
            "The Tallow Light itself, as tall as a house and as clean as a plate. From in here you can see that it's \
            only a lamp.\n\
            It's just that somebody stayed with it.",
        )
    },
};

static IN_HER_CHAIR: Thing = Thing { solid: true, draw: |_, c, _, _| armchair(c), act: nana };
static THIRD: Thing = Thing {
    solid: true,
    draw: |g, c, _, t| {
        let kind = grown(third_kin(first_kin(g)), 50) as usize;
        c.ellipse(8, 14, 9, 2, INK, 0.3);
        c.blit(&kin::art::sprite(kind, 28), -6, -13 - t / 32 % 2, true);
    },
    act: |g, _| {
        let n = SPECIES[grown(third_kin(first_kin(g)), 50) as usize].name;
        g.say(&format!(
            "{n}. The one that stayed by Nana's hearth, the morning you set out. It has grown up. It still has the \
            blanket.\n\
            It looks at your lantern as if it remembered the day."
        ));
    },
};

static TIN: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| side_table(c),
    act: |g, _| {
        g.say(if g.flags[WON] {
            "The biscuit tin. It's lighter than it was."
        } else {
            "A biscuit tin, dented at the corners. It has been opened and shut so often that the picture on the lid \
            has worn away.\n\
            It doesn't rattle. It rustles."
        })
    },
};

// ---------------------------------------------------------------- drawing. `c` works in real pixels here: 32 to a
// tile.
fn at_tile(c: &mut Canvas, x: i32, y: i32, f: impl FnOnce(&mut Canvas)) {
    let o = c.org;
    c.org = (o.0 + x * P, o.1 + y * P);
    f(c);
    c.org = o;
}

fn cord(c: &mut Canvas, left: bool, both: bool, t: i32) {
    let sag = |x: i32| {
        let u = (x - 16) as f32 / 16.0;
        (5.0 - 5.0 * u * u) as i32
    };
    if left || !both {
        let x = if left { 0 } else { 27 };
        c.fine(x, -2, 6, 32, INK);
        c.fine(x + 1, -1, 4, 30, 0xa87450);
        c.fine(x + 1, -1, 1, 30, 0xd8a878);
    }
    if both && !left {
        c.fine(27, -2, 6, 32, INK);
        c.fine(28, -1, 4, 30, 0xa87450);
    }
    for x in 0..32 {
        let y = 5 + sag(x);
        c.fine(x, y, 1, 5, INK);
        c.fine(x, y + 1, 1, 3, if x / 3 % 2 == 0 { 0xc8453c } else { 0xe88a70 });
    }
    if both && !left {
        c.fine(-9, 12, 20, 14, INK);
        c.fine(-8, 13, 18, 12, 0xfdf3e0);
        for i in 0..3 {
            c.fine(-5, 15 + i * 3, 12 - i * 3, 1, 0x5a4a60);
        }
    }
    if !both {
        c.ellipse(8, 9, 8, 8, 0xffd070, 0.2 + 0.03 * (t as f32 * 0.07).sin());
        c.rounded(11, 11, 10, 14, 4, INK);
        c.rounded(13, 13, 6, 10, 3, 0xffe08a);
    }
}

fn board(c: &mut Canvas) {
    c.ellipse(8, 14, 7, 2, INK, 0.3);
    for x in [6, 22] {
        c.fine(x, 4, 4, 26, INK);
        c.fine(x + 1, 4, 2, 25, 0x8a5a40);
    }
    c.fine(1, -14, 30, 26, INK);
    c.fine(2, -13, 28, 24, 0x7a5040);
    c.fine(5, -10, 22, 18, 0xfdf3e0);
    for i in 0..5 {
        c.fine(8, -7 + i * 3, 16 - i % 3 * 4, 1, if i == 0 { 0xb0404a } else { 0x5a4a60 });
    }
}

fn bell(c: &mut Canvas) {
    c.ellipse(8, 14, 5, 2, INK, 0.3);
    c.fine(4, -26, 5, 56, INK);
    c.fine(5, -25, 3, 54, 0x6a5a88);
    c.fine(4, -26, 18, 5, INK);
    c.fine(5, -25, 16, 3, 0x9a8ab8);
    c.rounded(12, -20, 14, 13, 5, INK);
    c.rounded(13, -19, 12, 11, 4, 0xe0b030);
    c.fine(14, -17, 2, 7, 0xfff0a8);
    c.fine(11, -9, 16, 3, INK);
    c.fine(12, -9, 14, 2, 0xc8902a);
    c.fine(18, -6, 2, 24, 0xe8d8b0);
    c.rounded(16, 16, 6, 8, 2, 0xc8453c);
}

fn flask(c: &mut Canvas, poured: bool, t: i32) {
    c.ellipse(8, 14, 8, 2, INK, 0.3);
    c.fine(4, 18, 4, 12, INK);
    c.fine(24, 18, 4, 12, INK);
    c.rounded(0, 8, 32, 13, 3, INK);
    c.rounded(1, 9, 30, 10, 2, 0xb8805a);
    c.fine(2, 9, 28, 2, 0xe0b088);
    c.rounded(4, -8, 11, 21, 3, INK);
    c.rounded(5, -7, 9, 19, 2, 0x3f7a6a);
    c.fine(6, -5, 2, 15, 0x7ab8a0);
    c.fine(5, -1, 9, 2, 0xe8d8b0);
    if !poured {
        c.fine(6, -11, 7, 5, INK);
        c.fine(7, -10, 5, 3, 0xe8d8b0);
    }
    for i in 0..3 {
        let x = 16 + i * 5;
        c.fine(x, 5, 5, 6, INK);
        c.fine(x + 1, 6, 3, 4, 0xd8dce8);
        if poured {
            c.fine(x + 1, 6, 3, 1, 0xa8603a);
            for k in 0..5 {
                c.blend_dot(
                    x + 2 + ((t / 7 + k + i * 3) as f32 * 0.9).sin() as i32,
                    3 - k * 2,
                    0xffffff,
                    150 - k as u32 * 26,
                );
            }
        }
    }
}

fn bits(c: &mut Canvas, n: usize, t: i32) {
    c.ellipse(8, 14, 8, 2, INK, 0.3);
    match n {
        1 => {
            c.rounded(4, 6, 24, 24, 5, INK);
            c.rounded(5, 8, 22, 20, 4, 0x7a8aa0);
            c.fine(7, 12, 3, 13, 0xb8c8d8);
            c.ellipse(8, 5, 5, 2, 0x2f5f95, 1.0);
            let x = 13 + ((t as f32 * 0.03).sin() * 4.0) as i32;
            c.fine(x, 7, 9, 3, 0xffffff);
            for i in 0..5 {
                c.fine(x + 4 - i / 2, 2 + i, 1 + i, 1, 0xf0f0f0);
            }
        }
        2 => {
            c.rounded(1, 10, 28, 14, 4, INK);
            c.rounded(2, 11, 26, 11, 3, 0x7a5040);
            c.rounded(4, 20, 10, 11, 5, INK);
            c.rounded(6, 22, 6, 7, 3, 0x9a94ac);
            c.fine(24, 22, 3, 8, INK);
            for i in 0..9 {
                let h = hash(i, 5) as i32 & 0xff;
                let (x, y) = (4 + i * 5 / 2 + h % 3, 4 + h % 6);
                c.fine(x, y + 3, 1, 5, 0x4f8a48);
                c.rounded(x - 2, y - 2, 6, 6, 2, 0xffffff);
                c.fine(x, y, 2, 2, 0xffc84a);
            }
            c.fine(27, -14, 3, 32, INK);
            c.fine(28, -13, 1, 30, 0xc89868);
            c.rounded(23, -22, 11, 12, 3, INK);
            c.rounded(24, -21, 9, 10, 2, 0xa8b0c0);
            c.fine(26, -6, 6, 3, 0xe87f9a);
        }
        3 => {
            c.ellipse(8, 6, 20, 16, 0xffa850, 0.12 + 0.03 * (t as f32 * 0.09).sin());
            c.fine(18, -20, 6, 20, INK);
            c.fine(19, -20, 4, 20, 0x4a4458);
            for i in 0..4 {
                let a = (t / 3 + i * 14) % 56;
                c.ellipse(
                    10 + (a / 12) % 2,
                    -11 - a / 5,
                    2 + a / 20,
                    2 + a / 24,
                    0xd8d0e0,
                    0.35 * (1.0 - a as f32 / 56.0),
                );
            }
            c.rounded(1, -2, 30, 30, 5, INK);
            c.rounded(2, -1, 28, 27, 4, 0x4a4458);
            c.fine(5, 0, 20, 2, 0x8a84a0);
            c.rounded(5, 6, 22, 15, 3, INK);
            c.rounded(6, 7, 20, 13, 2, 0xff8a3a);
            c.fine(8, 14, 16, 5, 0xffd070);
            for i in 0..3 {
                c.rounded(8 + i * 6, 11, 5, 5, 2, 0xc8803a);
            }
            for x in [4, 24] {
                c.fine(x, 27, 4, 4, INK);
            }
        }
        _ => {
            c.rounded(2, 2, 28, 28, 7, INK);
            c.rounded(3, 3, 26, 25, 6, 0xa87450);
            c.fine(5, 5, 22, 2, 0xd8a878);
            c.rounded(2, 2, 28, 14, 6, INK);
            c.rounded(3, 3, 26, 11, 5, 0xc08a58);
            c.fine(14, 10, 5, 9, INK);
            c.fine(15, 11, 3, 7, 0xe0b030);
            for i in 0..14 {
                c.fine(8 + i, 2 - i * 3 / 4, 3, 2, INK);
                c.fine(24 - i / 3, -9 + i, 3, 2, INK);
            }
            c.fine(8, 19, 5, 6, 0xfdf3e0);
        }
    }
}

static NANA: LazyLock<Sprite> = LazyLock::new(|| tiles::person(look::ELDER)[1][0].clone());
/// Nana in the chair she had carried up, with a blanket over her knees.
fn armchair(c: &mut Canvas) {
    c.ellipse(8, 14, 11, 3, INK, 0.35);
    c.rounded(-3, -20, 38, 44, 9, INK);
    c.rounded(-1, -18, 34, 40, 8, 0x8a4a58);
    c.rounded(3, -14, 26, 30, 6, 0xb0667a);
    c.fine(4, -17, 22, 2, 0xe8a0b0);
    c.blit(&NANA, -4, -11, false);
    c.rounded(-5, 2, 9, 24, 4, INK);
    c.rounded(-4, 3, 7, 21, 3, 0xa8586a);
    c.rounded(28, 2, 9, 24, 4, INK);
    c.rounded(29, 3, 7, 21, 3, 0xa8586a);
    c.rounded(2, 10, 28, 20, 5, INK);
    c.rounded(3, 11, 26, 18, 4, 0x4f8a8a);
    for y in 0..3 {
        for x in 0..4 {
            if (x + y) % 2 == 0 {
                c.fine(4 + x * 6, 12 + y * 6, 6, 5, 0xe8d8a0);
            }
        }
    }
    for i in 0..6 {
        c.fine(5 + i * 4, 28, 1, 3, 0xe8d8a0);
    }
}

fn side_table(c: &mut Canvas) {
    c.ellipse(8, 14, 7, 2, INK, 0.3);
    c.fine(13, 14, 6, 15, INK);
    c.fine(14, 14, 4, 14, 0x8a5a40);
    c.rounded(6, 26, 20, 5, 2, INK);
    c.rounded(1, 7, 30, 10, 4, INK);
    c.rounded(2, 8, 28, 7, 3, 0xb8805a);
    c.fine(4, 8, 24, 2, 0xe0b088);
    c.rounded(5, -6, 22, 16, 3, INK);
    c.rounded(6, -5, 20, 14, 2, 0x5a7fb0);
    c.fine(6, -5, 20, 4, 0x8ab0d8);
    c.fine(6, -1, 20, 1, INK);
    c.rounded(12, 1, 8, 6, 3, 0xe8d8a0);
}

/// The lens at the top: brass, glass and a flame, two tiles wide.
fn great_lamp(c: &mut Canvas, t: i32, night: bool) {
    let k = 0.03 * (t as f32 * 0.05).sin();
    for (r, a) in [(74, 0.07), (52, 0.09), (34, 0.13)] {
        c.ellipse(16, -26, r, r * 5 / 6, 0xffe8a0, a + k * 0.6 + if night { 0.03 } else { 0.0 });
    }
    c.ellipse(16, 13, 22, 4, INK, 0.35);
    c.rounded(2, 6, 60, 25, 6, INK);
    c.rounded(4, 8, 56, 21, 5, 0x9a7a3a);
    c.fine(8, 9, 48, 3, 0xf0d080);
    c.fine(6, 20, 52, 2, 0x6a5028);
    c.rounded(0, -112, 64, 122, 22, INK);
    c.rounded(3, -109, 58, 116, 20, 0xffd070);
    c.rounded(8, -100, 48, 98, 18, 0xffe8a8);
    c.rounded(18, -82, 28, 62, 13, 0xfffbe8);
    for i in 0..7 {
        let y = -98 + i * 15;
        c.fine(4, y, 56, 2, 0xe0a848);
        c.fine(4, y + 2, 56, 1, 0xfff6c8);
    }
    for x in [10, 31, 51] {
        c.fine(x, -108, 3, 114, 0xb88a3a);
    }
    c.fine(8, -92, 3, 70, 0xffffff);
    c.rounded(12, -124, 40, 16, 6, INK);
    c.rounded(14, -122, 36, 12, 5, 0xc8a058);
    c.fine(18, -121, 28, 2, 0xffe8a8);
    c.rounded(27, -134, 10, 14, 4, INK);
    c.rounded(29, -132, 6, 10, 3, 0xe0b868);
}

/// The sky beside the stairs, from dusk at the bottom to first grey at the top, by row in real pixels.
fn sky_at(y: i32) -> Rgb {
    const KEYS: [(i32, Rgb); 8] = [
        (0, 0xa8b8cc),
        (7, 0x6a7ca4),
        (13, 0x2f3868),
        (20, 0x161a42),
        (27, 0x1a1c4a),
        (32, 0x3f3468),
        (39, 0x9a5a88),
        (47, 0xf0a070),
    ];
    let i = KEYS.windows(2).position(|k| y < k[1].0 * P).unwrap_or(KEYS.len() - 2);
    let ((a, x), (b, z)) = (KEYS[i], KEYS[i + 1]);
    mix(x, z, ((y - a * P) as f32 / ((b - a) * P) as f32).clamp(0.0, 1.0))
}

const STONE: Rgb = 0x7a7094;
/// One tile of the tower's outside wall, rounded off towards its edges at columns 6 and 13.
fn masonry(c: &mut Canvas, x: i32, y: i32) {
    let edge = (x * 2 - 19).abs() as f32 / 7.0;
    let base = mix(STONE, INK, 0.12 + edge * edge * 0.42);
    c.fine(0, 0, 32, 32, mix(base, INK, 0.35));
    for r in 0..2 {
        for i in 0..3 {
            let (bx, by) = (i * 16 - (r * 8), r * 16);
            let h = hash(x * 3 + i, y * 2 + r) % 4;
            let (l, w) = (bx.max(0), (bx + 15).min(32) - bx.max(0));
            if w < 2 {
                continue;
            }
            c.fine(
                l,
                by,
                w,
                15,
                if h == 0 {
                    mix(base, 0xffffff, 0.06)
                } else if h == 1 {
                    mix(base, INK, 0.08)
                } else {
                    base
                },
            );
            c.fine(l, by, w, 1, mix(base, 0xffffff, 0.16));
        }
    }
}

fn steps(c: &mut Canvas, x: i32) {
    for i in 0..4 {
        c.fine(0, i * 8, 32, 8, 0xa096b4);
        c.fine(0, i * 8, 32, 2, 0xd0c8e0);
        c.fine(0, i * 8 + 6, 32, 2, 0x5a5078);
    }

    // A worn strip in the middle, and a shadow at either wall.
    let (wall, worn) = if x % 2 == 1 { (0, 22) } else { (27, 0) };
    for y in 0..32 {
        for i in 0..5 {
            c.blend_dot(wall + i, y, INK, 70);
        }
        for i in 0..10 {
            c.blend_dot(worn + i, y, 0xfff0d8, 26);
        }
    }
}

fn wall_lantern(c: &mut Canvas) {
    c.fine(14, 2, 4, 5, INK);
    c.rounded(10, 6, 12, 16, 4, INK);
    c.rounded(12, 8, 8, 12, 3, 0xffd070);
    c.fine(14, 10, 4, 7, 0xfff4c8);
    c.fine(9, 6, 14, 3, 0xc8a058);
}

/// Which tiles of the current map are on the screen: columns, then rows.
fn view(c: &Canvas, map: &Map) -> (std::ops::Range<i32>, std::ops::Range<i32>) {
    (
        (-c.org.0 / P).max(0)..((PW - c.org.0 + P - 1) / P).min(map.w()),
        (-c.org.1 / P).max(0)..((PH - c.org.1 + P - 1) / P).min(map.h()),
    )
}

fn floor(g: &Game, c: &mut Canvas, t: i32) {
    match g.map {
        TALLOW => door(g, c, t),
        LONGWATCH => stairs(g.this_map(), c, t),
        LAMPROOM => lamp_room(g, c, t),
        _ => {}
    }
}

/// The way up from the old lamp's landing.
fn door(g: &Game, c: &mut Canvas, t: i32) {
    if !g.flags[F_END] {
        return;
    }
    let open = OPEN.holds(&g.flags);
    at_tile(c, 6, 0, |c| {
        c.rounded(1, -4, 30, 40, 9, INK);
        c.rounded(3, -2, 26, 34, 8, if open { 0x2a2350 } else { 0x7a5040 });
        if open {
            for i in 0..5 {
                c.fine(4 + i, 26 - i * 5, 24 - i * 2, 5, mix(0x9a90b0, 0x2a2350, i as f32 / 6.0));
            }
            c.ellipse(8, 8, 10, 10, 0xffd890, 0.16 + 0.03 * (t as f32 * 0.05).sin());
        } else {
            for x in [11, 19] {
                c.fine(x, -1, 1, 33, 0x4a3038);
            }
            c.fine(9, 6, 14, 10, 0xe8d8b0);
            for i in 0..3 {
                c.fine(11, 8 + i * 3, 10 - i * 2, 1, 0x5a4a60);
            }
            c.fine(24, 18, 3, 4, 0xe0b030);
        }
        c.fine(1, 32, 30, 1, INK);
    });
    if open {
        at_tile(c, 6, 1, |c| {
            for i in 0..2 {
                c.fine(2 - i, 2 + i * 9, 28 + i * 2, 9, 0xa096b4);
                c.fine(2 - i, 2 + i * 9, 28 + i * 2, 2, 0xd0c8e0);
                c.fine(2 - i, 9 + i * 9, 28 + i * 2, 2, 0x5a5078);
            }
        });
    }
}

/// The tower from outside, with the night all round it.
fn stairs(map: &Map, c: &mut Canvas, t: i32) {
    let (xs, ys) = view(c, map);
    let wall = |x: i32, y: i32| map.raw(x, y) == '|' || map.raw(x, y) == ' ';
    let shaft = |x: i32| (6..14).contains(&x);
    for y in ys.start * P..ys.end * P {
        c.fine(0, y, 4 * P, 1, sky_at(y));
        c.fine(16 * P, y, 4 * P, 1, sky_at(y));
    }
    for ty in ys.clone() {
        for tx in xs.clone() {
            if wall(tx, ty) && !shaft(tx) && (4..16).contains(&tx) {
                for y in 0..P {
                    c.fine(tx * P, ty * P + y, P, 1, sky_at(ty * P + y));
                }
            }
        }
    }

    // Stars where it is dark enough, the moon at midnight, and long clouds at either end of the night.
    for ty in ys.clone() {
        for tx in xs.clone() {
            if wall(tx, ty) && !shaft(tx) {
                let h = hash(tx * 7, ty * 3) as i32 & 0xffffff;
                let dark = 1.0 - ((ty - 21).abs() as f32 / 17.0);
                if dark > 0.0 && h % 5 < 3 {
                    let (x, y) = (tx * P + (h >> 4) % 30, ty * P + (h >> 10) % 30);
                    let s = if h % 11 == 0 { 3 } else { 2 };
                    let tw = 0.55 + 0.45 * ((t + h % 400) as f32 * 0.03).sin();
                    for a in 0..s {
                        for b in 0..s {
                            c.blend_dot(x + a, y + b, 0xfff6d8, (256.0 * dark * tw) as u32);
                        }
                    }
                }
            }
        }
    }
    let (mx, my) = (36, 21 * 16 + 4);
    for (r, a) in [(26, 0.07), (20, 0.10)] {
        c.ellipse(mx, my, r, r, 0xf0f0ff, a);
    }
    c.ellipse(mx, my, 13, 13, 0xf8f4e0, 1.0);
    c.ellipse(mx - 4, my - 3, 3, 3, 0xe0dccc, 1.0);
    c.ellipse(mx + 4, my + 4, 4, 3, 0xe4e0d0, 1.0);
    c.ellipse(mx + 5, my - 5, 2, 2, 0xe0dccc, 1.0);
    for (i, y) in [2, 5, 8, 34, 37, 40, 43, 45].into_iter().enumerate() {
        let (left, k) = (i % 2 == 0, if y < 12 { 0xd8e0ec } else { 0xf8c0a0 });
        let x = if left { 24 } else { 294 } + ((t as f32 * 0.004 + i as f32).sin() * 8.0) as i32;
        for (dx, rx) in [(-14, 14), (4, 20), (20, 12)] {
            c.ellipse(x + dx, y * 16 + dx / 7, rx, 3, k, 0.28);
        }
    }
    for ty in ys {
        for tx in xs.clone() {
            let ch = map.raw(tx, ty);
            if ch == 'x'
                || matches!(map.ent(tx, ty), Some(Entity::Warp(..)))
                || !solid(map.tile(tx, ty)) && shaft(tx) && wall(tx - 1 - (tx + 1) % 2, ty) && wall(tx + 1 + tx % 2, ty)
            {
                at_tile(c, tx, ty, |c| steps(c, tx));
                continue;
            }
            if !wall(tx, ty) {
                continue;
            }
            let under = !wall(tx, ty - 1) && ty > 0; // a landing juts out above
            at_tile(c, tx, ty, |c| {
                if shaft(tx) {
                    masonry(c, tx, ty);
                    // The door to the lamp room, with the light coming under it.
                    if ty == 0 && matches!(tx, 9 | 10) {
                        let x = if tx == 9 { 4 } else { 0 };
                        c.fine(x, 4, 28, 28, INK);
                        c.fine(if tx == 9 { 7 } else { 0 }, 7, 25, 25, 0xffd080);
                        c.fine(if tx == 9 { 14 } else { 0 }, 12, 18, 20, 0xfff0c0);
                    }
                    if under {
                        for i in 0..9 {
                            for x in 0..32 {
                                c.blend_dot(x, i, INK, 150 - i as u32 * 16);
                            }
                        }
                    }
                    if !wall(tx, ty + 1) {
                        if matches!(tx, 7 | 12) {
                            wall_lantern(c);
                        }
                    } else if matches!(tx, 7 | 12) && ty % 9 == 2 {
                        c.rounded(9, 5, 14, 22, 7, INK);
                        c.rounded(11, 7, 10, 18, 5, 0xffc860);
                        c.fine(15, 7, 2, 18, 0x7a5a38);
                        c.fine(11, 15, 10, 2, 0x7a5a38);
                    }
                    return;
                }
                // The rim of a landing: a parapet behind and at the sides, and its thick edge in front.
                let (l, r) = (!wall(tx - 1, ty) && tx > 0, !wall(tx + 1, ty));
                if under {
                    c.fine(0, 0, 32, 11, mix(STONE, INK, 0.25));
                    c.fine(0, 0, 32, 2, 0xb4acc8);
                    c.fine(0, 11, 32, 2, INK);
                    for x in 0..2 {
                        c.fine(x * 16 + 7, 2, 1, 9, mix(STONE, INK, 0.5));
                    }
                    for i in 0..3 {
                        c.rounded(3 + i * 11, 13, 5, 6 - i % 2 * 2, 2, mix(STONE, INK, 0.45));
                    }
                }
                if !wall(tx, ty + 1) {
                    rail(c, 0, 16, 32, 16);
                }
                if l {
                    c.fine(0, 0, 9, 32, INK);
                    c.fine(0, 0, 7, 32, STONE);
                    c.fine(5, 0, 2, 32, 0xb4acc8);
                }
                if r {
                    c.fine(23, 0, 9, 32, INK);
                    c.fine(25, 0, 7, 32, STONE);
                    c.fine(25, 0, 2, 32, 0xb4acc8);
                }
            });
        }
    }
}

fn rail(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    c.fine(x, y, w, h, INK);
    c.fine(x, y + 1, w, 4, 0xb4acc8);
    c.fine(x, y + 5, w, 2, STONE);
    for i in 0..w / 8 {
        c.fine(x + i * 8 + 1, y + 7, 5, h - 7, mix(STONE, INK, 0.2));
        c.fine(x + i * 8 + 1, y + 7, 1, h - 7, 0xa49cb8);
    }
}

/// The room at the top, all glass, with the sun behind it.
fn lamp_room(g: &Game, c: &mut Canvas, t: i32) {
    let m = g.this_map();
    let night = g.flags[CLIMB];
    let sun = if night { 128 } else { 84 };
    let w = m.w() * P;
    for y in 0..m.h() * P {
        let f = y as f32 / 132.0;
        let sky = if night { mix(0x5a6aa0, 0xf8a878, f) } else { mix(0x7ab0e0, 0xffe0a0, f) };
        let sea = mix(
            if night { 0xc07a80 } else { 0xf0c890 },
            if night { 0x3a4478 } else { 0x4a86b8 },
            ((y - 132) as f32 / 120.0).min(1.0),
        );
        c.fine(0, y, w, 1, if y < 132 { sky } else { sea });
    }
    for (r, a) in [(110, 0.10), (78, 0.12), (50, 0.16)] {
        c.ellipse(160, sun / 2, r, r * 2 / 3, 0xfff0b0, a);
    }
    for y in -36..=36i32 {
        if sun + y < 132 {
            let x = ((36 * 36 - y * y) as f32).sqrt() as i32;
            c.fine(320 - x, sun + y, x * 2, 1, 0xfffbe0);
        }
    }
    for i in 0..26 {
        let (y, h) = (136 + i * 12, hash(i, 9) as i32 & 0xffff);
        let x = (h + t / 4 * (1 + i % 3)) % (w + 60) - 60;
        c.fine(x, y, 14 + i, 2, mix(0xffe8b0, 0x7ab0d8, 0.3));
        c.fine(320 - 50 + (h >> 3) % 90, y + 5, 12, 2, 0xfff0b8);
    }

    // Farwick, very small, on the far side of the water.
    let b = 0.5 + 0.5 * (t as f32 * 0.04).sin();
    c.ellipse(268, 65, 3 + (b * 4.0) as i32, 3, 0xfffbe0, 0.3 + 0.4 * b);
    c.fine(534, 124, 5, 8, 0x4a4468);
    c.fine(535, 122, 3, 4, 0xfffbe0);
    // Panes from the ceiling to a stone sill.
    for x in 0..11 {
        let x = x * 64;
        c.fine(x - 3, 0, 6, 160, INK);
        c.fine(x - 1, 0, 2, 160, 0xc8a058);
    }
    for y in [0, 62] {
        c.fine(0, y, w, 6, INK);
        c.fine(0, y + 2, w, 2, 0xc8a058);
    }
    for i in 0..5 {
        for y in 0..150 {
            for x in 0..9 {
                c.blend_dot(20 + i * 134 + x - y / 3, y, 0xffffff, 26);
            }
        }
    }
    let wall = |x: i32, y: i32| m.raw(x, y) == '|';
    for ty in 0..m.h() {
        for tx in 0..m.w() {
            if m.raw(tx, ty) == 'x' || m.raw(tx, ty) == '1' {
                at_tile(c, tx, ty, |c| steps(c, tx));
                continue;
            }
            if !wall(tx, ty) {
                at_tile(c, tx, ty, |c| flags(c, tx, ty, night));
                continue;
            }
            at_tile(c, tx, ty, |c| {
                if ty > 0 && !wall(tx, ty - 1) {
                    c.fine(0, 0, 32, 12, mix(STONE, INK, 0.25));
                    c.fine(0, 0, 32, 3, 0xe0c8b8);
                    c.fine(0, 12, 32, 2, INK);
                }
                if ty + 1 < m.h() && !wall(tx, ty + 1) {
                    rail(c, 0, 14, 32, 18);
                }
                if tx > 0 && !wall(tx - 1, ty) {
                    c.fine(0, 0, 10, 32, INK);
                    c.fine(0, 0, 8, 32, 0xb4a0b0);
                }
                if tx + 1 < m.w() && !wall(tx + 1, ty) {
                    c.fine(22, 0, 10, 32, INK);
                    c.fine(24, 0, 8, 32, 0xb4a0b0);
                }
            });
        }
    }
}

/// The lamp room's floor: warm flagstones, laid in rings round the great lamp.
fn flags(c: &mut Canvas, x: i32, y: i32, night: bool) {
    for i in 0..4 {
        let (sx, sy) = (i % 2, i / 2);
        let (dx, dy) = ((x * 2 + sx) as f32 - 19.5, (y * 2 + sy) as f32 * 1.3 - 17.0);
        let d = (dx * dx + dy * dy).sqrt();
        let base = if (d * 0.42) as i32 % 2 == 0 { 0xb8987a } else { 0x9c7c74 };
        let k = mix(mix(base, 0xffe0a0, (0.35 - d * 0.022).max(0.0)), 0x5a4a78, if night { 0.22 } else { 0.0 });
        let k = if hash(x * 2 + sx, y * 2 + sy).is_multiple_of(4) {
            mix(k, INK, 0.07)
        } else {
            k
        };
        c.fine(sx * 16, sy * 16, 16, 16, mix(k, INK, 0.28));
        c.fine(sx * 16, sy * 16, 15, 15, k);
        c.fine(sx * 16, sy * 16, 15, 1, mix(k, 0xffffff, 0.2));
    }
}

/// Weather, the colour of the hour, and how much of the bag is left.
fn paint(g: &Game, c: &mut Canvas, t: i32) {
    if !matches!(g.map, LONGWATCH | LAMPROOM) {
        return;
    }
    let o = std::mem::take(&mut c.org);
    let n = if g.map == LAMPROOM { 5 } else { watch_at(g.y) };
    let (tint, k) = [
        (0xff9060, 0.10),
        (0x6a4a90, 0.16),
        (0x1c2460, 0.30),
        (0x1c2050, 0.20),
        (0x8a9cc0, 0.14),
        (0xffd890, 0.10),
    ][n];
    c.fade(tint, k);
    c.org = o;
    if g.map == LONGWATCH {
        // Light from the wall lanterns and from Dorcas Crumb's oven.
        for y in [40, 31, 22, 13, 4] {
            for x in [7, 12] {
                let k = 0.01 * ((t + x * 40) as f32 * 0.06).sin();
                for r in 1..6 {
                    c.ellipse(x * 16 + 8, y * 16 + 8, r * 5, r * 4, 0xffc070, 0.05 + k);
                }
            }
        }
        for r in 1..7 {
            c.ellipse(7 * 16 + 8, 15 * 16 + 8, r * 8, r * 6, 0xffa850, 0.045);
        }
    }
    c.org = (0, 0);
    weather(
        c,
        [Weather::Clear, Weather::Rain, Weather::Fog, Weather::Clear, Weather::Gale, Weather::Clear][n],
        false,
        t,
        PH,
    );
    if g.flags[CLIMB] {
        c.panel(6, 212, 108, 22);
        c.text(16, 218, "Bag", CREAM);
        for i in 0..RATION {
            let x = 92 + i * 24;
            c.rounded(x, 436, 16, 18, 5, INK);
            c.rounded(x + 2, 438, 12, 14, 4, if i < g.story.watch.left() { 0xffc84a } else { 0x4a4068 });
            if i < g.story.watch.left() {
                c.fine(x + 4, 440, 3, 8, 0xfff4c8);
            }
        }
    }
    c.org = o;
}

// ---------------------------------------------------------------- the morning
/// Everyone who has kept a light, on the headland at sunrise.
static MORNING: Show = Show { draw: morning, len: 1150, tune: Some(Tune::Dawn) };
/// The closing scene, for the picture gallery.
pub fn morning_for_pictures() -> &'static Show {
    &MORNING
}

fn morning(g: &mut Game, t: i32) {
    let k = |from: i32, len: i32| ((t - from) as f32 / len as f32).clamp(0.0, 1.0);
    let warden = |n: usize| KEEPERS[n].look;
    // Who, where, and which way they face: 0 is out to sea.
    let cast: Vec<(Look, i32, i32, usize)> = vec![
        (warden(2), 40, 372, 0),
        (warden(5), 84, 364, 0),
        (warden(8), 128, 372, 0),
        (warden(20), 420, 372, 0),
        (warden(24), 464, 364, 0),
        (warden(26), 508, 372, 0),
        (JOSSE, 62, 414, 0),
        (MAUD, 110, 420, 0),
        (look::KEEPER, 158, 412, 0),
        (AVIS, 206, 420, 0),
        (look::SKERRY, 478, 416, 0),
        (look::TIBB, 522, 422, 0),
        (look::ELDER, 312, 408, 0),
        (look::HERO, 356, 412, 0),
        (look::CORRIE, 434, 418, 0),
    ];
    let who: Vec<(Sprite, i32, i32)> = cast
        .into_iter()
        .map(|(l, x, y, d)| (g.figure(l)[if t > 760 && l == look::HERO { 1 } else { d }][0].clone(), x, y))
        .collect();
    let lead = g.party.first().map(|k| k.kind);
    let c = &mut g.canvas;
    c.org = (0, 0);
    let up = k(40, 620);
    for y in 0..262 {
        let f = y as f32 / 262.0;
        c.fine(0, y, PW, 1, mix(mix(0x3a4078, 0x6ab0e8, up), mix(0xe08a80, 0xffe4a8, up), f * f));
    }
    for i in 0..50 {
        let h = hash(i, 3) as i32 & 0xffffff;
        let a = (180.0 * (1.0 - up * 1.8).max(0.0)) as u32;
        if a > 0 {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                c.blend_dot(h % 640 + dx, (h >> 10) % 170 + dy, 0xfff6d8, a);
            }
        }
    }
    let sun = 300 - (up * 150.0) as i32;
    for (r, a) in [(150, 0.08), (100, 0.10), (64, 0.14)] {
        c.ellipse(160, sun / 2, r, r * 3 / 4, 0xfff0b0, a * (0.4 + up));
    }
    for y in -40..=40i32 {
        if sun + y < 262 {
            let x = ((1600 - y * y) as f32).sqrt() as i32;
            c.fine(320 - x, sun + y, x * 2, 1, 0xfffbe0);
        }
    }
    for (i, (x, y)) in [(60, 40), (230, 26), (120, 66), (270, 74), (20, 84)].into_iter().enumerate() {
        let x = x + (t / (22 + i as i32 * 5)) % 40;
        for (dx, rx) in [(-20, 16), (0, 26), (22, 15)] {
            c.ellipse(x + dx, y - (rx - 15) / 5, rx, 4, mix(0xf0a0a0, 0xffffff, up), 0.5);
        }
    }

    // The sea, the path of the sun on it, and the isles, each with its light.
    for y in 262..352 {
        let d = (y - 262) as f32 / 90.0;
        c.fine(0, y, PW, 1, mix(mix(0xb87a88, 0xffdca0, up), mix(0x3a4a80, 0x4a98cc, up), d.sqrt()));
    }
    for i in 0..60 {
        let h = hash(i, 21) as i32 & 0xffffff;
        let y = 264 + h % 84;
        let near = 14 + (y - 262) / 2;
        let x = 320 + (h >> 8) % (near * 2) - near;
        if (t / 9 + h) % 5 < 3 {
            c.fine(x, y, 6 + (y - 262) / 8, 2, 0xfff6c8);
        }
    }
    for (i, (x, w, h)) in [(84, 46, 12), (196, 28, 8), (452, 36, 10), (560, 24, 7)].into_iter().enumerate() {
        c.ellipse(x / 2, 131, w / 2, h / 2, mix(0x5a4a78, 0x6a88a0, up), 1.0);
        c.fine(x - w - 4, 262, w * 2 + 8, h, mix(mix(0xb87a88, 0xffdca0, up), 0x8a90b0, 0.2));
        // The last of them is Farwick, and it answers.
        let far = i == 3;
        let b = if far {
            let a = k(560, 60);
            a * (0.6 + 0.4 * (t as f32 * 0.09).sin())
        } else {
            0.8
        };
        c.ellipse(
            x / 2,
            126,
            if far { 4 + (b * 12.0) as i32 } else { 4 },
            if far { 4 + (b * 9.0) as i32 } else { 4 },
            0xfffbe0,
            0.4 * b,
        );
        if b > 0.0 {
            c.fine(x - 1, 249, 4, 6, 0xfffbe0);
        }
    }

    // The headland and the foot of the Tallow Light.
    for y in 340..PH {
        let d = (y - 340) as f32 / 140.0;
        c.fine(0, y, PW, 1, mix(mix(0x4a5a68, 0x6aa870, up), mix(0x2f3a50, 0x3f7a58, up), d));
    }
    for i in 0..90 {
        let h = hash(i, 8) as i32 & 0xffffff;
        let (x, y) = (h % 640, 346 + (h >> 10) % 130);
        for (dx, l) in [(-3, 3), (0, 6), (3, 4)] {
            c.fine(x + dx, y - l, 2, l, mix(0x5a7068, 0x8ac880, up));
        }
        if h % 4 == 0 {
            c.fine(x + 6, y - 5, 4, 4, [0xffffff, 0xfff0a0, 0xf6a5c0][(h >> 6) as usize % 3]);
        }
    }
    let tone = |c: Rgb| mix(mix(c, 0x3a2f60, 0.35), c, up);
    for y in 0..372 {
        let hw = 30 + y / 22;
        c.fine(250 - hw - 2, y, hw * 2 + 4, 1, INK);
        for (o, w, k) in [(0, hw * 2, 0xe8dcd0), (hw * 2 - hw / 2, hw / 2, 0xb8a4b0), (0, hw / 4, 0xfff6e8)] {
            c.fine(250 - hw + o, y, w, 1, tone(if (y / 62) % 2 == 1 { mix(k, 0xc05a50, 0.75) } else { k }));
        }
    }
    c.rounded(234, 316, 32, 56, 14, INK);
    c.rounded(237, 319, 26, 53, 12, tone(0x7a5040));
    for y in [40, 134, 228] {
        c.rounded(242, y, 16, 26, 7, INK);
        c.rounded(244, y + 2, 12, 22, 5, 0xffd070);
    }

    // The stag that was the Hush, and everybody else.
    c.ellipse(296, 205, 16, 4, INK, 0.3);
    c.blit(&kin::art::sprite(25, 44), 274, 160, true);
    for (s, x, y) in &who {
        c.ellipse(x / 2 + 4, y / 2 + 1, 7, 2, INK, 0.3);
        c.blit(s, x / 2 - s.w / 4 + 4, y / 2 + 3 - s.h / 2, false);
    }
    if let Some(kind) = lead {
        c.ellipse(200, 217, 8, 2, INK, 0.3);
        c.blit(&kin::art::sprite(kind as usize, 26), 188, 194 - t / 24 % 2, false);
    }
    if t < 24 {
        c.fade(0xfff6e0, 1.0 - t as f32 / 24.0);
    }
    for (from, to, a, b) in [
        (60, 300, "On the longest night, four lamplighters", "sat up, so that nobody had to sit up alone."),
        (330, 540, "In the morning they found", "that there were rather more than four."),
        (590, 800, "And far out, where the sea stops,", "a small light answered."),
        (830, 1150, "THE LONG WATCH IS KEPT", "Thank you for staying up."),
    ] {
        if (from..to).contains(&t) {
            c.panel(16, 6, 288, 40);
            c.text_center(160, 13, a, if from == 830 { AMBER } else { CREAM });
            c.text_center(160, 28, b, if from == 830 { CREAM } else { AMBER });
        }
    }
}

// ---------------------------------------------------------------- everything
use Entity::{Actor, If, Nook, Thing as It, Warp};

/// Every Warden has a light, and so has Farwick.
const OPEN: When = When::after(&[F_END, FARWICK_LIT, 2, 5, 8, 20, 24, 26]);
pub static FEATURE: Feature = Feature {
    maps: &[
        Map {
            name: "The Long Watch",
            biome: Biome::Tower,
            tune: Tune::Night,
            roof: 0,
            lit_by: F_ALWAYS,
            dark: false,
            wild: &[],
            lvls: (0, 0),
            rows: &[
                "||||||||||||||||||||",
                "|||||||||22|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||DI|||||||||",
                "|||||qqqqqqqqqq|||||",
                "||||qqqJqqqq8qqq||||",
                "||||qPqqqqqqqqMq||||",
                "||||qqqqqqqqqqqq||||",
                "|||||qqqqqqqqqq|||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||CH|||||||||",
                "|||||qqqqqqqqqq|||||",
                "||||qqqJqqqq7qqq||||",
                "||||qPqqqqqqqqMq||||",
                "||||qqqqqqqqqqqq||||",
                "|||||qqqqqqqqqq|||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||BG|||||||||",
                "|||||qqqqqqqqqq|||||",
                "||||qqqJqqqq6qqq||||",
                "||||qPqqqqqqqqMq||||",
                "||ZYqqqqqqqqqqqq||||",
                "|||||qqqqqqqqqq|||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||AF|||||||||",
                "|||||qqqqqqqqqq|||||",
                "||||qqqJqqqq5qqq||||",
                "||||qPqqqqqqqqMq||||",
                "||||qqqqqqqqqqqqNO||",
                "|||||qqqqqqqqqq|||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||xx|||||||||",
                "|||||||||00|||||||||",
                "|||||||qqqqqq|||||||",
                "||||||qqqqqqqq||||||",
                "||||||qSqqqqqq||||||",
                "|||||||qqqqqq|||||||",
                "|||||||||xx|||||||||",
                "|||||||||11|||||||||",
            ],
            entities: &[
                ('1', 'x', Warp(TALLOW, '*', DOWN)),
                ('2', 'x', Warp(LAMPROOM, '1', UP)),
                ('0', 'x', If(When::before(&[CLIMB]), 'x', &It(&ROPE))),
                ('S', 'q', It(&CARD)),
                ('P', 'q', It(&BELL)),
                ('M', 'q', It(&FLASK)),
                ('J', 'q', It(&BITS)),
                ('A', 'x', If(When::before(&[MASTER]), 'x', &Actor(JOSSE, DOWN, master))),
                ('F', 'x', If(When::before(&[MASTER]), 'x', &It(&CORD))),
                ('5', 'q', If(When::after(&[MASTER]), 'q', &Actor(JOSSE, LEFT, master))),
                ('B', 'x', If(When::before(&[MASTER + 1]), 'x', &Actor(MAUD, DOWN, master))),
                ('G', 'x', If(When::before(&[MASTER + 1]), 'x', &It(&CORD))),
                ('6', 'q', If(When::after(&[MASTER + 1]), 'q', &Actor(MAUD, LEFT, master))),
                ('C', 'x', If(When::before(&[MASTER + 2]), 'x', &Actor(look::KEEPER, DOWN, master))),
                ('H', 'x', If(When::before(&[MASTER + 2]), 'x', &It(&CORD))),
                ('7', 'q', If(When::after(&[MASTER + 2]), 'q', &Actor(look::KEEPER, LEFT, master))),
                ('D', 'x', If(When::before(&[MASTER + 3]), 'x', &Actor(AVIS, DOWN, master))),
                ('I', 'x', If(When::before(&[MASTER + 3]), 'x', &It(&CORD))),
                ('8', 'q', If(When::after(&[MASTER + 3]), 'q', &Actor(AVIS, LEFT, master))),
                ('N', 'q', Nook(nooks::HEDGE, skills::Thing::Snag(PRUNE))),
                (
                    'O',
                    'q',
                    Nook(nooks::HEDGE_BOX, skills::Thing::Find(&[Prize::Item(EMBERSEED, 2), Prize::Item(BALM, 3)])),
                ),
                ('Y', 'q', Nook(nooks::DARK, skills::Thing::Snag(SHINE))),
                (
                    'Z',
                    'q',
                    Nook(nooks::DARK_BOX, skills::Thing::Find(&[Prize::Item(BRIGHT, 3), Prize::Item(NIGHTHEART, 1)])),
                ),
            ],
        },
        Map {
            name: "The Lamp Room",
            biome: Biome::Tower,
            tune: Tune::Dawn,
            roof: 0,
            lit_by: F_ALWAYS,
            dark: false,
            wild: &[],
            lvls: (0, 0),
            rows: &[
                "||||||||||||||||||||",
                "||||||||||||||||||||",
                "||||||||||||||||||||",
                "||||||||||||||||||||",
                "||||||||||||||||||||",
                "||||qqqqqqqqqqqq||||",
                "|||qqqqqqLLqqqqqq|||",
                "||qqqqqqqqqqqqqqqq||",
                "||qqqqqTqNqKqqqqqq||",
                "||qqqqqqqqqqqqqqqq||",
                "|||qqqqqqqqqqqqqq|||",
                "||||qqqqqqqqqqqq||||",
                "|||||||||xx|||||||||",
                "|||||||||11|||||||||",
                "||||||||||||||||||||",
            ],
            entities: &[
                ('1', 'x', Warp(LONGWATCH, '2', DOWN)),
                ('L', 'q', It(&GREAT_LAMP)),
                ('N', 'q', It(&IN_HER_CHAIR)),
                ('K', 'q', It(&THIRD)),
                ('T', 'q', It(&TIN)),
            ],
        },
    ],
    patches: &[Patch::Add(TALLOW, &[(6, 1)], '*', '_', If(OPEN, '_', &Warp(LONGWATCH, '1', UP)))],
    duels: DUELS,
    lines: &[Line {
        map: COTTAGE,
        mark: '2',
        when: When::after(&[WON]),
        text: "I got the loaves out at four, and I was back here by six, and nobody in Wickhollow knows a thing \
            about it.\n\
            The lanterns are in the corner, dear. Take one. Somebody's always setting out.",
    }],
    loaded,
    arrive,
    step,
    poke,
    ready,
    ended,
    floor,
    paint,
    bars,
    used,
    save: |g| {
        let w = &g.story.watch;
        if w.nights > 0 || w.tin || w.left() < RATION {
            format!("climb {} {} {}\n", w.nights, w.tin as i32, w.used.map(|u| u.to_string()).join(" "))
        } else {
            String::new()
        }
    },
    load: |g, k, n| {
        if let ("climb", [nights, tin, used @ ..]) = (k, n) {
            (g.story.watch.nights, g.story.watch.tin) = ((*nights).clamp(0, 9999), *tin == 1);
            for (u, v) in g.story.watch.used.iter_mut().zip(used) {
                *u = (*v).clamp(0, RATION);
            }
        }
    },
    ..Feature::PLAIN
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Action, Kin, Rng};
    use crate::common::{mark, moved, press, resume, run, BUTTONS};
    use crate::game::Pad;
    use crate::story::DELUXE;
    use std::collections::{HashMap, VecDeque};

    // ------------------------------------------------------------ how hard it is
    /// Plays whole climbs simply: the strongest move every time, five things from the bag, no swapping by choice.
    /// Returns how many of a hundred reach the sunrise and win, and how many get past each master.
    fn climbs(level: u8, trained: bool, first: u16) -> [u32; 5] {
        const ROUNDS: usize = 800;
        let r = &mut Rng(77);
        let mut g = Game::new(1, None);
        g.story.first = Some(first);
        g.party = vec![Kin::new(first, level); 6];
        let teams: Vec<(Foe, Weather, Vec<(u16, u8)>)> =
            DUELS.iter().map(|d| (Foe::Keeper(d.flag), d.sky.unwrap(), d.line_up(&g))).collect();
        let mut past = [0u32; 5];
        for round in 0..ROUNDS {
            let mut mine: Vec<Kin> = (0..6)
                .map(|i| {
                    let kind = if i == 0 {
                        first
                    } else {
                        [50, 59, 65, 68, 71, 56, 62, 98][(round + i * 3) % 8]
                    };
                    let mut k = Kin::new(grown(kind, level), level);
                    if trained {
                        k.train = [20, 20, level.saturating_sub(40).min(20), level.saturating_sub(60)];
                        k.charm = [WHETSTONE, OAK_BUTTON, WARM_STONE, LAST_WICK, PRISM, FOCUS_KNOT][i];
                        k.hp = k.max_hp();
                    }
                    k
                })
                .collect();
            // Nobody always sends the same one first.
            mine.rotate_left(round % 6);
            let mut left = RATION;
            for (n, (foe, sky, team)) in teams.iter().enumerate() {
                let theirs = team.iter().map(|t| Kin::new(t.0, t.1)).collect();
                let lead = mine.iter().position(|k| k.alive()).unwrap();
                mine.swap(0, lead);
                let mut b = Battle::under(&DELUXE, *sky, *foe, std::mem::take(&mut mine), theirs);
                while b.over.is_none() {
                    if b.need_swap {
                        let i = b.mine.iter().position(|k| k.alive()).unwrap();
                        b.send_in(i);
                        continue;
                    }
                    let me = b.kin(0);
                    let a = if left > 0 && me.hp * 3 < me.max_hp() && n > 0 {
                        left -= 1;
                        Action::Item(HONEY, b.sides[0].at)
                    } else {
                        (0..me.moves.len())
                            .filter(|&i| b.affordable(0, i))
                            .max_by_key(|&i| b.estimate(0, &MOVES[me.moves[i] as usize]) as i32)
                            .map_or(Action::Brace, Action::Move)
                    };
                    b.turn(a, r);
                    b.steps.clear();
                }
                if b.over != Some(Outcome::Won) {
                    break;
                }
                past[n] += 1;
                mine = b.mine.clone();
                for k in &mut mine {
                    if k.alive() {
                        k.hp = (k.hp + k.max_hp() * TEA / 100).min(k.max_hp());
                    }
                }
            }
        }
        past.map(|p| (p * 100 + ROUNDS as u32 / 2) / ROUNDS as u32)
    }

    #[test]
    fn the_whole_watch_is_a_fair_night() {
        for (level, trained) in [(48, false), (46, true), (48, true), (50, true), (60, true), (70, true), (80, true)] {
            for first in [0, 2, 4] {
                let p = climbs(level, trained, first);
                eprintln!(
                    "Long Watch, level {level}, {}, first kin {first}: past each watch {p:?}",
                    if trained { "trained" } else { "untrained" }
                );
                if (level, trained) == (48, true) {
                    assert!((35..=55).contains(&p[4]), "first kin {first}: {}% see the sun, not 35 to 55", p[4]);
                }
                // Neither a walk nor hopeless for those who come back from further on.
                if level > 50 {
                    assert!((25..=85).contains(&p[4]), "level {level}, first kin {first}: {}% see the sun", p[4]);
                }
            }
        }
    }

    // ------------------------------------------------------------ a whole night on the buttons
    /// Everything that has happened by the time the door opens.
    const READY: &[usize] = &[
        F_START,
        F_BEACON,
        F_BEACON + 1,
        F_BEACON + 2,
        F_END,
        2,
        5,
        8,
        20,
        24,
        26,
        222,
        223,
        224,
        225,
        226,
        227,
        228,
        229,
        230,
        231,
        FARWICK_LIT,
        164,
        165,
        166,
        167,
        168,
    ];
    /// Beats anybody.
    fn champions() -> Vec<Kin> {
        [1u16, 100, 103, 94, 91, 198]
            .iter()
            .map(|s| {
                let mut k = Kin::new(*s, 50);
                (k.gift, k.train) = ([15; 4], [20, 20, 0, 10]);
                k.hp = k.max_hp();
                k
            })
            .collect()
    }

    fn novices() -> Vec<Kin> {
        vec![Kin::new(0, 5), Kin::new(6, 5)]
    }

    fn at(map: usize, x: i32, y: i32, d: u8, party: Vec<Kin>, flags: &[&[usize]]) -> Game {
        let mut g = Game::new(9, None);
        g.party = party;
        for f in flags.concat() {
            g.flags[f] = true;
        }
        (g.bag, g.coins) = ([9; N_ITEMS], 1000);
        resume(&format!("{}\ncorrie 1\nfarwick 7\nfirst 0\n", moved(&g.to_save(), map, x, y, d)), 9, 40)
    }

    /// Fights on the buttons: the first move there is enough Focus for, bracing if there is none, and the next kin when
    /// one falls.
    fn fight(g: &mut Game) {
        let mut try_at = 0;
        for i in 0..400_000 {
            let Some(a) = g.arena() else { return };
            if i % 2 == 1 {
                g.tick(0);
                continue;
            }
            let me = a.battle.kin(0);
            let best = (0..me.moves.len())
                .filter(|&m| a.battle.affordable(0, m))
                .max_by_key(|&m| a.battle.estimate(0, &MOVES[me.moves[m] as usize]) as i32);
            g.tick(match a.screen() {
                // After a fall: on to who is next.
                (6, _) => Pad::B,
                (0, _) => Pad::A,
                (1, c) => {
                    if best.is_some() {
                        if c == 0 {
                            Pad::A
                        } else if c > 2 {
                            Pad::UP
                        } else {
                            Pad::LEFT
                        }
                    } else if c == 1 {
                        Pad::A
                    } else if c == 0 {
                        Pad::RIGHT
                    } else if c > 2 {
                        Pad::UP
                    } else {
                        Pad::LEFT
                    }
                }
                (2, c) => {
                    try_at += 1;
                    let w = best.unwrap_or(0);
                    if c == w || try_at % 9 == 8 {
                        Pad::A
                    } else if c / 2 < w / 2 {
                        Pad::DOWN
                    } else if c / 2 > w / 2 {
                        Pad::UP
                    } else if c < w {
                        Pad::RIGHT
                    } else {
                        Pad::LEFT
                    }
                }
                (3, c) => {
                    if a.battle.mine[c].alive() {
                        Pad::A
                    } else {
                        Pad::DOWN
                    }
                }
                _ => Pad::B,
            });
        }
        panic!("endless battle: {}", g.debug());
    }

    /// Uses something from the bag in battle, on whoever is out.
    fn use_in_battle(g: &mut Game, it: usize) {
        for i in 0..20_000 {
            let Some(a) = g.arena() else { panic!("over already") };
            if i % 2 == 1 {
                g.tick(0);
                continue;
            }
            match a.screen() {
                // After a fall: on to who is next.
                (6, _) => g.tick(Pad::B),
                (1, _) => break,
                _ => g.tick(Pad::A),
            };
        }
        while g.arena().unwrap().screen().1 != 2 {
            let c = g.arena().unwrap().screen().1;
            press(g, if c > 2 { Pad::UP } else { Pad::RIGHT });
        }
        press(g, Pad::A);
        for _ in 0..it {
            press(g, Pad::DOWN);
        }
        press(g, Pad::A);
        press(g, Pad::A);
        // Refused: back to the commands.
        if g.arena().unwrap().screen().0 == 4 {
            press(g, Pad::B);
            press(g, Pad::B);
        }
    }

    /// Reads on and says yes until the world is quiet or a battle begins.
    fn read(g: &mut Game) {
        for _ in 0..30_000 {
            if g.idle() || g.in_battle() {
                return;
            }
            press(g, Pad::A);
        }
        panic!("still busy: {}", g.debug())
    }

    fn near(p: (i32, i32), q: (i32, i32)) -> Option<u8> {
        (0..4).find(|d| (p.0 + delta(*d).0, p.1 + delta(*d).1) == q)
    }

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

    fn walk(g: &mut Game, to: (i32, i32)) {
        let map = g.map;
        while g.map == map && (g.x, g.y) != to {
            let d = region(g)
                .get(&to)
                .unwrap_or_else(|| panic!("no way to {to:?} from {},{} on {}", g.x, g.y, g.this_map().name))[0];
            let was = (g.x, g.y);
            for _ in 0..40 {
                g.tick(BUTTONS[d as usize]);
                if (g.x, g.y) != was {
                    break;
                }
            }
            run(g, 0, 40);
            if g.map == map && (g.x, g.y) != to {
                read(g);
            }
        }
    }

    fn face_up_to(g: &mut Game, to: (i32, i32)) {
        let r = region(g);
        let (p, _) = r
            .iter()
            .filter(|(p, _)| near(**p, to).is_some())
            .min_by_key(|(p, v)| (v.len(), **p))
            .unwrap_or_else(|| panic!("can't get to {to:?} on {}", g.this_map().name));
        walk(g, *p);
        let d = near((g.x, g.y), to).unwrap();
        for _ in 0..6 {
            if g.dir == d {
                break;
            }
            press(g, BUTTONS[d as usize]);
        }
        run(g, 0, 20);
    }

    fn touch(g: &mut Game, to: (i32, i32)) {
        face_up_to(g, to);
        press(g, Pad::A);
        read(g);
    }

    /// Up from the rope to the battle with this master, winning everything on the way.
    fn climb_to(g: &mut Game, k: usize) {
        for (i, c) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
            if g.map == LAMPROOM || g.flags[MASTER + i] {
                continue;
            }
            touch(g, mark(LONGWATCH, c));
            assert_eq!(g.arena().unwrap().battle.foe, Foe::Keeper(MASTER + i));
            if k == MASTER + i {
                return;
            }
            g.finish(Outcome::Won);
            read(g);
        }
        if g.map != LAMPROOM {
            walk(g, (9, 1));
            run(g, 0, 60);
        }
        touch(g, mark(LAMPROOM, 'N'));
        assert_eq!(g.arena().unwrap().battle.foe, Foe::Keeper(WON));
    }

    /// All the player owns that a climb could cost them.
    fn purse(g: &Game) -> ([i32; N_ITEMS], i32, usize) {
        (g.bag, g.coins, g.party.len() + g.lodge.len())
    }

    fn mended(g: &Game) -> bool {
        g.party.iter().all(|k| k.hp == k.max_hp() && k.status == Status::Fine)
    }

    /// From the foot of the Tallow Light to Ada's lamp, with every battle fought and the game closed at every turn.
    #[test]
    fn the_whole_story_to_its_end() {
        let mut g = at(TALLOW, 6, 4, UP, champions(), &[READY, &[196]]);
        walk(&mut g, (6, 1));
        run(&mut g, 0, 60);
        assert_eq!((g.map, g.y, g.flags[CLIMB]), (LONGWATCH, 45, false));
        for c in ['S', '0'] {
            if c == 'S' {
                touch(&mut g, mark(LONGWATCH, c));
            } else {
                walk(&mut g, (9, 41));
                touch(&mut g, (9, 40));
            }
        }
        assert!(g.flags[CLIMB]);
        for (i, c) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
            g = resume(&g.to_save(), 9, 40);
            assert!(g.flags[CLIMB] && !region(&g).contains_key(&(9, 1)), "master {i} can be walked round");
            touch(&mut g, mark(LONGWATCH, c));
            assert_eq!(g.arena().unwrap().battle.foe, Foe::Keeper(MASTER + i));
            fight(&mut g);
            assert!(g.flags[MASTER + i], "lost to master {i}");
            read(&mut g);
            for c in ['J', 'P', 'M', '5', '6', '7', '8'] {
                let p = (0..46)
                    .flat_map(|y| (0..20).map(move |x| (x, y)))
                    .find(|p| MAPS[LONGWATCH].raw(p.0, p.1) == c && watch_at(p.1) == i + 1);
                if let Some(p) = p {
                    face_up_to(&mut g, p);
                    press(&mut g, Pad::A);
                    for _ in 0..3000 {
                        if g.idle() {
                            break;
                        }
                        press(&mut g, Pad::B);
                    }
                }
            }
            assert!(g.flags[CLIMB]);
        }
        walk(&mut g, (9, 1));
        run(&mut g, 0, 60);
        assert_eq!(g.map, LAMPROOM);
        for c in ['T', 'K', 'L'] {
            touch(&mut g, mark(LAMPROOM, c));
        }
        g = resume(&g.to_save(), 9, 40);
        // Nana Tallow takes some beating: from the last landing on as often as it takes.
        let eve = g.to_save();
        for n in 0..30 {
            touch(&mut g, mark(LAMPROOM, 'N'));
            fight(&mut g);
            if g.flags[WON] {
                break;
            }
            assert!(n < 29 && !g.flags[CLIMB] && (g.map, g.x, g.y) == FOOT);
            g = resume(&eve, 9, 40);
            for _ in 0..n * 7 + 3 {
                g.rng.next();
            }
        }
        // Won before a word is read, prizes and all.
        let mut h = resume(&g.to_save(), 9, 40);
        assert!(
            h.flags[WON]
                && !h.flags[CLIMB]
                && !(MASTER..CLIMB).any(|f| h.flags[f])
                && h.coins == 6000
                && h.charms[LAST_WICK as usize] == g.charms[LAST_WICK as usize] + 1
        );
        read(&mut g);
        assert!(
            g.story.watch.tin && g.story.watch.nights == 1 && (g.map, g.x, g.y) == (TALLOW, 6, 3) && mended(&g),
            "{}",
            g.debug()
        );
        // Whoever closed it there sees the tin and the morning once, without a second prize.
        read(&mut h);
        assert!(h.story.watch.tin && h.map == TALLOW && purse(&h) == purse(&g));
        assert!(crate::menus::guide::next_step(&g).contains("letter"));
        // Corrie is still there, coat and all.
        touch(&mut g, mark(TALLOW, 'a'));
        // The letter goes to Farwick, and Wickerlorn comes along.
        let mut g = resume(&moved(&g.to_save(), FARWICK, 1, 12, RIGHT), 9, 40);
        read(&mut g);
        assert!(!g.flags[REPLY]);
        touch(&mut g, mark(FARWICK, 'A'));
        assert!(g.flags[REPLY] && resume(&g.to_save(), 9, 40).flags[REPLY]);
        g.party.pop();
        face_up_to(&mut g, mark(FARWICK, 'E'));
        press(&mut g, Pad::A);
        for _ in 0..4000 {
            if g.idle() {
                break;
            }
            let b = if g.asked() { Pad::START } else { Pad::A };
            press(&mut g, b);
        }
        assert!(g.flags[crate::flags::farwick::FRIEND] && g.party.iter().any(|k| k.kind == WICKERLORN));
        assert!(!crate::menus::guide::next_step(&g).contains("Ada"));
        // And another night, any time, for a smaller prize.
        let mut g = resume(&moved(&g.to_save(), LONGWATCH, 9, 41, UP), 9, 40);
        touch(&mut g, (9, 40));
        climb_to(&mut g, WON);
        let had = g.coins;
        g.finish(Outcome::Won);
        read(&mut g);
        assert!(g.story.watch.nights == 2 && g.map == TALLOW && g.coins == had + 1500 && g.flags[REPLY]);
        assert_eq!(
            resume(&g.to_save(), 9, 40).story.watch,
            State { hour: g.story.watch.hour, next: g.story.watch.next, ..g.story.watch.clone() }.saved()
        );
    }
    impl State {
        fn saved(&self) -> State {
            State { nights: self.nights, tin: self.tin, used: self.used, ..Default::default() }
        }
    }

    /// Five things from the bag, whether in battle or on the stairs, and every one of them back again afterwards.
    #[test]
    fn five_things_and_all_of_them_back() {
        let start = |party| {
            let mut g = at(LONGWATCH, 9, 41, UP, party, &[READY]);
            touch(&mut g, (9, 40));
            assert!(g.flags[CLIMB]);
            g
        };
        let mut g = start(champions());
        let had = purse(&g);
        climb_to(&mut g, MASTER);
        assert_eq!(g.arena().unwrap().battle.ration, Some(5));
        // Hurt first, so that there's something to mend. A lantern offered to a keeper's kin costs nothing.
        for _ in 0..2 {
            if let Some(k) = g.arena_mine() {
                k[0].hp = 40;
            }
            use_in_battle(&mut g, HONEY);
        }
        assert_eq!(g.arena().unwrap().battle.ration, Some(3));
        // Closing the game here goes back to before the battle.
        let h = resume(&g.save_out.clone().unwrap(), 9, 40);
        assert!(h.flags[CLIMB] && purse(&h).0 == had.0 && h.story.watch.left() == 5);
        g.finish(Outcome::Won);
        read(&mut g);
        assert!(g.story.watch.left() == 3 && g.bag[HONEY] == had.0[HONEY] - 2 && g.flags[MASTER]);
        assert_eq!(resume(&g.to_save(), 9, 40).story.watch.left(), 3);
        // Two more on the stairs, through the menus. A sixth is refused, there and in battle.
        for k in &mut g.party {
            k.hp = 10;
        }
        press(&mut g, Pad::START);
        press(&mut g, Pad::DOWN);
        press(&mut g, Pad::A);
        press(&mut g, Pad::A);
        for _ in 0..3 {
            press(&mut g, Pad::A);
        }
        assert_eq!((g.story.watch.left(), g.bag[DEW]), (0, had.0[DEW] - 3));
        for _ in 0..4 {
            press(&mut g, Pad::A);
        }
        assert_eq!((g.story.watch.left(), g.bag[DEW]), (0, had.0[DEW] - 3));
        for _ in 0..4 {
            press(&mut g, Pad::B);
        }
        assert!(g.idle() && bars(&g, "Bag").is_some() && bars(&g, "Craft").is_some() && bars(&g, "Kin").is_none());
        let full = g.to_save();
        climb_to(&mut g, MASTER + 1);
        if let Some(k) = g.arena_mine() {
            k[0].hp = 40;
        }
        use_in_battle(&mut g, HONEY);
        assert_eq!((g.arena().unwrap().battle.ration, g.bag[HONEY]), (Some(0), had.0[HONEY] - 2));
        // Losing gives everything back, at once.
        g.finish(Outcome::Lost);
        for g in [&g, &resume(&g.to_save(), 9, 40)] {
            assert!(purse(g) == had && mended(g) && !g.flags[CLIMB] && !g.flags[MASTER] && (g.map, g.x, g.y) == FOOT);
        }
        read(&mut g);
        assert_eq!(g.home, resume(&full, 9, 40).home);
        touch(&mut g, (9, 41 - 1));
        assert!(g.flags[CLIMB]);
        // So does the bell, and so does the way out, on foot or asked.
        let mut g = resume(&full, 9, 40);
        touch(&mut g, (5, 34));
        assert!(purse(&g) == had && mended(&g) && !g.flags[CLIMB] && (g.map, g.x, g.y) == FOOT);
        let mut g = resume(&full, 9, 40);
        walk(&mut g, (9, 45));
        read(&mut g);
        assert!(purse(&g) == had && !g.flags[CLIMB] && (g.map, g.x, g.y) == FOOT);
        let mut g = resume(&full, 9, 40);
        walk(&mut g, (9, 45));
        for _ in 0..200 {
            if g.idle() {
                break;
            }
            press(&mut g, Pad::B);
        }
        assert!(g.flags[CLIMB]);
        walk(&mut g, (9, 46));
        run(&mut g, 0, 60);
        assert!(purse(&g) == had && mended(&g) && !g.flags[CLIMB] && g.map == TALLOW);
        assert!(!resume(&g.to_save(), 9, 40).flags[CLIMB]);
        // Anyone at all can lose without harm.
        let mut g = start(novices());
        let had = purse(&g);
        touch(&mut g, mark(LONGWATCH, 'A'));
        fight(&mut g);
        assert!(purse(&g) == had && mended(&g) && (g.map, g.x, g.y) == FOOT);
    }

    /// Tea is for those still standing, and nobody else.
    #[test]
    fn tea_is_for_those_still_standing() {
        let mut g = at(LONGWATCH, 9, 41, UP, champions(), &[READY]);
        touch(&mut g, (9, 40));
        climb_to(&mut g, MASTER);
        let k = g.arena_mine().unwrap();
        (k[0].hp, k[1].hp, k[2].hp) = (10, 0, k[2].max_hp() - 1);
        let max: Vec<i32> = k.iter().map(|k| k.max_hp()).collect();
        g.finish(Outcome::Won);
        assert_eq!([g.party[0].hp, g.party[1].hp, g.party[2].hp], [10 + max[0] * 3 / 10, 0, max[2]]);
    }

    /// The door opens for anyone who has done it all, in any order, and for nobody else.
    #[test]
    fn the_door_waits_for_every_light() {
        let g = at(TALLOW, 6, 4, UP, champions(), &[READY]);
        for f in OPEN.on {
            let mut g = resume(&g.to_save(), 9, 40);
            g.flags[*f] = false;
            assert!(!matches!(g.here(TALLOW, 6, 1), Some(Warp(..))) && !g.blocked(TALLOW, 6, 1));
        }
        for lit in [false, true] {
            let mut g = resume(&g.to_save(), 9, 40);
            g.flags[FARWICK_LIT] = lit;
            walk(&mut g, (6, 2));
            if lit {
                continue;
            }
            walk(&mut g, (6, 1));
            touch(&mut g, (6, 0));
            assert_eq!(g.map, TALLOW);
        }
    }

    /// A save from anywhere on the stairs, at any point and with any flags, loads and leads out again.
    #[test]
    fn nobody_is_shut_in() {
        for n in 0..=6 {
            // 0: no climb. Then one with 0 to 4 masters beaten. Then won, with the tin still to be opened.
            let mut g = at(TALLOW, 6, 4, UP, novices(), &[READY]);
            if (1..6).contains(&n) {
                g.flags[CLIMB] = true;
                for i in 0..n - 1 {
                    g.flags[MASTER + i] = true;
                }
                g.story.watch.used = [1, 0, 2, 0, 0, 0];
            }
            if n == 6 {
                g.flags[WON] = true;
            }
            for map in [LONGWATCH, LAMPROOM] {
                let m = &MAPS[map];
                for y in 0..m.h() {
                    for x in 0..m.w() {
                        if solid(m.tile(x, y)) || m.ent(x, y).is_some() {
                            continue;
                        }
                        let mut h = resume(&moved(&g.to_save(), map, x, y, DOWN), 9, 40);
                        read(&mut h);
                        if h.map == TALLOW {
                            assert!(n == 6 && h.story.watch.tin && map == LAMPROOM);
                            continue;
                        }
                        assert_eq!(
                            h.flags[CLIMB],
                            (1..6).contains(&n) && (n - 1..4).all(|i| !past(map, y, i)),
                            "{x},{y} with {n}"
                        );
                        if !h.flags[CLIMB] {
                            assert!(h.story.watch.left() == RATION && watch_at(h.y) == 0);
                        }
                        if h.map == LAMPROOM {
                            assert!(region(&h).contains_key(&(9, 13)));
                            continue;
                        }
                        // Someone saved above a master who isn't beaten can still go down, or ring.
                        let r = region(&h);
                        assert!(
                            r.contains_key(&(9, 46))
                                || r.keys().any(|p| m.raw(p.0 - 1, p.1) == 'P'
                                    || m.raw(p.0 + 1, p.1) == 'P'
                                    || m.raw(p.0, p.1 - 1) == 'P'
                                    || m.raw(p.0, p.1 + 1) == 'P'),
                            "{x},{y} with {n}"
                        );
                    }
                }
            }
        }
        // A climb found anywhere else is over, and gives back what it took. So is one from a silly save.
        let mut g = at(WICK, 6, 9, DOWN, novices(), &[READY]);
        let had = g.bag;
        (g.flags[CLIMB], g.flags[MASTER], g.story.watch.used) = (true, true, [2, 1, 0, 0, 0, 0]);
        let h = resume(&g.to_save(), 9, 40);
        assert!(
            !h.flags[CLIMB]
                && !h.flags[MASTER]
                && h.bag[0] == had[0] + 2
                && h.bag[1] == had[1] + 1
                && !h.to_save().contains("climb")
        );
        for l in ["climb", "climb x", "climb 1", "climb -4 7 99 -99 3", "climb 0 0 1 1 1 1 1 1 1 1"] {
            let mut h = resume(&format!("{}\n{l}\n", at(WICK, 6, 9, DOWN, novices(), &[READY]).to_save()), 9, 40);
            read(&mut h);
            assert!(!h.flags[CLIMB] && h.story.watch.left() == RATION);
        }
    }

    /// Buttons at random, for a long while. Every save made on the way loads, and nothing has gone from the bag that
    /// isn't on the list.
    #[test]
    fn mashing_about_never_loses_anything() {
        for seed in 1..5u64 {
            let mut party = champions();
            if seed % 2 == 0 {
                for k in &mut party {
                    *k = Kin::new(k.kind, 44);
                }
            }
            let mut g = at(LONGWATCH, 9, 41, UP, party, &[READY]);
            touch(&mut g, (9, 40));
            for i in [80, 81, 82, 83] {
                g.cleared[i] = true;
            }
            let own = |g: &Game| -> Vec<i32> { (0..N_BATTLE).map(|i| g.bag[i] + g.story.watch.used[i]).collect() };
            let (had, r) = (own(&g), &mut Rng(seed));
            let mut saves = 0;
            for _ in 0..40_000 {
                let b =
                    [Pad::UP, Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT, Pad::A, Pad::A, Pad::A, Pad::B, Pad::START]
                        [r.below(10) as usize];
                run(&mut g, b, 1 + r.below(12) as usize);
                g.tick(0);
                if !g.in_world() && !g.in_battle() || !matches!(g.map, LONGWATCH | LAMPROOM) || g.flags[WON] {
                    break;
                }
                if let Some(s) = g.save_out.take() {
                    saves += 1;
                    let h = resume(&s, 9, 40);
                    assert!(
                        own(&h) == had
                            && h.story.watch.used.iter().sum::<i32>() <= RATION
                            && h.party.len() == 6
                            && h.coins == 1000,
                        "{seed}: {:?} {had:?}",
                        own(&h)
                    );
                }
            }
            assert!(saves > 0);
        }
    }

    #[test]
    fn words_fit_and_can_be_printed() {
        let g = at(LAMPROOM, 9, 11, UP, novices(), &[READY, &[CLIMB]]);
        for n in 0..=RATION {
            let mut g = resume(&g.to_save(), 9, 40);
            g.story.watch.used[0] = n;
            for e in ["Bag", "Craft"] {
                if let Some(s) = bars(&g, e) {
                    assert!(text_w(s) < 280 && s.chars().all(has_glyph));
                }
            }
        }
        for h in HOURS {
            assert!(text_w(h) < 280 && h.chars().all(has_glyph), "{h}");
        }
        assert_eq!([46, 37, 36, 28, 27, 19, 18, 10, 9, 0].map(watch_at), [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]);
        for first in [0, 2, 4] {
            let mut g = Game::new(1, None);
            g.story.first = Some(first);
            let t = nana_team(&g);
            assert!(
                t.len() == 5
                    && ![first + 1, grown(super::super::edge_kin(first), 50)].contains(&t[4].0)
                    && matches!(t[4].0, 1 | 3 | 5)
            );
        }
    }
}
