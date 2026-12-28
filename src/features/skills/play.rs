//! How skills meet the rest of the game: teaching, asking a kin for help, swimming and flying.
use super::*;
use crate::features::{hooks, solmark};
use crate::flags::nooks;

pub enum Act {
    /// Number, tile, helper in the party (none if it simply gives way), frame.
    Clear(usize, (i32, i32), Option<usize>, i32),
    Wade(i32, i32),
    /// Village, helper, frame.
    Fly(usize, usize, i32),
    Learn(usize),
    /// A Warden's own kin shows how: which, the skill, from where to where, frame.
    Demo(u16, usize, [(i32, i32); 2], i32),
}

pub(crate) const SMASH: i32 = 22;

const CLEARED: i32 = 58;
const DEMO: i32 = 84;

pub(crate) const FLIGHT: i32 = 190;

/// How skills meet the rest of the game..
impl Game {
    pub fn knows(&self, skill: usize) -> bool {
        self.flags[F_SKILL + skill]
    }

    /// The first kin in the party that suits a skill. Err holds one that would, if it weren't worn out.
    pub fn helper(&self, skill: usize) -> Result<usize, Option<usize>> {
        let mut able = (0..self.party.len()).filter(|&i| suits(self.party[i].kind as usize, skill));
        let first = able.clone().next();
        able.find(|&i| self.party[i].alive()).ok_or(first)
    }

    /// Water to swim in, at this point in the story. Nobody swims through a boat.
    pub fn wet(&self, map: usize, x: i32, y: i32) -> bool {
        self.tile(map, x, y) == '~'
            && WATERS.iter().any(|w| w.0 == map)
            && !matches!(self.here(map, x, y), Some(Entity::Thing(thing)) if thing.solid)
    }

    pub fn afloat(&self) -> bool {
        self.wet(self.map, self.x, self.y)
    }

    /// How far a Warden's demonstration has got, for the screenshot gallery.
    pub fn demo(&self) -> Option<i32> {
        if let Some(Event::Skill(Act::Demo(.., t))) = self.events.front() {
            Some(*t)
        } else {
            None
        }
    }

    fn gap(&self, x: i32, y: i32) -> bool {
        self.map == MARSH && self.flags[F_GAP] && matches!(self.this_map().ent(x, y), Some(Entity::If(_, '~', _)))
    }

    /// Out on the water already, and there is more of it that way. In the gap, only the line of old posts is free of
    /// the Hush.
    pub fn paddles(&self, x: i32, y: i32) -> bool {
        self.afloat()
            && self.wet(self.map, x, y)
            && (!self.gap(self.x, self.y) || self.gap(x, y) || self.flags[self.this_map().lit_by])
    }

    /// Something that explains itself when walked into, as fog does.
    pub(crate) fn across_the_road(&self, x: i32, y: i32) -> bool {
        match self.this_map().ent(x, y) {
            Some(Entity::Nook(i, _)) => !self.cleared[*i] && ROADS.iter().any(|r| r.nook == *i),
            _ => self.gap(x, y) || self.gap(self.x, self.y) && self.wet(self.map, x, y),
        }
    }

