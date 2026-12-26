//! The game as text and back. Lines are only ever added, so that every old save still loads.

use super::events::newcomer;
use crate::data::FIRST_KIN;
use crate::data::{Goal, Prize, Status, CHARMS, KEEPERS, MOVES, N_ITEMS, QUESTS, SPECIES, TEMPERS};
use crate::engine::rng::Rng;
use crate::features::hooks;
use crate::features::{flame, lessons, names, skills};
use crate::game::fights::PARTY;
use crate::game::{Event, Game, Mode};
use crate::game::{N_CHARMS, N_QUESTS};
use crate::kin::{Kin, MAX_LEVEL};
use crate::platform::host::Word;
use crate::story;
use crate::world::maps::{F_ALWAYS, F_BEACON, F_NONE, F_START, LODGE, MAPS, N_FLAGS};
use crate::world::worldmap;

/// The order in which files have always had their first lines. A new key needs no place here: it follows after these.
const ORDER: [&str; 27] = [
    "lanternkin",
    "pos",
    "home",
    "coins",
    "bag",
    "flags",
    "seen",
    "friend",
    "opts",
    "charms",
    "mats",
    "quests",
    "more",
    "village",
    "vfish",
    "vrace",
    "vglass",
    "vpaid",
    "vsold",
    "embers",
    "gather",
    "leaf",
    "candlewood",
    "been",
    "cleared",
    "wheels",
    "first",
];

fn in_order(text: String) -> String {
    let place = |line: &&str| {
        let key = line.split(' ').next().unwrap_or_default();
        ORDER.iter().position(|known| *known == key).unwrap_or(ORDER.len())
    };
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    lines.sort_by_key(place);
    lines.concat()
}

fn bits(flags: &[bool]) -> String {
    flags.iter().map(|up| if *up { '1' } else { '0' }).collect()
}

fn numbers<T: ToString>(values: &[T], between: &str) -> String {
    values.iter().map(|value| value.to_string()).collect::<Vec<_>>().join(between)
}

/// Copies as many as there are, each kept between 0 and the most there may be.
fn fill(counts: &mut [i32], saved: &[i32], most: i32) {
    for (count, saved) in counts.iter_mut().zip(saved) {
        *count = (*saved).clamp(0, most);
    }
}

fn kin_line(kin: &Kin) -> String {
    format!(
        "{},{},{},{},{},{},{}.{}.{}.{}.{}.{}",
        kin.kind,
        kin.level,
        kin.xp,
        kin.hp,
        kin.status as u8,
        numbers(&kin.moves, "."),
        kin.temper,
        numbers(&kin.gift, "."),
        numbers(&kin.train, "."),
        kin.charm,
        kin.gild as u8,
        kin.knack
    )
}

/// The other way round. None if the line is broken, and then the whole save counts as broken.
fn read_kin(line: &str) -> Option<Kin> {
    let parts: Vec<&str> = line.split(',').collect();
    if !(6..=7).contains(&parts.len()) {
        return None;
    }
    let first: Vec<i32> = parts[..5].iter().filter_map(|part| part.parse().ok()).collect();
    let [kind, level, xp, hp, status] = *first else { return None };
    let moves: Vec<u8> = parts[5]
        .split('.')
        .filter_map(|id| id.parse().ok())
        .filter(|&id| (id as usize) < MOVES.len())
        .take(4)
        .collect();
    if !(0..SPECIES.len() as i32).contains(&kind) || moves.is_empty() {
        return None;
    }
    let mut kin = Kin::new(kind as u16, level.clamp(1, MAX_LEVEL as i32) as u8);
    // Saves from before tempers and training simply leave these at their neutral values.
    if let Some(nature) = parts.get(6) {
        let nature: Vec<u8> = nature.split('.').filter_map(|part| part.parse().ok()).collect();
        let [temper, g0, g1, g2, g3, t0, t1, t2, t3, charm, gild, knack] = *nature else {
            return None;
        };
        if temper as usize >= TEMPERS.len() || charm as usize >= CHARMS.len() {
            return None;
        }
        (kin.temper, kin.charm, kin.gild, kin.knack) = (temper, charm, gild == 1, knack & 1);
        kin.gift = [g0, g1, g2, g3].map(|gift| gift.min(15));
        kin.train = [t0, t1, t2, t3].map(|points| points.min(20));
        if kin.points_left() < 0 {
            kin.train = [0; 4];
        }
    }
    kin.xp = xp.max(0);
    kin.hp = hp.clamp(0, kin.max_hp());
    kin.status =
        [Status::Fine, Status::Scorch, Status::Chill, Status::Snooze, Status::Daze][status.clamp(0, 4) as usize];
    kin.moves = moves;
    Some(kin)
}

