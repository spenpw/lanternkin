//! Two lanterns: people who battle side by side. Four pairs stand about the island and want two kin of the player's at
//! once. On the green at Saltspire, Quill finds the player a partner for one battle each market day.
//!
//! The rules of two against two are in `battle::pair`. What makes a duel one is `Duel::pair`.
use crate::battle::Ally;
use crate::data::{look, Keeper, Look};
use crate::features::Feature;
pub use crate::flags::pairs::*;
use crate::game::{Event, Game, N_CHARMS};
use crate::kin::{Kin, MAX_LEVEL};
use crate::story::{grown, Duel, Pair};
use crate::world::maps::{Entity::*, *};
use crate::world::patches::Patch;

pub static FEATURE: Feature = Feature {
    duels: &[
        two(TWINS, NIP_AND_TUCK, 2, (70, 95)),
        two(NETS, JOSS_AND_BREE, 3, (65, 90)),
        two(SISTERS, ODE_AND_ELEGY, 3, (60, 85)),
        two(FLAMES, AGNES_AND_ROOK, 3, (55, 85)),
        Duel {
            team: Some(challengers),
            friendly: Some(
                "Lamps down! That was a fine one to lose. Your kin are mended, and I'll find you two again.",
            ),
            pair: Pair::With(partner),
            ..Duel::new(TANDEM, BOTH_CORNERS, (65, 95))
        },
    ],
    patches: &[
        Patch::Add(FERN, &[(12, 13)], 'A', '.', Keeper(TWINS, DOWN)),
        Patch::Add(FERN, &[(13, 13)], 'B', '.', Actor(TUCK, DOWN, |g, _| g.meet_pair(TWINS))),
        Patch::Add(SHORE, &[(31, 1)], 'A', '.', Keeper(NETS, DOWN)),
        Patch::Add(SHORE, &[(32, 1)], 'B', '.', Actor(BREE, DOWN, |g, _| g.meet_pair(NETS))),
        Patch::Add(MARSH, &[(3, 11)], 'A', '.', Keeper(SISTERS, DOWN)),
        Patch::Add(MARSH, &[(4, 11)], 'B', '.', Actor(ELEGY, DOWN, |g, _| g.meet_pair(SISTERS))),
        Patch::Add(RIME, &[(13, 15)], '<', '.', Keeper(FLAMES, DOWN)),
        Patch::Add(RIME, &[(14, 15)], '>', '.', Actor(ROOK, DOWN, |g, _| g.meet_pair(FLAMES))),
        Patch::Add(SALT, &[(22, 1)], '<', '.', Actor(QUILL, DOWN, |g, _| g.meet_quill())),
        Patch::Add(SALT, &[(23, 1)], '>', '.', Actor(PIPPA, DOWN, |g, _| g.meet_scorekeeper())),
    ],
    save: |g| match g.tandem {
        Tandem { wins: 0, last: 0 } => String::new(),
        Tandem { wins, last } => format!("tandem {wins} {last}\n"),
    },
    load: |g, key, numbers| {
        if let ("tandem", [wins, last]) = (key, numbers) {
            g.tandem = Tandem { wins: (*wins).clamp(0, 9999), last: (*last).max(0) };
        }
    },
    forget: |g| g.tandem = Tandem::default(),
    greet: |g, who| match who {
        Keeper(keeper, _) if g.lacks_a_second(*keeper) && !g.flags[*keeper] => {
            g.ask_for_two(*keeper);
            true
        }
        _ => false,
    },
    beaten: |g, keeper, _| {
        if keeper == TANDEM {
            g.tandem_won();
        }
    },
    ..Feature::PLAIN
};

/// What the save remembers of the battles at Saltspire.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tandem {
    pub wins: i32,
    /// The market day after the last one won on, so that 0 is never.
    pub last: i32,
}

/// Every so many wins there is a charm.
const CHARM_EVERY: i32 = 3;

