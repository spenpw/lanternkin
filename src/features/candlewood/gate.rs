//! The way in: the gate, its keeper, and how a visit begins and ends for the rest of the game.
use super::*;
use crate::features::Feature;

// ---------------------------------------------------------------------------- the gate
/// What the keeper can be asked for.
#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Enter,
    Resume,
    Book,
    Gift,
}

const TOLD: &str = "Shh. That's a very loud lantern.\n\
    I'm Dimity, and this is Candlewood. The kin in there are so shy that lantern light sends them running. Nobody \
    battles here. Nobody even raises their voice.\n\
    Leave your lantern and your kin by my stove. You go in with one candle, and you come out when it burns down.\n\
    Let a kin see your flame from far off. When it knows the light, shade it with your hand, creep right up while it \
    isn't looking, and show it the flame again.\n\
    Walk, don't run. Running makes the candle gutter, and they can hear you.";
const HELLO: &[(usize, &str)] = &[
    (F_ALWAYS, "Shh. There you are."),
    (F_BEACON + 1, "Shh. I can see the Kiln Light from my chimney. They like it. It's a long way off."),
    (F_BEACON + 2, "Shh. Three beacons, and not one of them shines in here. That's just as it should be."),
    (
        F_END,
        "Shh. So the Hush only wanted company. My lot could have told you that, if you'd stood still long enough.",
    ),
];

/// How Candlewood joins the rest of the world: one map, numbered after the story's own.
pub static FEATURE: Feature = Feature {
    maps: &[GATE_MAP],
    save: |g| g.wood.to_save(),
    load: |g, key, n| {
        if key == "candlewood" {
            g.wood.load(n);
        }
    },
    forget: |g| g.wood = Default::default(),
    enter: |g, _| g.wood_arrived(),
    touch: Game::wood_meet,
    ..Feature::PLAIN
};

pub const GATE_MAP: Map = Map {
    name: "Candlewood",
    biome: Biome::Forest,
    tune: Tune::Whisper,
    roof: 0x5a6a58,
    lit_by: F_BEACON,
    dark: false,
    wild: &[
        (51, 1),
        (54, 1),
        (150, 1),
        (201, 1),
        (0, 1),
        (173, 1),
        (4, 1),
        (193, 1),
        (2, 1),
        (113, 1),
        (246, 1),
        (224, 1),
    ],
    lvls: LVLS,
    rows: &[
        "TTTTTTTTTT::TTTTTTTTTT",
        "TTTTTTTTTT::TTTTTTTTTT",
        "TTTTTTTTT.::.TTTTTTTTT",
        "TTTTT.fffLGGLfff.TTTTT",
        "TTTT......::......TTTT",
        "TTT.RRRR..::.K..,..TTT",
        "TTT.RRRR.,::...B....TT",
        "TT..WwWW..::........TT",
        "TT..WWwW.:::....,,..TT",
        "TT....::::::...,,,,.TT",
        "TT.,......::....,,..TT",
        "TTT.......::..,....TTT",
        "TTTT,.....::......TTTT",
        "TTTTTTT...::...TTTTTTT",
        "TTTTTTTTT.::.TTTTTTTTT",
        "TTTTTTTTTT11TTTTTTTTTT",
    ],
    entities: &[
        ('1', ':', Warp(WHISPER, '2', DOWN)),
        ('G', 'f', Later(F_NONE, KEEPER, DOWN, &[(F_ALWAYS, "The wicket is on the latch.")])),
        ('B', '.', Sign("")),
        ('K', '.', Npc(KEEPER, LEFT, HELLO)),
    ],
};

