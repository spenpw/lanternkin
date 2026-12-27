//! Letters from people the player has helped. A gull brings one some way down the road, never two at once, and they are
//! read in the back of the journal. There is a little something in every envelope.
//!
//! To add a letter, put it at the end of `LETTERS`: a save remembers them by number.
use super::Feature;
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::Page;
use crate::flags::{bicycle, corrie, farwick, watch};
use crate::game::Game;
use crate::menus::choose;
use crate::world::maps::{Biome, F_BEACON, F_KEEPER};

pub static FEATURE: Feature = Feature {
    pages: &[Page {
        title: "Letters",
        open: |g| g.letters.came != 0,
        draw: draw_page,
        keys: page_keys,
    }],
    save: |g| {
        let l = &g.letters;
        if (l.came, l.steps) == (0, 0) {
            String::new()
        } else {
            format!("letters {} {} {}\n", l.came, l.read, l.steps)
        }
    },
    load: |g, key, numbers| {
        if let ("letters", [came, read, steps]) = (key, numbers) {
            let came = came & ((1 << LETTERS.len()) - 1);
            g.letters = Letters { came, read: read & came, steps: (*steps).clamp(0, STEPS), ..Letters::default() };
        }
    },
    forget: |g| g.letters = Letters::default(),
    time: |g, steps| g.await_letter(steps),
    frame: |g, _| g.letter_news(),
    ..Feature::PLAIN
};

/// How far a gull flies before it finds the player.
const STEPS: i32 = 250;

struct Letter {
    from: &'static str,
    /// When there is a reason to write.
    when: fn(&Game) -> bool,
    words: &'static str,
    gift: Prize,
}

const fn favour_done(g: &Game, favour: usize) -> bool {
    g.quests[favour].0 == 2
}

