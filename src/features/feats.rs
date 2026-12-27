//! Feats: things worth being proud of, from the first beacon to the last fish. Each shows how far along it is, and has
//! a purse of coins waiting once it's done. They are kept on the last page of the journal.
//!
//! To add one, put it at the end of `FEATS`: a save remembers them by number.
use super::{candlewood, friendship, Feature};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::village::FINE_ROUND;
use crate::features::Page;
use crate::flags::watch;
use crate::game::Game;
use crate::kin::Kin;
use crate::menus::choose;
use crate::world::maps::{F_BEACON, F_END, F_START};

pub static FEATURE: Feature = Feature {
    save: |g| match g.feats.taken {
        0 => String::new(),
        taken => format!("feats {taken}\n"),
    },
    load: |g, key, numbers| {
        if let ("feats", [taken]) = (key, numbers) {
            g.feats.taken = taken & ((1 << FEATS.len()) - 1);
        }
    },
    forget: |g| g.feats = Feats::default(),
    news: Game::feat_news,
    ..Feature::PLAIN
};

/// The page by itself, so that it can come after everyone else's: the others have things to use on them.
pub static PAGE: Feature = Feature {
    pages: &[Page { title: "Feats", open: |g| g.flags[F_START], draw: draw_page, keys: page_keys }],
    ..Feature::PLAIN
};

struct Feat {
    name: &'static str,
    about: &'static str,
    /// How far along the player is, and how far there is to go.
    done: fn(&Game) -> usize,
    of: usize,
    coins: i32,
}

fn all_kin(g: &Game) -> impl Iterator<Item = &Kin> {
    g.party.iter().chain(&g.lodge)
}

/// Favours that were there before the crossing. Those across the sea come on top, and nobody who is proud of having done
/// them all has to do more.
pub(crate) const FAVOURS_AT_HOME: usize = 10;

static FEATS: &[Feat] = &[
    Feat {
        name: "First Light",
        about: "Light a beacon.",
        done: |g| lights(g),
        of: 1,
        coins: 100,
    },
    Feat {
        name: "Lamplighter",
        about: "Light all three beacons, and then the Tallow Light.",
        done: |g| lights(g),
        of: 4,
        coins: 600,
    },
    Feat {
        name: "Up Before the Sun",
        about: "Win the Long Watch.",
        done: |g| g.flags[watch::WON] as usize,
        of: 1,
        coins: 1500,
    },
    Feat {
        name: "Good Company",
        about: "Befriend 30 kinds of kin.",
        done: |g| friends(g),
        of: 30,
        coins: 400,
    },
    Feat {
        name: "A Very Full Lodge",
        about: "Befriend 100 kinds of kin.",
        done: |g| friends(g),
        of: 100,
        coins: 1500,
    },
    Feat {
        name: "Burning Bright",
        about: "Raise a kin to level 50.",
        done: |g| all_kin(g).map(|kin| kin.level as usize).max().unwrap_or(0),
        of: 50,
        coins: 600,
    },
    Feat {
        name: "Best of Friends",
        about: "Have three kin with all five hearts. Walk, win, talk and cook for them.",
        done: |g| all_kin(g).filter(|kin| friendship::hearts(kin) >= friendship::HEARTS).count(),
        of: 3,
        coins: 500,
    },
    Feat {
        name: "All That Glitters",
        about: "Travel with a gilded kin. They are very rare, and very shiny.",
        done: |g| all_kin(g).filter(|kin| kin.gild).count(),
        of: 1,
        coins: 500,
    },
    Feat {
        name: "A Helping Hand",
        about: "Do every favour that people ask of you.",
        done: |g| g.quests[..FAVOURS_AT_HOME].iter().filter(|favour| favour.0 == 2).count(),
        of: FAVOURS_AT_HOME,
        coins: 600,
    },
    Feat {
        name: "The Whole Creel",
        about: "Measure every fish at Wickhollow, Saltspire and Low Harbour.",
        done: |g| g.village.caught(),
        of: 15,
        coins: 600,
    },
    Feat {
        name: "Fathoms Down",
        about: "Be trusted with the Fathom Pole at Low Harbour.",
        done: |g| (g.village.pole == 2) as usize,
        of: 1,
        coins: 300,
    },
    Feat {
        name: "Fastest Over Lilies",
        about: "Win all three cups of the Lily Dash at Mossmere.",
        done: |g| g.village.wins.iter().filter(|wins| **wins > 0).count(),
        of: 3,
        coins: 400,
    },
    Feat {
        name: "Steady Breath",
        about: "Blow a batch of three lanterns worth 270 at Kilnrow.",
        done: |g| g.village.glass as usize,
        of: 270,
        coins: 400,
    },
    Feat {
        name: "Something Smells Good",
        about: "Cook every dish in the cookbook. There's a pot beside every hearth.",
        done: |g| g.cooking.dishes(),
        of: super::cooking::DISHES,
        coins: 500,
    },
    Feat {
        name: "X Marks the Spot",
        about: "Follow treasure maps to five chests.",
        done: |g| g.treasure.dug() as usize,
        of: 5,
        coins: 500,
    },
    Feat {
        name: "Pen Friends",
        about: "Open ten letters. People write when you've helped them.",
        done: |g| g.letters.read(),
        of: 10,
        coins: 400,
    },
    Feat {
        name: "Wishful Thinking",
        about: "Catch a basketful of wishes in one round, at any festival.",
        done: |g| g.village.wishes.best as usize,
        of: FINE_ROUND as usize,
        coins: 300,
    },
    Feat {
        name: "Soft Footsteps",
        about: "Win over all the shy kin of Candlewood.",
        done: |g| g.wood.won.count_ones() as usize,
        of: candlewood::SHY.len(),
        coins: 600,
    },
    Feat {
        name: "Muddy Boots",
        about: "Set foot in 45 different places.",
        done: |g| g.been.iter().filter(|been| **been).count(),
        of: 45,
        coins: 500,
    },
    Feat {
        name: "Nook and Cranny",
        about: "Clear or find 30 things that were in the way, or out of sight.",
        done: |g| g.cleared.iter().filter(|cleared| **cleared).count(),
        of: 30,
        coins: 400,
    },
];