impl Game {
    /// The keeper, her book and the wicket gate. Returns whether A was meant for one of them.
    pub(crate) fn wood_meet(&mut self, x: i32, y: i32) -> bool {
        if self.map != CANDLEWOOD {
            return false;
        }
        match self.this_map().raw(x, y) {
            'B' => {
                self.events.push_back(Event::Ask(
                    "The keeper's book lies open on its stand. Have a look?".into(),
                    vec![Event::Wood(Act::Book)],
                ));
                return true;
            }
            'W' | 'w' => {
                self.say(
                    "Through the window you can see a fat little stove, and a row of small blankets laid out beside \
                    it.",
                );
                return true;
            }
            'G' => {
                if !self.flags[F_TOLD] {
                    self.say("The wicket is on the latch. A small voice says 'Shh!'");
                    return true;
                }
            }
            'K' => {
                if !self.flags[F_TOLD] {
                    self.say(TOLD);
                    self.events.push_back(Event::Flag(F_TOLD));
                } else {
                    let s = HELLO.iter().rev().find(|t| self.flags[t.0]).map_or("", |t| t.1);
                    self.say(s);
                }
                if self.wood.all_won() && !self.flags[F_KEEPSAKE] {
                    self.events.push_back(Event::Wood(Act::Gift));
                }
            }
            _ => return false,
        }
        if let Some(l) = self.wood.lit {
            self.events.push_back(Event::Ask(
                format!("Your candle is still burning on its hook, with {} left. Back in you go?", part(l.wax)),
                vec![Event::Wood(Act::Resume)],
            ));
            return true;
        }
        let g = self.wood.tonight().map(|g| GLADES[g]);
        let lower = |s: &str| s.replacen("The ", "the ", 1);
        self.say(&format!("{}, {} and {} are awake.", g[0], lower(g[1]), lower(g[2])));
        let fee = self.wood.fee();
        if fee > self.coins {
            self.say(&format!(
                "A candle is {fee} coins, and you haven't got it. Come back when you have. They'll still be shy."
            ));
            return true;
        }
        self.events.push_back(Event::Ask(
            if fee == 0 {
                "The first candle is on the house. Leave your lantern and your kin by the stove, and go in?".into()
            } else {
                format!("Leave your lantern and your kin by the stove, and take a candle for {fee} coins?")
            },
            vec![Event::Wood(Act::Enter)],
        ));
        true
    }
    pub(crate) fn wood_event(&mut self, a: Act) {
        if a != Act::Gift {
            return self.fade_to(Go::Wood(a));
        }
        self.flags[F_KEEPSAKE] = true;
        self.say(
            "All twelve. I've kept this gate for thirty years, and I've only ever managed nine.\n\
            This is the end of the first candle I ever took in there. It never did go out.",
        );
        self.events.push_back(Event::Charm(LAST_WICK));
        self.autosave();
    }

    /// In through the wicket. The candle is paid for and saved in the same moment.
    pub(crate) fn wood_open(&mut self, a: Act) -> Option<Inside> {
        if a == Act::Book {
            return Some(Inside::Book(Ledger { cur: 0, done: false }));
        }
        if self.wood.lit.is_none() {
            let fee = self.wood.fee();
            if a != Act::Enter || self.coins < fee {
                return None;
            }
            self.coins -= fee;
            self.wood.light(&mut self.rng);
        }
        self.synth.play(Tune::Night);
        self.autosave();
        Some(Inside::Walk(Visit::new(&self.wood, self.difficulty)))
    }

    /// Coming back to the gate, or to the game, with a candle still burning.
    pub(crate) fn wood_arrived(&mut self) {
        if self.map != CANDLEWOOD || !self.events.is_empty() {
            return;
        }
        if let Some(l) = self.wood.lit {
            self.events.push_back(Event::Ask(
                format!("Your candle is still burning in Candlewood, with {} left. Go back in?", part(l.wax)),
                vec![Event::Wood(Act::Resume)],
            ));
        }
    }
    pub(crate) fn wood_tick(&mut self, i: &mut Inside, pad: &Pad) {
        let gains = match i {
            Inside::Book(b) => {
                b.tick(pad, &mut self.synth);
                if b.done {
                    self.fade_to(Go::Leave);
                }
                vec![]
            }
            Inside::Walk(v) => v.tick(pad, &mut self.wood, &mut self.synth),
        };
        for g in gains {
            match g {
                Gain::Save => self.autosave(),
                Gain::Friend(k) => {
                    let kind = k.kind as usize;
                    (self.seen[kind], self.friend[kind]) = (true, true);
                    let full = self.party.len() >= 6;
                    if full {
                        self.lodge.push(k);
                    } else {
                        self.party.push(k);
                    }
                    if let Inside::Walk(v) = i {
                        v.full = full;
                    }
                    self.autosave();
                }
                Gain::Home(why) => {
                    let Inside::Walk(v) = i else { continue };
                    self.wood.lit = None;
                    let names: Vec<&str> =
                        (0..SHY.len()).filter(|k| v.lit.won >> k & 1 == 1).map(|k| SPECIES[SHY[k].kind].name).collect();
                    self.say(match why {
                        Out::Burnt => {
                            "The candle gutters and goes out. A stove door opens somewhere, and you follow the glow \
                            back to the gate."
                        }
                        Out::Early => "You blow out the candle and walk back to the gate.",
                    });
                    self.say(&match names.len() {
                        0 => "Dimity: They saw you. That's a start. They'll know you next time.".to_string(),
                        1 => format!("Dimity: {}! Oh, well done. Quietly, though.", names[0]),
                        n => format!(
                            "Dimity: {} and {}! Oh, well done. Quietly, though.",
                            names[..n - 1].join(", "),
                            names[n - 1]
                        ),
                    });
                    self.fade_to(Go::Leave);
                }
            }
        }
    }
}

pub(super) fn part(wax: i32) -> &'static str {
    match wax * 100 / WAX {
        85.. => "nearly all of it",
        60.. => "most of it",
        40.. => "about half of it",
        15.. => "a good inch",
        _ => "only a stub",
    }
}