const TUCK: Look = look::wear(look::CAP, [0xc86a3a, 0xe0b040, 0xf0c49c, 0x4a4f6a]);
const BREE: Look = look::wear(look::BUN, [0x3a2a24, 0x3f9a9a, 0xa87048, 0x4a4038]);
const ELEGY: Look = look::wear(look::LONG, [0x2a2a3a, 0x5a5a8a, 0xe8c4a8, 0x2f2f4a]);
const ROOK: Look = look::wear(look::SHORT, [0xd8d4dc, 0x7a3a3a, 0xc08a64, 0x3f3a4a]);
const QUILL: Look = look::wear(look::HOOD, [0x5a4a7a, 0xd0a040, 0xd8a47c, 0x3a3450]);
const PIPPA: Look = look::wear(look::BUN, [0xb8703a, 0x7fae5a, 0xf4cda8, 0x5a4a40]);

const fn two(flag: usize, who: Keeper, sight: i32, target: (u32, u32)) -> Duel {
    Duel { pair: Pair::Two, sight, ..Duel::new(flag, who, target) }
}

const NIP_AND_TUCK: Keeper = Keeper {
    name: "Twins Nip and Tuck",
    look: look::wear(look::CAP, [0xc86a3a, 0x4f8fc8, 0xf0c49c, 0x4a4f6a]),
    intro: "We do everything together! Two of us, two of ours. So we need two of yours!",
    beaten: "We lost... together!",
    after:
        "Pick who your kin goes for. If you both pick the same one, it hasn't got a chance. That's how we do chores.",
    pay: 120,
    skill: 35,
    team: &[(112, 6), (104, 6)],
    beacon: None,
};

const JOSS_AND_BREE: Keeper = Keeper {
    name: "Netters Joss and Bree",
    look: look::wear(look::SHORT, [0x6a4a30, 0xd87a4a, 0xc08a60, 0x3f4f6a]),
    intro: "One of us holds the net, the other hauls. It works on fish. Shall we see if it works on you?",
    beaten: "Well, there's a hole in that net.",
    after: "A big wave doesn't ask who it's for. Some moves are like that: they reach both at once.",
    pay: 420,
    skill: 45,
    team: &[(92, 15), (20, 15), (149, 14)],
    beacon: None,
};

const ODE_AND_ELEGY: Keeper = Keeper {
    name: "Sisters Ode and Elegy",
    look: look::wear(look::LONG, [0xe8e0d0, 0x9a7ac8, 0xe8c4a8, 0x4a3f6a]),
    intro: "I sing the high part. She sings the low part. The Hush has never once got a word in.",
    beaten: "And there the song ends. Rather prettily, I thought.",
    after: "A song that warms one kin warms the one beside it as well. Try it, when you have two out.",
    pay: 640,
    skill: 65,
    team: &[(17, 21), (15, 21), (206, 20)],
    beacon: None,
};

const AGNES_AND_ROOK: Keeper = Keeper {
    name: "Agnes and Rook Ember",
    look: look::wear(look::BUN, [0xe4dfe6, 0xc8503a, 0xe8b890, 0x4a3a44]),
    intro: "Forty winters we've kept one hearth. He burns low, I burn high. Come and warm your hands!",
    beaten: "Forty winters, and still we find something new to lose at. Come on, love. Soup.",
    after: "Never mind who's stronger. Mind who's cold, and stand next to them.",
    pay: 1500,
    skill: 72,
    team: &[(58, 40), (82, 40), (99, 37), (212, 37)],
    beacon: None,
};

const BOTH_CORNERS: Keeper = Keeper {
    name: "The other two",
    look: QUILL,
    intro: "",
    beaten: "Well fought! You two shine better together than we do.",
    after: "",
    pay: 0,
    skill: 60,
    team: &[],
    beacon: None,
};