/// What the player has, with everything that a scene has decided but not yet handed out.
struct Owed {
    flags: [bool; N_FLAGS],
    lessons: [bool; lessons::N],
    coins: i32,
    bag: [i32; N_ITEMS],
    charms: [i32; N_CHARMS],
    mats: [i32; 4],
    quests: [(u8, i32); N_QUESTS],
    seen: Vec<bool>,
    friend: Vec<bool>,
    party: Vec<Kin>,
    lodge: Vec<Kin>,
    rng: Rng,
}

impl Owed {
    fn of(game: &Game) -> Owed {
        let mut owed = Owed {
            flags: game.flags,
            lessons: game.lessons,
            coins: game.coins,
            bag: game.bag,
            charms: game.charms,
            mats: game.mats,
            quests: game.quests,
            seen: game.seen.clone(),
            friend: game.friend.clone(),
            party: game.party.clone(),
            lodge: game.lodge.clone(),
            rng: game.rng.clone(),
        };
        for event in &game.events {
            owed.take(event);
        }
        owed
    }

    fn prize(&mut self, prize: &Prize) {
        match *prize {
            Prize::Item(item, count) => self.bag[item] = (self.bag[item] + count).min(99),
            Prize::Charm(charm) => self.charms[charm as usize] = (self.charms[charm as usize] + 1).min(99),
        }
    }

    fn take(&mut self, event: &Event) {
        match event {
            Event::Flag(flag) => self.flags[*flag] = true,
            Event::Lesson(lesson) => self.lessons[*lesson] = true,
            Event::Pay(coins) => self.coins += coins,
            Event::Give(item, count) => self.prize(&Prize::Item(*item, *count)),
            Event::Charm(charm) => self.prize(&Prize::Charm(*charm)),
            Event::Light(beacon, _) if *beacon < 3 => self.flags[F_BEACON + beacon] = true,
            Event::Skill(skills::Act::Learn(skill)) => self.flags[skills::F_SKILL + skill] = true,
            Event::Reward(quest) => {
                let favour = &QUESTS[*quest];
                self.quests[*quest].0 = 2;
                if let Goal::Bring(mat, count) = favour.goal {
                    self.mats[mat] = (self.mats[mat] - count).max(0);
                }
                self.coins += favour.coins;
                self.prize(&favour.prize);
            }
            Event::Join(kind, level) => {
                let kin = newcomer(*kind, *level, &mut self.rng);
                (self.seen[*kind as usize], self.friend[*kind as usize]) = (true, true);
                if self.party.len() < PARTY {
                    self.party.push(kin);
                } else {
                    self.lodge.push(kin);
                }
            }
            _ => {}
        }
    }

    /// The first kin, if they are only just joining.
    fn first(&self) -> Option<u16> {
        if self.party.len() == 1 && self.lodge.is_empty() {
            Some(self.party[0].kind).filter(|kind| FIRST_KIN.contains(kind))
        } else {
            None
        }
    }
}