    /// No door, road or jetty can be walked to from here.
    pub fn cut_off(&self) -> bool {
        let (mut seen, mut q) = (vec![(self.x, self.y)], vec![(self.x, self.y)]);
        while let Some(p) = q.pop() {
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if seen.contains(&n) || self.blocked(self.map, n.0, n.1) {
                    continue;
                }
                if matches!(self.this_map().ent(n.0, n.1), Some(Entity::Warp(..))) {
                    return false;
                }
                seen.push(n);
                q.push(n);
            }
        }
        true
    }

    /// The lesson somebody standing here is ready to give.
    pub(crate) fn lesson(&self, x: i32, y: i32) -> Option<&'static Lesson> {
        let c = self.this_map().raw(x, y);
        LESSONS
            .iter()
            .find(|l| l.map == self.map && l.who == c && self.flags[l.after] && !self.knows(l.skill))
    }

    /// The villager standing here, if they have a kin to give: nobody the player owns could do what they teach.
    fn spare(&self, x: i32, y: i32) -> Option<&'static Lesson> {
        let c = self.this_map().raw(x, y);
        LESSONS.iter().find(|l| {
            l.map == self.map
                && l.who == c
                && l.spare.is_some()
                && self.flags[l.after]
                && self.knows(l.skill)
                && !self.party.iter().chain(&self.lodge).any(|k| suits(k.kind as usize, l.skill))
        })
    }

    /// The Warden standing here, if their beacon burns and they still have something to teach.
    fn owing(&self, x: i32, y: i32) -> Option<usize> {
        let Some(Entity::Keeper(k, _)) = self.here(self.map, x, y) else { return None };
        WARDENS.iter().enumerate().position(|(n, w)| {
            w.keeper == *k
                && self.flags[F_BEACON + n]
                && !self.cleared[nooks::skills::TAUGHT + n]
                && w.shows.iter().flatten().any(|s| !self.knows(s.2))
        })
    }

    /// A villager with a skill to teach or a kin to give, right now.
    pub(crate) fn offers(&self, x: i32, y: i32) -> bool {
        self.lesson(x, y).is_some() || self.spare(x, y).is_some()
    }

    /// Whether whoever stands here has something new to do with skills.
    pub(crate) fn beckons(&self, x: i32, y: i32) -> bool {
        self.lesson(x, y).is_some_and(|l| !self.cleared[nooks::skills::TAUGHT + taught_by(l.skill)])
            || self.spare(x, y).is_some()
            || self.owing(x, y).is_some()
    }

    /// A Warden has just been beaten. Their beacon burns, and then they teach. Whatever this decides is decided at once: the
    /// skills count as learned if the game closes before the end, see `Game::to_save`.
    pub(crate) fn warden_teaches(&mut self, n: usize) {
        self.events.push_back(Event::Light(n, 0));
        self.cleared[nooks::skills::TAUGHT + n] = true;
        if n == 2 {
            self.flags[F_GAP] = true;
        }
        self.wardens_scene(n, WARDENS[n].first, WARDENS[n].last);
    }

    fn wardens_scene(&mut self, n: usize, first: &str, last: &str) {
        let w = &WARDENS[n];
        let name = KEEPERS[w.keeper].name;
        self.say(&format!("{name}: {first}"));
        // Beside the Warden, on whichever side nobody is standing.
        let at = self
            .this_map()
            .entities
            .iter()
            .find(|e| matches!(e.2, Entity::Keeper(k, _) if k == w.keeper))
            .and_then(|e| self.this_map().find(e.0));
        for &(says, kind, skill) in w.shows.iter().flatten() {
            if self.knows(skill) {
                continue;
            }
            self.say(&format!("{name}: {says}"));
            if let Some((x, y)) = at {
                // A swimmer heads for the water, if there is any near.
                let sea = (2..6).find(|&d| skill == SWIM && self.wet(self.map, x + d, y));
                let side = sea.unwrap_or(if (self.x, self.y) == (x + 1, y) { -1 } else { 1 });
                self.events.push_back(Event::Skill(Act::Demo(kind, skill, [(x, y), (x + side, y)], 0)));
            }
            self.events.push_back(Event::Skill(Act::Learn(skill)));
        }
        if !last.is_empty() {
            self.say(&format!("{name}: {last}"));
        }
    }

    /// What A does in front of anything to do with skills. False if there is nothing of the kind here.
    pub(crate) fn field_skill(&mut self, x: i32, y: i32) -> bool {
        if self.teacher_here(x, y) {
            return true;
        }
        if self.wet(self.map, x, y) {
            if !self.afloat() {
                return self.shore(x, y);
            }
            if !self.paddles(x, y) {
                self.say("The Hush still lies thick on the open water. Your kin keeps close to the old posts.");
                return true;
            }
        }
        match self.this_map().ent(x, y) {
            Some(&Entity::Nook(nook, thing)) if !self.cleared[nook] => match thing {
                Thing::Find(loot) => {
                    self.cleared[nook] = true;
                    self.events.extend(loot.iter().map(|prize| match *prize {
                        Prize::Item(item, count) => Event::Give(item, count),
                        Prize::Charm(charm) => Event::Charm(charm),
                    }));
                }
                Thing::Snag(skill) => self.meet_snag(nook, skill, (x, y)),
            },
            _ => return false,
        }
        true
    }

    /// Somebody here has a skill to teach, or something left over from teaching it.
    fn teacher_here(&mut self, x: i32, y: i32) -> bool {
        if let Some(lesson) = self.lesson(x, y) {
            self.say(lesson.says);
            self.events.push_back(Event::Skill(Act::Learn(lesson.skill)));
            return true;
        }
        if let Some(&Lesson { spare: Some((kind, level, says)), .. }) = self.spare(x, y) {
            self.say(says);
            if self.party.len() >= 6 {
                self.say(
                    "You've a full party already, so it'll wait for you at the hearth lodge. Ask at any hearth to \
                    swap.",
                );
            }
            self.events.push_back(Event::Join(kind, level));
            return true;
        }
        if let Some(warden) = self.owing(x, y) {
            // A move of theirs, if that is still owed too.
            if let Some(ent) = self.here(self.map, x, y) {
                self.lesson_gift(ent);
            }
            self.wardens_scene(warden, WARDENS[warden].late, "");
            return true;
        }
        false
    }

    /// Something in the way: says what it is, and offers to have a kin clear it.
    fn meet_snag(&mut self, nook: usize, skill: usize, at: (i32, i32)) {
        let (usual, how, from_behind) = match skill {
            PRUNE => (
                "Brambles have grown right across the way.",
                "prune it back",
                "From this side, the brambles pull apart easily.",
            ),
            SHINE => (
                "The dark here is old and thick. Your lantern won't go in.",
                "shine a way through",
                "From this side, the dark just sighs and thins away.",
            ),
            _ => ("A great stone, cracked right through.", "crumble it", "From this side, one good push is enough."),
        };
        let what = ROADS.iter().find(|road| road.nook == nook).map_or(usual, |road| road.what);
        if self.cut_off() {
            self.say(from_behind);
            self.events.push_back(Event::Skill(Act::Clear(nook, at, None, 0)));
        } else if !self.knows(skill) {
            let whom = self.ask_whom(skill);
            self.say(&format!("{what}\n{whom}"));
        } else {
            match self.helper(skill) {
                Ok(kin) => self.events.push_back(Event::Ask(
                    format!("{what}\nAsk {} to {how}?", self.party[kin].name()),
                    vec![Event::Skill(Act::Clear(nook, at, Some(kin), 0))],
                )),
                Err(why) => self.no_helper(what, skill, why),
            }
        }
    }

    fn no_helper(&mut self, what: &str, skill: usize, tired: Option<usize>) {
        self.say(&match tired {
            Some(i) => {
                format!("{what}\n{} could help, but it needs a rest first. Any hearth will do.", self.party[i].name())
            }
            None => format!("{what}\n{}", self.whom_to_bring(skill)),
        });
    }

    /// Who teaches a skill, for someone who hasn't learned it.
    fn ask_whom(&self, skill: usize) -> String {
        let (l, w) = (
            LESSONS.iter().find(|l| l.skill == skill).expect("every skill is taught"),
            KEEPERS[WARDENS[taught_by(skill)].keeper].name,
        );
        if self.flags[l.after] {
            format!("{w} or somebody else in {} can show you a way.", MAPS[l.map].name)
        } else {
            format!("{w} in {} would know a way, if that beacon were burning.", MAPS[l.map].name)
        }
    }

    /// Where a helper is to be had, for someone with none in the party.
    fn whom_to_bring(&self, skill: usize) -> String {
        if let Some(k) = self.lodge.iter().find(|k| suits(k.kind as usize, skill)) {
            return format!("{} could help, but it's at the hearth lodge. Ask at any hearth to swap.", k.name());
        }
        let l = LESSONS.iter().find(|l| l.skill == skill).expect("every skill is taught");
        format!(
            "None of your kin can help here. {}{}",
            SKILLS[skill].who,
            if l.spare.is_some() {
                format!(" Somebody in {} has one to spare.", MAPS[l.map].name)
            } else {
                String::new()
            }
        )
    }

    /// At the water's edge.
    fn shore(&mut self, x: i32, y: i32) -> bool {
        let wade = || vec![Event::Skill(Act::Wade(x, y))];
        let gap = self.gap(x, y);
        let calm = gap || !self.hushed();
        if let Ok(i) = self.helper(SWIM).and_then(|i| if self.knows(SWIM) && calm { Ok(i) } else { Err(None) }) {
            self.events.push_back(Event::Ask(
                format!(
                    "{} Swim {} on {}?",
                    if gap { GAP } else { "The water is cold and clear." },
                    if gap { "across" } else { "out" },
                    self.party[i].name()
                ),
                wade(),
            ));
        } else if gap && self.y < y {
            self.say(
                "The sea has taken the middle of the causeway. But there's an old winch here, right beside the posts.",
            );
        } else if gap && !self.knows(SWIM) {
            let s = self.ask_whom(SWIM);
            self.say(&format!("{GAP}\n{s}"));
        } else if self.cut_off() {
            self.events.push_back(Event::Ask(
                "There's no way off here on foot. But a driftwood log bumps against the shore, as if it had been \
                sent. Climb on?"
                    .into(),
                wade(),
            ));
        } else if !self.knows(SWIM) {
            return false;
        } else if !calm {
            self.say(HUSH_WATER);
        } else {
            let e = self.helper(SWIM).err().flatten();
            self.no_helper(if gap { GAP } else { "The water is cold and clear." }, SWIM, e);
        }
        true
    }
    pub(crate) fn skill_act(&mut self, a: Act, skip: bool) {
        match a {
            Act::Learn(k) => {
                self.flags[F_SKILL + k] = true;
                self.synth.sfx(Sfx::Level);
                let now = match self.helper(k) {
                    Ok(i) | Err(Some(i)) => format!("{} can do it already!", self.party[i].name()),
                    Err(None) => format!("None of your kin can do it yet. {}", SKILLS[k].who),
                };
                self.open(
                    &format!("You learned to ask kin to {}! {}\n{now}", SKILLS[k].name.to_lowercase(), SKILLS[k].how),
                    None,
                );
                self.autosave();
            }
            Act::Demo(kind, k, at, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Flicker);
                }
                if t == SMASH {
                    self.synth.sfx(match k {
                        PRUNE | FLY => Sfx::Puff,
                        SHINE => Sfx::Chime,
                        SWIM => Sfx::Splash,
                        _ => Sfx::Thud,
                    });
                }
                if t < DEMO && !(skip && t > SMASH) {
                    self.events.push_front(Event::Skill(Act::Demo(kind, k, at, t + 1)));
                }
            }
            Act::Clear(id, at, who, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Flicker);
                }
                if t == SMASH {
                    self.cleared[id] = true;
                    let Some(Entity::Nook(_, Thing::Snag(k))) = self.this_map().ent(at.0, at.1) else {
                        return;
                    };
                    self.synth.sfx(match *k {
                        PRUNE => Sfx::Puff,
                        SHINE => Sfx::Chime,
                        _ => Sfx::Thud,
                    });
                }
                if t < CLEARED {
                    self.events.push_front(Event::Skill(Act::Clear(id, at, who, t + 1)));
                } else {
                    self.autosave();
                }
            }
            Act::Wade(x, y) => {
                self.synth.sfx(Sfx::Splash);
                self.glide(x, y);
            }
            Act::Fly(to, who, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Puff);
                }
                if t < FLIGHT && !(skip && t > 20) {
                    return self.events.push_front(Event::Skill(Act::Fly(to, who, t + 1)));
                }
                // The last frame stays up while the screen fades.
                self.events.push_front(Event::Skill(Act::Fly(to, who, t)));
                let (x, y) = landing(to).expect("checked by tests");
                self.fade_to(Go::Warp(to, x, y, DOWN));
            }
        }
    }

    /// Called on every arrival: a flight is over, and a kin that shines says so.
    pub(crate) fn arrived(&mut self, new: bool) {
        if matches!(self.events.front(), Some(Event::Skill(Act::Fly(..)))) {
            self.events.pop_front();
            if self.map == WICK {
                self.nana();
            }
        }
        if let (true, true, Some(i)) = (new, self.this_map().dark, self.shining()) {
            self.toast = (150, format!("{} lights the way.", self.party[i].name()));
        }
    }

    /// The first flight home with news of the Kiln Light.
    fn nana(&mut self) {
        if self.cleared[nooks::skills::NANA] || !self.flags[F_BEACON + 1] {
            return;
        }
        self.cleared[nooks::skills::NANA] = true;
        self.say(
            "Nana Tallow: I saw you coming over the roofs! I was out on the step before you'd landed, knees and all.",
        );
        self.say(if self.flags[F_BEACON + 2] {
            "Nana Tallow: Flying home just to say hello. Sable's idea, was it? Always lovely manners. Never could \
            sit still for spelling."
        } else {
            "Nana Tallow: Two lights, and you flew home to tell me! Sable's idea, was it? Always lovely manners. \
            Never could sit still for spelling.\n\
            The Salt Light's next, then. Poor Marlo. Three years, and nobody to share a pot of honey with."
        });
        self.say("Nana Tallow: Here, take this with you. And land on the grass next time, love, not the washing.");
        self.events.push_back(Event::Give(HONEY, 3));
    }

    fn shining(&self) -> Option<usize> {
        if self.knows(SHINE) {
            self.helper(SHINE).ok()
        } else {
            None
        }
    }

    /// How much further a kin that shines lets you see in the dark.
    pub(crate) fn shine(&self) -> f32 {
        if self.shining().is_some() {
            54.0
        } else {
            0.0
        }
    }

    /// A step on the water: now and then somebody swims up to say hello.
    pub(crate) fn bob(&mut self) {
        let kin = WATERS.iter().find(|w| w.0 == self.map).map_or(&[][..], |w| w.1);
        if self.grace >= 0
            || hooks::quiet(self)
            || kin.is_empty()
            || !self.party.iter().any(|k| k.alive())
            || !self.rng.pct(7)
        {
            return;
        }
        let kind = self.rng.weighted(kin);
        let (lo, hi) = self.this_map().lvls;
        let l = lo + self.rng.below((hi - lo + 1) as u32) as u8 + solmark::further_on(self);
        let k = Kin::wild(kind as _, l, &mut self.rng);
        if hooks::shy(self, &k) {
            return;
        }
        self.synth.sfx(Sfx::Alert);
        self.fade_to(Go::Fight(Foe::Wild, vec![k]));
    }

    // ------------------------------------------------------------ flying
    /// What the map screen offers for the place under its cursor.
    pub(crate) fn fly_hint(&self, to: usize) -> Option<&'static str> {
        if !VILLAGES.iter().any(|v| v.0 == to)
            || !self.been[to]
            || !self.knows(FLY)
            || to == self.map
            || overseas(self.map, to)
            || self.map == CANDLE
        {
            return None;
        }
        Some("A: fly here")
    }

    /// A on the map screen.
    pub fn fly_to(&mut self, to: usize) {
        if !self.knows(FLY) {
            return if self.flags[F_BEACON + 1] {
                self.open("It's a long way on foot. Someone in Kilnrow could show you how to fly.", None)
            } else {
                self.synth.sfx(Sfx::Bump)
            };
        }
        let no = if to == self.map {
            "You're already here."
        } else if !self.been[to] {
            "You can't fly somewhere you've never been. You'd never find the door."
        } else if self.map == CANDLE {
            "There's far too much rigging to take off from here. Go ashore first."
        } else if overseas(self.map, to) {
            "That's right across the sea, and there's nowhere to rest your wings. The Second Candle goes, though. Ask her mate at the pier."
        } else if landing(to).is_none() {
            "There's nowhere good to land out there. Pick a village."
        } else if !open_sky(self.map) {
            "You'd only bump your head. You'll have to walk out from here first."
        } else if self.afloat() {
            "Nobody can take off from the water. Swim ashore first."
        } else {
            ""
        };
        if !no.is_empty() {
            self.synth.sfx(Sfx::Bump);
            return self.open(no, None);
        }
        match self.helper(FLY) {
            Ok(i) => self.open(
                &format!("Fly to {} on {}?", MAPS[to].name, self.party[i].name()),
                Some(vec![Event::Skill(Act::Fly(to, i, 0))]),
            ),
            Err(Some(i)) => {
                self.open(&format!("{} could carry you, but it needs a rest first.", self.party[i].name()), None)
            }
            Err(None) => self.open(&format!("None of your kin can carry you. {}", SKILLS[FLY].who), None),
        }
    }
}