/// Those who like to be somebody's partner: their names, what they say of themselves, and what they bring.
const PARTNERS: [(&str, &str, [u16; 2]); 4] = [
    ("Sorcha", "Sorcha is small, quick, and has never once waited her turn.", [68, 176]),
    ("Barge Ned", "Ned is slow to start and slower to stop. Stand behind him.", [65, 80]),
    ("Tilda", "Tilda knows every plant on the island, and what each of them does to people.", [53, 107]),
    ("Old Ambrose", "Ambrose dozes off between turns. His kin don't.", [77, 98]),
];

/// Who stands across from the player and their partner: the first of each day's four, and then the rest.
const CHALLENGERS: [[u16; 5]; 4] =
    [[101, 92, 62, 26, 18], [59, 137, 86, 188, 118], [12, 40, 161, 243, 114], [89, 56, 142, 178, 95]];

fn best(g: &Game) -> u8 {
    g.party.iter().map(|kin| kin.level).max().unwrap_or(5).clamp(5, MAX_LEVEL)
}

fn today(g: &Game) -> usize {
    g.village.day().max(0) as usize
}

fn challengers(g: &Game) -> Vec<(u16, u8)> {
    let level = best(g);
    CHALLENGERS[today(g) % CHALLENGERS.len()].map(|kind| (grown(kind, level), level)).to_vec()
}

fn partner(g: &Game) -> Ally {
    let (name, _, team) = PARTNERS[today(g) % PARTNERS.len()];
    let level = best(g).saturating_sub(1);
    Ally {
        name,
        skill: 75,
        team: team.map(|kind| Kin::new(grown(kind, level), level)).to_vec(),
    }
}

impl Game {
    /// A pair needs two kin to battle against, and the player has fewer that are well.
    pub(crate) fn lacks_a_second(&self, keeper: usize) -> bool {
        let two = crate::story::duel(keeper).is_some_and(|duel| matches!(duel.pair, Pair::Two));
        two && self.party.iter().filter(|kin| kin.alive()).count() < 2
    }

    pub(crate) fn ask_for_two(&mut self, keeper: usize) {
        let name = crate::story::keeper(keeper).map_or("", |who| who.name);
        self.say(&format!(
            "{name}: There are two of us! Come back with two kin who are up to it, and we'll have a go."
        ));
    }

    /// Talking to the one of a pair who doesn't keep watch.
    pub(crate) fn meet_pair(&mut self, flag: usize) {
        if self.flags[flag] {
            let Some(who) = crate::story::keeper(flag) else { return };
            self.say(&format!("{}: {}", who.name, who.after));
        } else if self.lacks_a_second(flag) {
            self.ask_for_two(flag);
        } else {
            self.duel(flag);
        }
    }

    fn meet_quill(&mut self) {
        if self.tandem.last == today(self) as i32 + 1 {
            return self.say(
                "Quill: That's today's battle, and it's yours! Come back next market day. I'll find you someone new.",
            );
        }
        if !self.can_fight() {
            return self.say("Quill: Your kin look worn out. The hearth first, then the glory.");
        }
        let (name, about, _) = PARTNERS[today(self) % PARTNERS.len()];
        self.say(
            "Quill: Two Lanterns, that's what we play here! You and a partner, side by side, against another two. \
            Losing costs nothing but the bragging.",
        );
        self.say(&format!("Quill: You'd be with {name} today. {about}"));
        let question = format!("Battle side by side with {name}?");
        self.events.push_back(Event::Ask(question, vec![Event::Do(|g| g.duel(TANDEM))]));
    }

    fn meet_scorekeeper(&mut self) {
        let wins = self.tandem.wins;
        self.say(&match wins {
            0 => "Pippa: I keep the score! You haven't got one yet. Ask Quill for a partner.".into(),
            _ => {
                let left = CHARM_EVERY - wins % CHARM_EVERY;
                let (s, more) = (if wins == 1 { "" } else { "s" }, if left == 1 { "win" } else { "wins" });
                format!("Pippa: You've won {wins} time{s}, I've got it written down. {left} more {more} and there's a charm in it!")
            }
        });
    }