impl Game {
    /// The game as text. Whatever a scene has already decided but not yet shown is written as if it had been, so
    /// closing the game in the middle of one never takes back a win or its prize.
    pub fn to_save(&self) -> String {
        let owed = Owed::of(self);
        let volume = |level: f32| (level * 10.0).round() as i32;
        let mut text = [
            "lanternkin 1".into(),
            format!("pos {} {} {} {}", self.map, self.x, self.y, self.dir),
            format!("home {} {} {}", self.home.0, self.home.1, self.home.2),
            format!("coins {}", owed.coins),
            format!("bag {}", numbers(&owed.bag, " ")),
            format!("flags {}", bits(&owed.flags)),
            format!("seen {}", bits(&owed.seen)),
            format!("friend {}", bits(&owed.friend)),
            format!("opts {} {} {}", volume(self.synth.music_vol), volume(self.synth.sfx_vol), self.fast_text as i32),
            format!("charms {}", numbers(&owed.charms, " ")),
            format!("mats {}", numbers(&owed.mats, " ")),
            format!("quests {}", owed.quests.map(|(state, count)| format!("{state} {count}")).join(" ")),
            format!("more {} {}", self.trial, self.difficulty),
            format!("leaf {}", bits(&self.leaf)),
            format!("been {}", bits(&self.been)),
            format!("cleared {}\n", bits(&self.cleared)),
        ]
        .join("\n");
        if let Some(first) = self.story.first.or(owed.first()) {
            text += &format!("first {first}\n");
        }
        text = in_order(text + &hooks::save(self));
        for kin in &owed.party {
            text += &format!("party {}\n", kin_line(kin));
        }
        for kin in &owed.lodge {
            text += &format!("lodge {}\n", kin_line(kin));
        }
        text += &lessons::to_save(&owed.lessons, &owed.party, &owed.lodge);
        text += &names::to_save(&owed.party, &owed.lodge);
        text += &flame::to_save(&owed.party, &owed.lodge);
        text
    }

    /// Loads a save; returns false (possibly partly applied, so the title offers only New Game) if malformed.
    pub fn load(&mut self, save: &str) -> bool {
        let mut lines = save.lines();
        // Zero bytes are what a power cut leaves in a half-written file.
        if lines.next() != Some("lanternkin 1") || save.contains('\0') {
            return false;
        }
        let (mut party, mut lodge, mut counted) = (vec![], vec![], false);
        self.story = Default::default();
        hooks::forget(self);
        for (key, value) in lines.filter_map(|line| line.split_once(' ')) {
            match key {
                "party" | "lodge" => {
                    let Some(kin) = read_kin(value) else { return false };
                    if key == "party" { &mut party } else { &mut lodge }.push(kin);
                }
                _ => self.load_line(key, value),
            }
            counted |= key == "been";
        }
        lessons::load(save, &mut self.lessons, &mut party, &mut lodge);
        names::load(save, &mut party, &mut lodge);
        flame::load(save, &mut party, &mut lodge);
        if self.map >= MAPS.len() || self.home.0 >= MAPS.len() || party.len() > PARTY {
            return false;
        }
        // Nobody travels alone once they have set out, so the rest of this file is missing.
        if self.flags[F_START] && party.is_empty() {
            return false;
        }
        self.mend_flags();
        if !counted {
            self.been = worldmap::retrace(&self.flags, &self.quests, &[self.map, self.home.0]);
        }
        self.party = party;
        self.lodge = lodge;
        self.stand_somewhere();
        if self.story.first.is_none() && self.flags[F_START] {
            self.story.first = story::guess_first(self);
        }
        self.settle_pos();
        hooks::loaded(self);
        true
    }

