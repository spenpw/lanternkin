//! The game as text and back. Lines are only ever added, so that every old save still loads.

use super::events::newcomer;
use crate::data::FIRST_KIN;
use crate::data::{Goal, Prize, Status, CHARMS, KEEPERS, MOVES, N_ITEMS, QUESTS, SPECIES, TEMPERS};
use crate::engine::rng::Rng;
use crate::features::hooks;
use crate::features::{flame, lessons, names, skills};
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

/// Everything a scene can still hand out, for `to_save`.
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
    fn prize(&mut self, p: &Prize) {
        match *p {
            Prize::Item(i, n) => self.bag[i] = (self.bag[i] + n).min(99),
            Prize::Charm(c) => self.charms[c as usize] = (self.charms[c as usize] + 1).min(99),
        }
    }

    fn take(&mut self, e: &Event) {
        match e {
            Event::Flag(f) => self.flags[*f] = true,
            Event::Lesson(i) => self.lessons[*i] = true,
            Event::Pay(n) => self.coins += n,
            Event::Give(i, n) => self.prize(&Prize::Item(*i, *n)),
            Event::Charm(c) => self.prize(&Prize::Charm(*c)),
            Event::Light(n, _) if *n < 3 => self.flags[F_BEACON + n] = true,
            Event::Skill(skills::Act::Learn(k)) => self.flags[skills::F_SKILL + k] = true,
            Event::Reward(q) => {
                self.quests[*q].0 = 2;
                if let Goal::Bring(m, n) = QUESTS[*q].goal {
                    self.mats[m] = (self.mats[m] - n).max(0);
                }
                self.coins += QUESTS[*q].coins;
                self.prize(&QUESTS[*q].prize);
            }
            Event::Join(sp, l) => {
                let k = newcomer(*sp, *l, &mut self.rng);
                (self.seen[*sp as usize], self.friend[*sp as usize]) = (true, true);
                if self.party.len() < 6 {
                    self.party.push(k)
                } else {
                    self.lodge.push(k)
                }
            }
            _ => {}
        }
    }

    /// The first kin, if they are only just joining.
    fn first(&self) -> Option<u16> {
        if self.party.len() == 1 && self.lodge.is_empty() {
            Some(self.party[0].kind).filter(|s| FIRST_KIN.contains(s))
        } else {
            None
        }
    }
}

impl Game {
    /// The game as text. Whatever a scene has already decided but not yet shown is written as if it had been, so
    /// closing the game in the middle of one never takes back a win or its prize.
    pub fn to_save(&self) -> String {
        let mut o = Owed {
            flags: self.flags,
            lessons: self.lessons,
            coins: self.coins,
            bag: self.bag,
            charms: self.charms,
            mats: self.mats,
            quests: self.quests,
            seen: self.seen.clone(),
            friend: self.friend.clone(),
            party: self.party.clone(),
            lodge: self.lodge.clone(),
            rng: self.rng.clone(),
        };
        for e in &self.events {
            o.take(e);
        }
        let dots = |v: &[u8]| v.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(".");
        let kin = |k: &Kin| {
            format!(
                "{},{},{},{},{},{},{}.{}.{}.{}.{}.{}",
                k.kind,
                k.level,
                k.xp,
                k.hp,
                k.status as u8,
                dots(&k.moves),
                k.temper,
                dots(&k.gift),
                dots(&k.train),
                k.charm,
                k.gild as u8,
                k.knack
            )
        };
        let mut s = format!(
            "lanternkin 1\n\
            pos {} {} {} {}\n\
            home {} {} {}\n\
            coins {}\n\
            bag {}\n\
            flags {}\n\
            seen {}\n\
            friend {}\n\
            opts {} {} {}\n",
            self.map,
            self.x,
            self.y,
            self.dir,
            self.home.0,
            self.home.1,
            self.home.2,
            o.coins,
            o.bag.map(|b| b.to_string()).join(" "),
            bits(&o.flags),
            bits(&o.seen),
            bits(&o.friend),
            (self.synth.music_vol * 10.0).round() as i32,
            (self.synth.sfx_vol * 10.0).round() as i32,
            self.fast_text as i32
        );
        s += &format!(
            "charms {}\nmats {}\nquests {}\nmore {} {}\n",
            o.charms.map(|b| b.to_string()).join(" "),
            o.mats.map(|b| b.to_string()).join(" "),
            o.quests.map(|q| format!("{} {}", q.0, q.1)).join(" "),
            self.trial,
            self.difficulty
        );
        s += &format!("leaf {}\nbeen {}\ncleared {}\n", bits(&self.leaf), bits(&self.been), bits(&self.cleared));
        if let Some(first) = self.story.first.or(o.first()) {
            s += &format!("first {first}\n");
        }
        s = in_order(s + &hooks::save(self));
        for k in &o.party {
            s += &format!("party {}\n", kin(k));
        }
        for k in &o.lodge {
            s += &format!("lodge {}\n", kin(k));
        }
        s += &lessons::to_save(&o.lessons, &o.party, &o.lodge);
        s += &names::to_save(&o.party, &o.lodge);
        s += &flame::to_save(&o.party, &o.lodge);
        s
    }