    /// Quill's battles are never won for good, so the flag goes out again.
    fn tandem_won(&mut self) {
        self.flags[TANDEM] = false;
        self.tandem = Tandem { wins: self.tandem.wins + 1, last: today(self) as i32 + 1 };
        self.mend_all();
        self.events.push_back(Event::Pay(60 + best(self) as i32 * 10));
        if self.tandem.wins % CHARM_EVERY == 0 {
            let charm = 1 + self.rng.below(N_CHARMS as u32 - 1) as u8;
            self.say("Pippa: That's another three! Here, this is for you.");
            self.events.push_back(Event::Charm(charm));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Outcome;
    use crate::game::Pad;

    fn on(map: usize, (x, y): (i32, i32), party: &[u8]) -> Game {
        let mut g = Game::new(3, None);
        g.party = party.iter().map(|&level| Kin::new(77, level)).collect();
        (g.flags[F_START], g.drawing) = (true, false);
        (g.map, g.x, g.y, g.from, g.tail, g.dir) = (map, x, y, (x, y), (x, y, 0), UP);
        g.mode = crate::game::Mode::World;
        g
    }

    /// Presses A until a battle begins, or gives up.
    fn talk(g: &mut Game) -> bool {
        for frame in 0..2400 {
            g.tick(if frame % 8 == 0 { Pad::A } else { 0 });
            if g.in_battle() {
                return true;
            }
        }
        false
    }

    #[test]
    fn a_pair_wants_two_kin_and_says_so() {
        for spot in [(12, 14), (13, 14)] {
            let mut g = on(FERN, spot, &[9]);
            assert!(!talk(&mut g) && !g.flags[TWINS]);
            let mut g = on(FERN, spot, &[9, 9]);
            assert!(talk(&mut g));
            let battle = &g.arena().unwrap().battle;
            assert!(battle.pair && battle.commanded().len() == 2 && battle.foes_of(0).len() == 2);
        }
    }

    #[test]
    fn quill_finds_a_partner_once_a_day_and_nobody_strange_stays_in_the_party() {
        let mut g = on(SALT, (22, 2), &[20]);
        assert!(talk(&mut g));
        assert_eq!(g.arena().unwrap().battle.commanded().len(), 1);
        g.finish(Outcome::Won);
        for frame in 0..4000 {
            g.tick(if frame % 8 == 0 && !g.idle() { Pad::A } else { 0 });
        }
        assert_eq!((g.party.len(), g.tandem.wins, g.flags[TANDEM]), (1, 1, false));
        let again = Game::new(3, Some(&g.to_save()));
        assert_eq!(again.tandem, g.tandem);
        assert!(!talk(&mut g), "only once a day");
        g.village.pass(5000);
        assert!(talk(&mut g));
        g.finish(Outcome::Lost);
        for frame in 0..4000 {
            g.tick(if frame % 8 == 0 && !g.idle() { Pad::A } else { 0 });
        }
        assert!(g.party.len() == 1 && g.party[0].alive() && g.tandem.wins == 1 && g.map == SALT);
    }

    #[test]
    fn taking_back_an_order_puts_the_item_back_in_the_bag() {
        let mut g = on(FERN, (12, 14), &[9, 9]);
        g.bag[0] = 2;
        g.party[0].hp = 3;
        assert!(talk(&mut g));
        let screen = |g: &Game| g.arena().unwrap().screen();
        while screen(&g).0 != 1 {
            g.tick(Pad::A);
            g.tick(0);
        }
        let press = |g: &mut Game, pad: u16| {
            g.tick(pad);
            g.tick(0);
        };
        // Over to the bag, the first thing in it, on the first kin.
        for pad in [Pad::RIGHT, Pad::RIGHT, Pad::A, Pad::A, Pad::A] {
            press(&mut g, pad);
        }
        assert_eq!((g.bag[0], screen(&g).0), (1, 1), "the second kin is asked next");
        press(&mut g, Pad::B);
        assert_eq!((g.bag[0], screen(&g)), (2, (1, 2)), "back to the first");
        press(&mut g, Pad::B);
        assert_eq!(g.bag[0], 2, "only once");
    }
}