    /// One line that isn't a kin. Whatever the game itself doesn't know may belong to a feature.
    fn load_line(&mut self, key: &str, value: &str) {
        let n: Vec<i32> = value.split(' ').filter_map(|word| word.parse().ok()).collect();
        let bits = |flags: &mut [bool]| {
            for (flag, bit) in flags.iter_mut().zip(value.chars()) {
                *flag = bit == '1';
            }
        };
        match key {
            "pos" if n.len() == 4 => (self.map, self.x, self.y, self.dir) = (n[0] as usize, n[1], n[2], n[3] as u8 & 3),
            "home" if n.len() == 3 => self.home = (n[0] as usize, n[1], n[2]),
            "coins" if n.len() == 1 => self.coins = n[0].max(0),
            "bag" if n.len() >= 6 => fill(&mut self.bag, &n, 99),
            "charms" => fill(&mut self.charms, &n, 99),
            "mats" => fill(&mut self.mats, &n, 999),
            "quests" => {
                for (quest, saved) in self.quests.iter_mut().zip(n.chunks_exact(2)) {
                    *quest = (saved[0].clamp(0, 2) as u8, saved[1].clamp(0, 9999));
                }
            }
            "more" if n.len() == 2 => {
                self.trial = n[0].clamp(0, 99999) as u32;
                self.difficulty = n[1].clamp(0, 2) as u8;
            }
            "flags" => bits(&mut self.flags),
            "leaf" => bits(&mut self.leaf),
            "seen" => bits(&mut self.seen),
            "friend" => bits(&mut self.friend),
            "cleared" => bits(&mut self.cleared),
            "been" => bits(&mut self.been),
            "opts" if n.len() == 3 => {
                self.synth.music_vol = n[0] as f32 / 10.0;
                self.synth.sfx_vol = n[1] as f32 / 10.0;
                self.fast_text = n[2] == 1;
            }
            "first" => self.story.first = n.first().map(|v| *v as u16).filter(|kind| FIRST_KIN.contains(kind)),
            _ => hooks::load(self, key, &n),
        }
    }

    /// Puts right what an old or an early save says about the story.
    fn mend_flags(&mut self) {
        self.flags[F_ALWAYS] = true;
        self.flags[F_NONE] = false;
        // A win is saved a few seconds before its beacon lights. Closing the game in between left the road fogged for
        // good.
        for (number, keeper) in KEEPERS.iter().enumerate() {
            if let Some(beacon) = keeper.beacon.filter(|_| self.flags[number]) {
                self.flags[F_BEACON + beacon] = true;
            }
        }
        hooks::mend(self);
    }

    /// A newer version may have built something where the player stood.
    fn stand_somewhere(&mut self) {
        let (map, x, y) = self.home;
        self.home = self.open_spot(map, x, y).map_or((LODGE, 7, 7), |(x, y)| (map, x, y));
        (self.map, self.x, self.y) =
            self.open_spot(self.map, self.x, self.y).map_or(self.home, |(x, y)| (self.map, x, y));
    }

    /// Saves before the page reloads. Returns false when saving now would lose or overwrite something:
    /// mid-battle, mid-conversation, or in a new game that has not earned its first save.
    pub fn save_now(&mut self) -> bool {
        match self.mode {
            Mode::Title(_) => true,
            // The world stands still behind a pastime, and prizes are banked as they are won.
            Mode::Play(_) | Mode::Wood(_) => {
                self.autosave();
                true
            }
            Mode::World
                if self.flags[F_START] && self.events.is_empty() && self.dialog.is_none() && self.fade.is_none() =>
            {
                self.autosave();
                true
            }
            _ => false,
        }
    }

    /// Whether there is a game to continue, which is false if the save given to `new` could not be loaded.
    pub fn has_save(&self) -> bool {
        self.saved.is_some()
    }

    /// The shell's answer to `save_out`: written, or why not.
    pub fn save_done(&mut self, result: Result<(), String>) {
        match self.host.report(result) {
            Some(Word::Toast(s)) => self.toast = (90, s.into()),
            // The title screen shows the reason itself.
            Some(Word::Say(s)) if !matches!(self.mode, Mode::Title(_)) => self.say(&s),
            _ => {}
        }
    }

    pub(crate) fn autosave(&mut self) {
        self.save_out = Some(self.to_save());
    }
}