static LETTERS: &[Letter] = &[
    Letter {
        from: "Nana Tallow",
        when: |g| g.flags[F_BEACON],
        words:
            "Dear one,\nThe Moss Light is back! I saw it from the lodge step, and I'm not ashamed to say I waved a tea \
            towel at it.\nAre you eating? Is your scarf dry? Here's some honey, in case the answer is no.\nNana",
        gift: Prize::Item(HONEY, 2),
    },
    Letter {
        from: "Old Withy",
        when: |g| g.village.fish.iter().filter(|longest| **longest > 0).count() >= 3,
        words:
            "They tell me you've been catching fish with my pole. Good. I only ever caught colds.\nI found these at \
            the bottom of the bait box. I don't think they were ever bait.\nWithy, on the jetty",
        gift: Prize::Item(DEW, 4),
    },
    Letter {
        from: "The tea drinker",
        when: |g| favour_done(g, 0),
        words:
            "I've had eleven cups of proper tea since you came by, and I feel WONDERFUL. I've dusted the roof.\nThe \
            twelfth cup I made into balm. It's good for nearly everything.\nYour friend in Fernway",
        gift: Prize::Item(BALM, 3),
    },
    Letter {
        from: "A tired parent",
        when: |g| favour_done(g, 1),
        words:
            "The little one sleeps right through now. It's the Dimlet that wants a story, and a glass of water, and \
            then one more story.\nWe folded these for you while we waited for it to drop off.\nMossmere, very late",
        gift: Prize::Item(LANTERN, 5),
    },
    Letter {
        from: "Kilnrow bakery",
        when: |g| favour_done(g, 3),
        words: "The ovens haven't gone out once! There's bread on every table, and some on the floor, because of the \
            goat.\nWe swept these out from under the grate. They're still warm, and so are we.\nThe bakers",
        gift: Prize::Item(EMBERSEED, 2),
    },
    Letter {
        from: "Old Hesper",
        when: |g| g.flags[bicycle::F_BIKE],
        words:
            "How's my bicycle? Don't answer that, I can hear it from here. The bell is for ringing, but I never rang it \
            quite so MUCH.\nDrink something on the hills. I always did.\nHesper",
        gift: Prize::Item(DEW, 5),
    },
    Letter {
        from: "The shepherd",
        when: |g| favour_done(g, 7),
        words: "It rained on the flock today, out of a clear blue sky, and not one of them minded. I think they were \
            hoping it was her.\nTell her we said hello. She'll like these.\nWhisperwood",
        gift: Prize::Item(HONEY, 3),
    },
    Letter {
        from: "The naturalist",
        when: |g| favour_done(g, 9),
        words:
            "Chapter One is finished! It is called 'Thirty Kin and the Muddy Person Who Knows Them'.\nChapter Two is \
            blank, so I enclose some encouragement.\nYours in ink, Wickhollow",
        gift: Prize::Item(BRIGHT, 5),
    },
    Letter {
        from: "Marlo",
        when: |g| g.flags[F_KEEPER + MAREN],
        words: "The kettle's been on since I heard. My sister always took too long about everything. I've set out two \
            cups, and I keep checking that there are two.\nI don't have the words. Have these.\nMarlo",
        gift: Prize::Item(BRIGHT, 4),
    },
    Letter {
        from: "Corrie Lantry",
        when: |g| g.flags[corrie::LANDING],
        words:
            "Dear rival. (That's crossed out.) Dear friend,\nI got up early to write this. It's nearly noon.\nMy kin \
            want another go at yours. I said they'd have to ask nicely, and they've been polishing these all morning.\n\
            Corrie",
        gift: Prize::Item(EMBERSEED, 3),
    },
    Letter {
        from: "Wilf",
        when: |g| g.flags[farwick::LIT],
        words:
            "This is my first letter as Lamp Assistant. Ada says a letter should have news in it. The lamp is on!\nIt \
            was on yesterday too.\nAda says to ask if you've eaten. Have you? There's honey, in case.\nWilf",
        gift: Prize::Item(HONEY, 4),
    },
    Letter {
        from: "Ada Farthing",
        when: |g| g.flags[farwick::REPLY],
        words: "Your Nana and I write every week now. She has opinions about my scones, and she has never even seen \
            one.\nI kept this in a jar for years. I'm trying not to keep things in jars.\nHave you eaten?\nAda",
        gift: Prize::Item(DAYHEART, 1),
    },
    Letter {
        from: "Nana Tallow",
        when: |g| g.flags[watch::WON] && g.flags[farwick::REPLY],
        words:
            "Dear one,\nThe whole village got up to see that sunrise. Nobody has gone back to bed since, and it has \
            done wonders for the gardens.\nI tied my hair with this at your age. It's lucky. Look how I turned out.\n\
            Nana",
        gift: Prize::Charm(RIBBON),
    },
    Letter {
        from: "Nobody",
        when: |g| g.treasure.dug() >= 3,
        words: "So it's YOU who has been digging up my chests.\nI don't mind. I buried them for somebody with muddy \
            boots and nothing better to do, and I'd begun to think that nobody like that was left.\nHere's one I \
            hadn't got round to burying.",
        gift: Prize::Item(NIGHTHEART, 1),
    },
];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Letters {
    /// Letters that have come, and those that have been opened, a bit for each.
    came: i32,
    read: i32,
    /// Steps walked since there was last a reason to write.
    steps: i32,
    /// A gull is about to be noticed. Not saved: the letter itself is.
    news: bool,
    cursor: usize,
}

impl Letters {
    /// How many letters have been opened.
    pub fn read(&self) -> usize {
        self.read.count_ones() as usize
    }

    /// The letters that have come, oldest reason first.
    fn pile(&self) -> Vec<usize> {
        (0..LETTERS.len()).filter(|i| self.came >> i & 1 == 1).collect()
    }

    fn sealed(&self, letter: usize) -> bool {
        self.read >> letter & 1 == 0
    }
}

/// How many letters there are in all.
pub fn letters() -> usize {
    LETTERS.len()
}

impl Game {
    /// Time has passed. If anybody has a reason to write, their gull comes closer.
    fn await_letter(&mut self, steps: i32) {
        let due = (0..LETTERS.len()).find(|i| self.letters.came >> i & 1 == 0 && (LETTERS[*i].when)(self));
        let Some(letter) = due else { return };
        self.letters.steps += steps;
        if self.letters.steps >= STEPS {
            self.letters.steps = 0;
            self.letters.came |= 1 << letter;
            self.letters.news = true;
        }
    }