fn lights(g: &Game) -> usize {
    (0..3).filter(|i| g.flags[F_BEACON + i]).count() + g.flags[F_END] as usize
}

fn friends(g: &Game) -> usize {
    g.friend.iter().filter(|friend| **friend).count()
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Feats {
    /// Purses taken, a bit for each.
    taken: i32,
    /// How many were waiting when the player last heard about it. Not saved.
    told: usize,
    cursor: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Underway,
    /// Done, and the purse is waiting.
    Waiting,
    Taken,
}

impl Game {
    fn feat_stage(&self, feat: usize) -> Stage {
        if self.feats.taken >> feat & 1 == 1 {
            Stage::Taken
        } else if (FEATS[feat].done)(self) >= FEATS[feat].of {
            Stage::Waiting
        } else {
            Stage::Underway
        }
    }

    fn feats_waiting(&self) -> usize {
        (0..FEATS.len()).filter(|feat| self.feat_stage(*feat) == Stage::Waiting).count()
    }

    /// Says so on the way into the next place, whenever there is more to collect than before.
    fn feat_news(&mut self) {
        let waiting = self.feats_waiting();
        if waiting <= self.feats.told || self.toast.0 > 0 {
            self.feats.told = self.feats.told.min(waiting);
            return;
        }
        self.feats.told = waiting;
        let words = if waiting == 1 {
            "A feat is done!".into()
        } else {
            format!("{waiting} feats are done!")
        };
        self.toast = (240, format!("{words} See your journal"));
        self.synth.sfx(Sfx::Level);
    }

    fn take_purse(&mut self, feat: usize) {
        if self.feat_stage(feat) != Stage::Waiting {
            return self.synth.sfx(Sfx::Bump);
        }
        self.feats.taken |= 1 << feat;
        self.coins += FEATS[feat].coins;
        self.synth.sfx(Sfx::Coin);
        self.autosave();
    }
}

fn page_keys(g: &mut Game, pad: &Pad) {
    if choose(&mut g.feats.cursor, FEATS.len(), pad) {
        g.synth.sfx(Sfx::Blip);
    }
    if pad.hit(Pad::A) {
        g.take_purse(g.feats.cursor);
    }
}

// ---------------------------------------------------------------- the page
const ROWS: usize = 9;
const FAINT: Rgb = 0x9a90b8;

fn draw_page(g: &Game, c: &mut Canvas, t: i32) {
    let taken = g.feats.taken.count_ones();
    c.text_right(280, 8, &format!("{taken} of {}", FEATS.len()), CREAM);
    c.panel(8, 24, 304, 158);
    let cursor = g.feats.cursor.min(FEATS.len() - 1);
    let top = cursor.saturating_sub(ROWS / 2).min(FEATS.len() - ROWS);
    for row in 0..ROWS {
        let (feat, y) = (top + row, 32 + row as i32 * 16);
        let (about, stage) = (&FEATS[feat], g.feat_stage(feat));
        if feat == cursor {
            c.select(12, y - 3, 296, 16);
        }
        draw_star(c, 22, y + 5, stage, t);
        c.text(34, y, about.name, if stage == Stage::Underway { FAINT } else { CREAM });
        match stage {
            Stage::Taken => c.text_right(300, y, "Done", FAINT),
            Stage::Waiting => c.text_right(300, y, &format!("{} coins!", about.coins), AMBER),
            Stage::Underway => {
                let done = (about.done)(g).min(about.of);
                c.bar(180, y + 3, 66, done as f32 / about.of as f32, AMBER);
                c.text_right(300, y, &format!("{done}/{}", about.of), FAINT);
            }
        }
    }
    // A mark at the side shows how far down the list this is.
    let (track, thumb) = (146, 146 * ROWS as i32 / FEATS.len() as i32);
    let down = (track - thumb) * top as i32 / (FEATS.len() - ROWS) as i32;
    c.rect(307, 30 + down, 2, thumb, 0x7a6fb0);
    c.panel(8, 186, 304, 48);
    for (i, line) in wrap(FEATS[cursor].about, 284).iter().take(2).enumerate() {
        c.text(18, 193 + i as i32 * 12, line, CREAM);
    }
    let hint = match g.feat_stage(cursor) {
        Stage::Waiting => "A: take the coins".to_string(),
        Stage::Underway => format!("Worth {} coins", FEATS[cursor].coins),
        Stage::Taken => "Done, and well done.".into(),
    };
    c.text(18, 218, &hint, if g.feat_stage(cursor) == Stage::Waiting { AMBER } else { DIM });
}

/// A four-pointed star: an outline until the feat is done, and twinkling while its purse waits.
fn draw_star(c: &mut Canvas, x: i32, y: i32, stage: Stage, t: i32) {
    let colour = match stage {
        Stage::Underway => 0x5a5088,
        Stage::Waiting if t / 16 % 2 == 0 => 0xfff0b0,
        _ => AMBER,
    };
    for dy in -5i32..=5 {
        let half = match dy.abs() {
            0 => 5,
            1 => 3,
            2 => 2,
            3 => 1,
            _ => 0,
        };
        c.rect(x - half - 1, y + dy, half * 2 + 3, 1, INK);
    }
    for dy in -4i32..=4 {
        let half = [4, 2, 1, 0, 0][dy.unsigned_abs() as usize];
        c.rect(x - half, y + dy, half * 2 + 1, 1, colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flags::N_NOOKS;
    use crate::world::maps::N_MAPS;

    #[test]
    fn feats_fit_the_page_and_a_new_game_has_none() {
        assert!(FEATS.len() < 31, "a save keeps them in one number");
        let mut g = Game::new(1, None);
        g.party = vec![Kin::new(10, 5)];
        for feat in FEATS {
            assert!(text_w(feat.name) < 142, "{}", feat.name);
            assert!(wrap(feat.about, 284).len() <= 2, "{}", feat.about);
            assert!(feat.name.chars().chain(feat.about.chars()).all(has_glyph));
            assert!((feat.done)(&g) < feat.of, "{} comes for nothing", feat.name);
        }
        assert_eq!(g.feats_waiting(), 0);
    }

    #[test]
    fn someone_who_has_done_everything_has_every_feat() {
        let mut g = Game::new(1, None);
        (F_START..=F_END).for_each(|flag| g.flags[flag] = true);
        g.flags[watch::WON] = true;
        g.party = (0..3).map(|_| Kin::new(10, 50)).collect();
        for kin in &mut g.party {
            (kin.gild, kin.bond) = (true, friendship::MOST);
        }
        g.friend.fill(true);
        g.quests.fill((2, 0));
        g.village.fish.fill(900);
        g.village.wins.fill(1);
        (g.village.glass, g.village.pole, g.village.wishes.best) = (300, 2, 60);
        g.wood.won = (1 << candlewood::SHY.len()) - 1;
        assert!(FEATS.iter().all(|feat| feat.name != "Muddy Boots" || feat.of < N_MAPS));
        g.been.fill(true);
        g.cleared = vec![true; N_NOOKS];
        let save = g.to_save() + "cooking 0 0 32767\ntreasure 5 0 0\nletters 16383 16383 0\n";
        let mut g = Game::new(2, Some(&save));
        for feat in 0..FEATS.len() {
            assert!(g.feat_stage(feat) == Stage::Waiting, "{}", FEATS[feat].name);
            let coins = g.coins;
            g.take_purse(feat);
            g.take_purse(feat);
            assert_eq!(g.coins, coins + FEATS[feat].coins, "paid once");
        }
        let h = Game::new(3, Some(&g.to_save()));
        assert_eq!((h.feats.taken, h.coins, h.feats_waiting()), (g.feats.taken, g.coins, 0));
    }
}