    /// Loads a save; returns false (possibly partly applied, so the title offers only New Game) if malformed.
    pub fn load(&mut self, s: &str) -> bool {
        let mut lines = s.lines();
        // Zero bytes are what a power cut leaves in a half-written file.
        if lines.next() != Some("lanternkin 1") || s.contains('\0') {
            return false;
        }
        let (mut party, mut lodge, mut counted) = (vec![], vec![], false);
        self.story = Default::default();
        hooks::forget(self);
        for l in lines {
            let Some((key, val)) = l.split_once(' ') else { continue };
            let n: Vec<i32> = val.split(' ').filter_map(|v| v.parse().ok()).collect();
            let bits = |out: &mut [bool]| {
                for (o, c) in out.iter_mut().zip(val.chars()) {
                    *o = c == '1'
                }
            };
            match key {
                "pos" if n.len() == 4 => {
                    (self.map, self.x, self.y, self.dir) = (n[0] as usize, n[1], n[2], n[3] as u8 & 3)
                }
                "home" if n.len() == 3 => self.home = (n[0] as usize, n[1], n[2]),
                "coins" if n.len() == 1 => self.coins = n[0].max(0),
                "bag" if n.len() >= 6 => {
                    for (b, v) in self.bag.iter_mut().zip(&n) {
                        *b = (*v).clamp(0, 99)
                    }
                }
                "charms" => {
                    for (b, v) in self.charms.iter_mut().zip(&n) {
                        *b = (*v).clamp(0, 99)
                    }
                }
                "mats" => {
                    for (b, v) in self.mats.iter_mut().zip(&n) {
                        *b = (*v).clamp(0, 999)
                    }
                }
                "quests" => {
                    for (q, v) in self.quests.iter_mut().zip(n.chunks_exact(2)) {
                        *q = (v[0].clamp(0, 2) as u8, v[1].clamp(0, 9999))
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
                "been" => {
                    bits(&mut self.been);
                    counted = true;
                }
                "opts" if n.len() == 3 => {
                    self.synth.music_vol = n[0] as f32 / 10.0;
                    self.synth.sfx_vol = n[1] as f32 / 10.0;
                    self.fast_text = n[2] == 1;
                }
                "party" | "lodge" => {
                    let f: Vec<&str> = val.split(',').collect();
                    if !(6..=7).contains(&f.len()) {
                        return false;
                    }
                    let v: Vec<i32> = f[..5].iter().filter_map(|x| x.parse().ok()).collect();
                    let moves: Vec<u8> = f[5]
                        .split('.')
                        .filter_map(|m| m.parse().ok())
                        .filter(|&m| (m as usize) < MOVES.len())
                        .take(4)
                        .collect();
                    if v.len() != 5 || !(0..SPECIES.len() as i32).contains(&v[0]) || moves.is_empty() {
                        return false;
                    }
                    let mut k = Kin::new(v[0] as u16, v[1].clamp(1, MAX_LEVEL as i32) as u8);
                    // Saves from before tempers and training simply leave these at their neutral values.
                    if let Some(x) = f.get(6) {
                        let x: Vec<u8> = x.split('.').filter_map(|m| m.parse().ok()).collect();
                        if x.len() != 12 || x[0] as usize >= TEMPERS.len() || x[9] as usize >= CHARMS.len() {
                            return false;
                        }
                        (k.temper, k.charm, k.gild, k.knack) = (x[0], x[9], x[10] == 1, x[11] & 1);
                        for i in 0..4 {
                            k.gift[i] = x[1 + i].min(15);
                            k.train[i] = x[5 + i].min(20);
                        }
                        if k.points_left() < 0 {
                            k.train = [0; 4];
                        }
                    }
                    k.xp = v[2].max(0);
                    k.hp = v[3].clamp(0, k.max_hp());
                    k.status = [Status::Fine, Status::Scorch, Status::Chill, Status::Snooze, Status::Daze]
                        [v[4].clamp(0, 4) as usize];
                    k.moves = moves;
                    if key == "party" {
                        party.push(k)
                    } else {
                        lodge.push(k)
                    }
                }
                "first" => self.story.first = n.first().map(|v| *v as u16).filter(|kind| FIRST_KIN.contains(kind)),
                _ => hooks::load(self, key, &n),
            }
        }
        lessons::load(s, &mut self.lessons, &mut party, &mut lodge);
        names::load(s, &mut party, &mut lodge);
        flame::load(s, &mut party, &mut lodge);
        if self.map >= MAPS.len() || self.home.0 >= MAPS.len() || party.len() > 6 {
            return false;
        }
        // Nobody travels alone once they have set out, so the rest of this file is missing.
        if self.flags[F_START] && party.is_empty() {
            return false;
        }
        self.flags[F_ALWAYS] = true;
        self.flags[F_NONE] = false;
        // A win is saved a few seconds before its beacon lights. Closing the game in between left the road fogged for
        // good.
        for (k, kp) in KEEPERS.iter().enumerate() {
            if let Some(n) = kp.beacon {
                if self.flags[k] {
                    self.flags[F_BEACON + n] = true;
                }
            }
        }
        hooks::mend(self);
        if !counted {
            self.been = worldmap::retrace(&self.flags, &self.quests, &[self.map, self.home.0]);
        }
        self.party = party;
        self.lodge = lodge;
        // A newer version may have built something where the player stood.
        let (m, x, y) = self.home;
        self.home = self.open_spot(m, x, y).map_or((LODGE, 7, 7), |(x, y)| (m, x, y));
        (self.map, self.x, self.y) =
            self.open_spot(self.map, self.x, self.y).map_or(self.home, |(x, y)| (self.map, x, y));
        if self.story.first.is_none() && self.flags[F_START] {
            self.story.first = story::guess_first(self);
        }
        self.settle_pos();
        hooks::loaded(self);
        true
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
    pub fn save_done(&mut self, r: Result<(), String>) {
        match self.host.report(r) {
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