    /// Gulls don't come indoors, and they wait for a quiet moment.
    fn letter_news(&mut self) {
        let map = self.this_map();
        let outside = !map.dark && !matches!(map.biome, Biome::Indoor | Biome::Cave | Biome::Deep | Biome::Tower);
        if !self.letters.news || !outside || !self.idle() || self.toast.0 > 0 {
            return;
        }
        self.letters.news = false;
        self.synth.sfx(Sfx::Level);
        if self.letters.came.count_ones() == 1 {
            self.say("A gull lands on your head, drops a letter, and looks at you as if you owed it a fish.");
            self.say("It's for you! Your letters are kept in the back of your journal.");
        } else {
            self.toast = (220, "A gull has brought you a letter".into());
        }
        self.autosave();
    }

    /// Breaks the seal. Whatever is inside goes straight into the bag.
    fn open_letter(&mut self, letter: usize) {
        self.letters.read |= 1 << letter;
        match LETTERS[letter].gift {
            Prize::Item(item, count) => self.bag[item] = (self.bag[item] + count).min(99),
            Prize::Charm(charm) => self.charms[charm as usize] = (self.charms[charm as usize] + 1).min(99),
        }
        self.synth.sfx(Sfx::Level);
        self.autosave();
    }
}

fn page_keys(g: &mut Game, pad: &Pad) {
    let pile = g.letters.pile();
    if choose(&mut g.letters.cursor, pile.len(), pad) {
        g.synth.sfx(Sfx::Blip);
    }
    match pile.get(g.letters.cursor) {
        Some(&letter) if pad.hit(Pad::A) && g.letters.sealed(letter) => g.open_letter(letter),
        _ => {}
    }
}

// ---------------------------------------------------------------- the page
const PAPER: Rgb = 0xf2e6c8;
const WRITING: Rgb = 0x4a3a58;
const WAX: Rgb = 0xc8443c;
/// How many letters the list shows at once.
const ROWS: usize = 12;
/// The sheet of paper.
const SHEET: (i32, i32, i32, i32) = (118, 26, 192, 190);
const LINE: i32 = 13;

/// The words, cut into lines that fit the sheet.
fn lines(letter: &Letter) -> Vec<String> {
    letter.words.split('\n').flat_map(|part| wrap(part, SHEET.2 - 20)).collect()
}

fn gift_words(gift: &Prize) -> String {
    match gift {
        Prize::Item(item, 1) => format!("With it: {}", a(ITEMS[*item].name)),
        Prize::Item(item, count) => format!("With it: {count} {}s", ITEMS[*item].name),
        Prize::Charm(charm) => format!("With it: {}", a(CHARMS[*charm as usize].name)),
    }
}

fn draw_page(g: &Game, c: &mut Canvas, t: i32) {
    let pile = g.letters.pile();
    let cursor = g.letters.cursor.min(pile.len().saturating_sub(1));
    c.panel(8, 24, 104, 194);
    let top = cursor.saturating_sub(ROWS / 2).min(pile.len().saturating_sub(ROWS));
    for (row, &letter) in pile.iter().enumerate().skip(top).take(ROWS) {
        let y = 31 + (row - top) as i32 * 15;
        if row == cursor {
            c.select(12, y - 3, 96, 15);
        }
        let sealed = g.letters.sealed(letter);
        c.text(17, y, LETTERS[letter].from, if sealed { AMBER } else { CREAM });
    }
    let Some(&chosen) = pile.get(cursor) else { return };
    let letter = &LETTERS[chosen];
    let (left, top, w, h) = SHEET;
    if g.letters.sealed(chosen) {
        draw_envelope(c, (left + w / 2, top + 82), t);
        c.text_center(left + w / 2, top + 132, &format!("From {}", letter.from), CREAM);
        c.text_center(left + w / 2, top + 150, "A: open it", AMBER);
        return;
    }
    c.rect(left + 3, top + 3, w, h, INK);
    c.rect(left, top, w, h, PAPER);
    c.rect(left, top + h - 24, w, 1, mix(PAPER, WRITING, 0.3));
    for (i, line) in lines(letter).iter().enumerate() {
        ink(c, left + 10, top + 10 + i as i32 * LINE, line, WRITING);
    }
    ink(c, left + 10, top + h - 17, &gift_words(&letter.gift), WAX);
}

/// Writing on pale paper, without the shadow that text has elsewhere.
fn ink(c: &mut Canvas, x: i32, y: i32, words: &str, colour: Rgb) {
    c.text_flat(x + text_w(words) / 2, y, words, colour);
}

/// An envelope with a wax seal, bobbing a little.
fn draw_envelope(c: &mut Canvas, (x, y): (i32, i32), t: i32) {
    let y = y + ((t as f32 / 22.0).sin() * 2.0) as i32;
    let (w, h) = (92, 58);
    let (left, top) = (x - w / 2, y - h / 2);
    c.rect(left - 1, top - 1, w + 2, h + 2, INK);
    c.rect(left, top, w, h, PAPER);
    let fold = mix(PAPER, WRITING, 0.35);
    for i in 0..w / 2 {
        // The flap comes down to the seal, and two seams run up from the lower corners.
        let down = i * 30 / (w / 2);
        c.rect(left + i, top + down, 1, 1, fold);
        c.rect(left + w - 1 - i, top + down, 1, 1, fold);
        if i < w / 2 - 8 {
            c.rect(left + i, top + h - 1 - down * 3 / 4, 1, 1, fold);
            c.rect(left + w - 1 - i, top + h - 1 - down * 3 / 4, 1, 1, fold);
        }
    }
    c.ellipse(x, top + 30, 8, 8, mix(WAX, INK, 0.5), 1.0);
    c.ellipse(x, top + 30, 7, 7, WAX, 1.0);
    c.ellipse(x - 1, top + 29, 4, 4, mix(WAX, CREAM, 0.25), 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::maps::F_START;

    /// How many lines fit above the one for the gift.
    const LINES: usize = 12;

    #[test]
    fn letters_fit_the_paper_and_can_be_printed() {
        for letter in LETTERS {
            let lines = lines(letter);
            assert!(lines.len() <= LINES, "{} writes {} lines", letter.from, lines.len());
            assert!(text_w(letter.from) <= 88, "{}", letter.from);
            for words in lines.iter().chain([&gift_words(&letter.gift)]) {
                assert!(words.chars().all(has_glyph), "{words}");
                assert!(text_w(words) <= SHEET.2 - 20, "{words}");
            }
        }
        assert!(LETTERS.len() < 31, "a save keeps them in one number");
    }

    #[test]
    fn they_come_one_by_one_with_a_reason_and_give_once() {
        let mut g = Game::new(1, None);
        g.flags[F_START] = true;
        g.await_letter(10_000);
        assert_eq!(g.letters, Letters::default(), "nobody has a reason to write yet");
        (g.flags[F_BEACON], g.flags[bicycle::F_BIKE]) = (true, true);
        g.await_letter(STEPS - 1);
        assert_eq!(g.letters.pile(), []);
        g.await_letter(1);
        assert_eq!(g.letters.pile(), [0]);
        g.await_letter(STEPS);
        assert_eq!(g.letters.pile(), [0, 5]);
        let honey = g.bag[HONEY];
        g.open_letter(0);
        assert_eq!((g.bag[HONEY], g.letters.read(), g.letters.sealed(0)), (honey + 2, 1, false));
        let h = Game::new(2, Some(&g.to_save()));
        assert_eq!((h.letters.came, h.letters.read, h.bag), (g.letters.came, g.letters.read, g.bag));
        let h = Game::new(2, Some(&(Game::new(1, None).to_save() + "letters 1 -1 -99\n")));
        assert_eq!((h.letters.came, h.letters.read, h.letters.steps), (1, 1, 0));
    }
}
