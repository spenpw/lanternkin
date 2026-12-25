//! Field skills: what kin can do outside battle. Pruning, shining, crumbling, flying and swimming.
//!
//! A skill is learned once, by the player, from somebody in a village (`LESSONS`). After that any kin that suits it can do
//! it, and it never takes up a battle move. `suits` works that out from a kin's types and build, so new kin need nothing.
//!
//! To add something to open: draw a marker over a wall, tree or water tile and give it an `Ent::Nook` with the next free
//! number. Rules, all checked by `tests/skills.rs`:
//! - Only solid tiles may become nooks or new ground, so an old save never wakes up inside a hedge.
//! - Nothing a skill opens may lead past fog, a Warden or a keeper's line of sight that the road would not lead past.
//! - Nobody can be stranded: hedges and rocks stay open for good, and anyone cut off from every way out is always offered
//!   driftwood, or finds that the rock gives way from their side.
//! - Water carries you only where `WATERS` lists the map, and only once its light is back.
use crate::audio::Sfx;
use crate::battle::{Foe, Kin};
use crate::data::*;
use crate::game::{Ev, Game, Go};
use crate::maps::*;

pub const PRUNE: usize = 0;
pub const SHINE: usize = 1;
pub const CRUMBLE: usize = 2;
pub const FLY: usize = 3;
pub const SWIM: usize = 4;
pub const N_SKILLS: usize = 5;
/// Set once each skill is learned: 164 to 168.
pub const F_SKILL: usize = 164;
/// Room in the save for this many nooks.
pub const N_NOOKS: usize = 96;

pub struct Skill { pub name: &'static str, pub who: &'static str, pub how: &'static str }
pub const SKILLS: [Skill; N_SKILLS] = [
    Skill { name: "Prune", who: "A Moss kin could, or one with claws or antlers.", how: "Clears overgrown paths. Face one and press A." },
    Skill { name: "Shine", who: "A Glow, Ember or Spark kin could, or one that carries a lamp.", how: "Brightens caves, and clears the deepest dark." },
    Skill { name: "Crumble", who: "A Stone kin could, or one that is big and heavy.", how: "Breaks cracked rocks. Face one and press A." },
    Skill { name: "Fly", who: "A Gale kin could, or one with wings, if it's big enough to carry you.", how: "Pick a village you know on the map and press A." },
    Skill { name: "Swim", who: "A Tide kin could, as long as it isn't an Ember one too. So could a fish or a frog.", how: "Carries you over water. Face it and press A." },
];

#[derive(Clone, Copy)]
pub enum Thing {
    /// In the way until this skill clears it.
    Snag(usize),
    /// A treasure in a place that skills lead to.
    Find(&'static [Prize]),
}

/// Who teaches what: map, marker, the flag that makes them ready to, the skill, and what they say.
pub struct Lesson { pub map: usize, pub who: char, pub after: usize, pub skill: usize, pub says: &'static str }
pub const LESSONS: [Lesson; N_SKILLS] = [
    Lesson { map: MOSS, who: '5', after: F_BEACON, skill: PRUNE, says: "The light's back, and so are the brambles. They had the run of the place while nobody could see them.\nA Moss kin can talk a hedge into moving over, and anything with claws or antlers can give it a trim. Here's how you ask." },
    Lesson { map: MOSS, who: '6', after: F_BEACON, skill: SHINE, says: "The fog's gone from the east road! But there are corners of Cinder Hollow so dark that a lantern only annoys them.\nA Glow, Ember or Spark kin can shine right through. You just have to ask it nicely. Like this." },
    Lesson { map: KILN, who: '5', after: F_BEACON + 1, skill: CRUMBLE, says: "The Kiln Light! I can see what I'm mining at last. Now, a stone with a crack in it is a door that doesn't know it yet.\nStone kin can crumble one, and so can anything big and heavy. Tap, listen, stand well back. Try it on the one down by the south wall." },
    Lesson { map: KILN, who: '6', after: F_BEACON + 1, skill: FLY, says: "With the light on, you can see the rooftops from the air again! My Ashlet can't fly, bless him. He only falls.\nBut Gale kin can, and big ones with wings. Look at your map, pick a village you've been to, and hold on to your hat." },
    Lesson { map: SALT, who: '6', after: F_BEACON + 2, skill: SWIM, says: "Three years I've sat by this water, and nobody dared put a toe in it. The Hush lay right on top. Look at it sparkle now!\nAny Tide kin will carry you. Let it find its own pace, and keep your elbows in. There's more out there than you'd think." },
];

/// Water that can be swum, and the kin met on it as (kind, how common). They are as strong as the wild kin ashore.
pub const WATERS: &[(usize, &[(usize, u32)])] = &[
    (WICK, &[]), (MOSS, &[]), (SALT, &[]), (LOW, &[]), (CIDER, &[]),
    (FERN, &[(59, 12), (110, 8)]), (DOWNS, &[(110, 12), (59, 10)]), (WHISPER, &[(10, 12), (59, 8), (92, 6)]),
    (CAVE, &[(10, 12), (45, 8), (92, 8)]), (GROTTO, &[(45, 12), (142, 12), (92, 8)]), (VAULT, &[(152, 12), (203, 8), (93, 10), (143, 4)]),
    (SHORE, &[(142, 14), (149, 10), (153, 10), (144, 8), (185, 3)]), (FELL, &[(11, 8), (60, 10), (142, 8)]), (MARSH, &[(190, 12), (195, 8), (60, 8)]),
    (RIME, &[(81, 12), (210, 10), (152, 6)]), (FLATS, &[(185, 12), (93, 10), (22, 8)]), (NIGHT, &[(190, 12), (195, 10), (145, 6)]), (STAR, &[(204, 12), (143, 4), (148, 8)]),
];
/// Where you land, and the only places flying goes: just outside the door of each village's hearth.
pub const VILLAGES: [(usize, char); 5] = [(WICK, '2'), (MOSS, '2'), (KILN, '2'), (SALT, '2'), (LOW, '5')];

// ---------------------------------------------------------------- who can do what
/// Whether a kin suits a skill, from its types and the way it is built.
pub fn suits(sp: usize, skill: usize) -> bool {
    let s = &SPECIES[sp];
    let (recipe, size) = crate::kin_art::build_of(sp);
    let plan = recipe.split(' ').next().unwrap_or("");
    let has = |l: &[&str]| recipe.split(' ').any(|f| l.contains(&f));
    let is = |t: Ty| s.types().contains(&t);
    match skill {
        PRUNE => is(Ty::Moss) || ["prowl", "stag", "crab", "hermit"].contains(&plan) || has(&["antler", "horn", "tusk", "nub"]),
        SHINE => is(Ty::Glow) || is(Ty::Ember) || is(Ty::Spark) || has(&["lamp", "droplamp", "lantern", "lure", "angler"]),
        CRUMBLE => is(Ty::Stone) || ["hulk", "brute", "golem", "menhir"].contains(&plan) || has(&["club"]),
        // A brick oven has wings, but no illusions.
        FLY => size >= 0.82 && !has(&["oven"]) && (is(Ty::Gale) || ["bird", "flyer", "moth", "owl", "bee", "heron", "kite", "glider"].contains(&plan) || has(&["bat", "wing", "gauze"])),
        SWIM => !is(Ty::Ember) && is(Ty::Tide) || (["fish", "gemfish", "whale", "frog", "newt"].contains(&plan) && !(is(Ty::Ember) && is(Ty::Stone))),
        _ => false,
    }
}
pub fn skills_of(sp: usize) -> Vec<usize> { (0..N_SKILLS).filter(|&k| suits(sp, k)).collect() }

// ---------------------------------------------------------------- places
pub fn swimmable(map: usize, x: i32, y: i32) -> bool { MAPS[map].tile(x, y) == '~' && WATERS.iter().any(|w| w.0 == map) }
/// Whether somebody could be here in a save: on dry ground, or out on the water.
pub fn stands(map: usize, x: i32, y: i32) -> bool { !solid(MAPS[map].tile(x, y)) || swimmable(map, x, y) }
pub fn lives_in_water(map: usize, sp: usize) -> bool { WATERS.iter().any(|w| w.0 == map && w.1.iter().any(|k| k.0 == sp)) }
pub fn landing(map: usize) -> Option<(i32, i32)> { VILLAGES.iter().find(|v| v.0 == map).and_then(|v| MAPS[map].find(v.1)).map(|(x, y)| (x, y + 1)) }
/// Nobody takes off under a roof, underground, or from the middle of a puzzle.
pub fn open_sky(map: usize) -> bool {
    !matches!(MAPS[map].biome, Biome::Indoor | Biome::Cave | Biome::Tower) && !MAPS[map].ents.iter().any(|e| matches!(e.2, Ent::Piece(_)))
}

pub enum Act {
    /// Number, tile, helper in the party (none if it simply gives way), frame.
    Clear(usize, (i32, i32), Option<usize>, i32),
    Wade(i32, i32),
    /// Village, helper, frame.
    Fly(usize, usize, i32),
    Learn(usize),
}
pub(crate) const SMASH: i32 = 22;
const CLEARED: i32 = 58;
pub(crate) const FLIGHT: i32 = 190;

/// How skills meet the rest of the game. `game.rs` calls these.
impl Game {
    pub fn knows(&self, skill: usize) -> bool { self.flags[F_SKILL + skill] }
    /// The first kin in the party that suits a skill. Err holds one that would, if it weren't worn out.
    pub fn helper(&self, skill: usize) -> Result<usize, Option<usize>> {
        let mut able = (0..self.party.len()).filter(|&i| suits(self.party[i].sp as usize, skill));
        let first = able.clone().next();
        able.find(|&i| self.party[i].alive()).ok_or(first)
    }
    pub fn afloat(&self) -> bool { swimmable(self.map, self.x, self.y) }
    /// Out on the water already, and there is more of it that way.
    pub(crate) fn paddles(&self, x: i32, y: i32) -> bool { self.afloat() && swimmable(self.map, x, y) }
    /// No door, road or jetty can be walked to from here.
    pub fn cut_off(&self) -> bool {
        let (mut seen, mut q) = (vec![(self.x, self.y)], vec![(self.x, self.y)]);
        while let Some(p) = q.pop() { for d in 0..4 {
            let n = (p.0 + delta(d).0, p.1 + delta(d).1);
            if seen.contains(&n) || self.blocked(self.map, n.0, n.1) { continue; }
            if matches!(self.m().ent(n.0, n.1), Some(Ent::Warp(..))) { return false; }
            seen.push(n); q.push(n);
        } }
        true
    }
    /// The lesson somebody standing here is ready to give.
    pub(crate) fn lesson(&self, x: i32, y: i32) -> Option<&'static Lesson> {
        let c = self.m().raw(x, y);
        LESSONS.iter().find(|l| l.map == self.map && l.who == c && self.flags[l.after] && !self.knows(l.skill))
    }
    /// What A does in front of anything to do with skills. False if there is nothing of the kind here.
    pub(crate) fn field_skill(&mut self, x: i32, y: i32) -> bool {
        if let Some(l) = self.lesson(x, y) {
            self.say(l.says);
            self.ev.push_back(Ev::Skill(Act::Learn(l.skill)));
            return true;
        }
        if swimmable(self.map, x, y) && !self.afloat() { return self.shore(x, y); }
        let Some(&Ent::Nook(id, t)) = self.m().ent(x, y) else { return false };
        if self.cleared[id] { return false; }
        match t {
            Thing::Find(loot) => {
                self.cleared[id] = true;
                for p in loot { self.ev.push_back(match *p { Prize::Item(it, n) => Ev::Give(it, n), Prize::Charm(c) => Ev::Charm(c) }); }
            }
            Thing::Snag(k) => {
                let what = match k { PRUNE => "Brambles have grown right across the way.", SHINE => "The dark here is old and thick. Your lantern won't go in.", _ => "A great stone, cracked right through." };
                let how = match k { PRUNE => "prune it back", SHINE => "shine a way through", _ => "crumble it" };
                if self.cut_off() {
                    self.say(match k { PRUNE => "From this side, the brambles pull apart easily.", SHINE => "From this side, the dark just sighs and thins away.", _ => "From this side, one good push is enough." });
                    self.ev.push_back(Ev::Skill(Act::Clear(id, (x, y), None, 0)));
                } else if !self.knows(k) {
                    let l = LESSONS.iter().find(|l| l.skill == k).expect("every skill is taught");
                    self.say(&format!("{what}\nSomeone in {} might know a way.", MAPS[l.map].name));
                } else { match self.helper(k) {
                    Ok(i) => self.ev.push_back(Ev::Ask(format!("{what}\nAsk {} to {how}?", self.party[i].name()), vec![Ev::Skill(Act::Clear(id, (x, y), Some(i), 0))])),
                    Err(e) => self.no_helper(what, k, e),
                } }
            }
        }
        true
    }
    fn no_helper(&mut self, what: &str, skill: usize, tired: Option<usize>) {
        self.say(&match tired {
            Some(i) => format!("{what}\n{} could help, but it needs a rest first.", self.party[i].name()),
            None => format!("{what}\nNone of your kin can help here. {}", SKILLS[skill].who),
        });
    }
    /// At the water's edge.
    fn shore(&mut self, x: i32, y: i32) -> bool {
        let wade = || vec![Ev::Skill(Act::Wade(x, y))];
        if let Ok(i) = self.helper(SWIM).and_then(|i| if self.knows(SWIM) && self.flags[self.m().lit_by] { Ok(i) } else { Err(None) }) {
            self.ev.push_back(Ev::Ask(format!("The water is cold and clear. Swim out on {}?", self.party[i].name()), wade()));
        } else if self.cut_off() {
            self.ev.push_back(Ev::Ask("There's no way off here on foot. But a driftwood log bumps against the shore, as if it had been sent. Climb on?".into(), wade()));
        } else if !self.knows(SWIM) { return false; }
        else if !self.flags[self.m().lit_by] { self.say("The Hush lies low on this water. No kin will swim here until the light is back."); }
        else { let e = self.helper(SWIM).err().flatten(); self.no_helper("The water is cold and clear.", SWIM, e); }
        true
    }
    pub(crate) fn skill_act(&mut self, a: Act, skip: bool) {
        match a {
            Act::Learn(k) => {
                self.flags[F_SKILL + k] = true;
                self.synth.sfx(Sfx::Level);
                let now = match self.helper(k) { Ok(i) | Err(Some(i)) => format!("{} can do it already!", self.party[i].name()), Err(None) => format!("None of your kin can do it yet. {}", SKILLS[k].who) };
                self.open(&format!("You learned to ask kin to {}! {}\n{now}", SKILLS[k].name.to_lowercase(), SKILLS[k].how), None);
                self.autosave();
            }
            Act::Clear(id, at, who, t) => {
                if t == 0 { self.synth.sfx(Sfx::Flicker); }
                if t == SMASH {
                    self.cleared[id] = true;
                    let Some(Ent::Nook(_, Thing::Snag(k))) = self.m().ent(at.0, at.1) else { return };
                    self.synth.sfx(match *k { PRUNE => Sfx::Puff, SHINE => Sfx::Chime, _ => Sfx::Thud });
                }
                if t < CLEARED { self.ev.push_front(Ev::Skill(Act::Clear(id, at, who, t + 1))); } else { self.autosave(); }
            }
            Act::Wade(x, y) => { self.synth.sfx(Sfx::Splash); self.glide(x, y); }
            Act::Fly(to, who, t) => {
                if t == 0 { self.synth.sfx(Sfx::Puff); }
                if t < FLIGHT && !(skip && t > 20) { return self.ev.push_front(Ev::Skill(Act::Fly(to, who, t + 1))); }
                // The last frame stays up while the screen fades.
                self.ev.push_front(Ev::Skill(Act::Fly(to, who, t)));
                let (x, y) = landing(to).expect("checked by tests");
                self.fade_to(Go::Warp(to, x, y, DOWN));
            }
        }
    }
    /// Called on every arrival: a flight is over, and a kin that shines says so.
    pub(crate) fn arrived(&mut self, new: bool) {
        if matches!(self.ev.front(), Some(Ev::Skill(Act::Fly(..)))) { self.ev.pop_front(); }
        if let (true, true, Some(i)) = (new, self.m().dark, self.shining()) { self.toast = (150, format!("{} lights the way.", self.party[i].name())); }
    }
    fn shining(&self) -> Option<usize> { if self.knows(SHINE) { self.helper(SHINE).ok() } else { None } }
    /// How far you can see in the dark.
    pub(crate) fn lamp(&self) -> f32 { if self.shining().is_some() { 128.0 } else { 74.0 } }

    /// A step on the water: now and then somebody swims up to say hello.
    pub(crate) fn bob(&mut self) {
        let kin = WATERS.iter().find(|w| w.0 == self.map).map_or(&[][..], |w| w.1);
        if self.grace >= 0 || crate::story::quiet(self) || kin.is_empty() || !self.party.iter().any(|k| k.alive()) || !self.rng.pct(7) { return; }
        let mut r = self.rng.below(kin.iter().map(|k| k.1).sum());
        let sp = kin.iter().find(|k| if r < k.1 { true } else { r -= k.1; false }).expect("within the total").0;
        let (lo, hi) = self.m().lvls;
        let l = lo + self.rng.below((hi - lo + 1) as u32) as u8;
        self.synth.sfx(Sfx::Alert);
        let k = Kin::wild(sp as _, l, &mut self.rng);
        self.fade_to(Go::Fight(Foe::Wild, vec![k]));
    }

    // ------------------------------------------------------------ flying
    /// What the map screen offers for the place under its cursor.
    pub(crate) fn fly_hint(&self, to: usize) -> Option<&'static str> {
        if !VILLAGES.iter().any(|v| v.0 == to) || !self.been[to] || !self.knows(FLY) || to == self.map { return None; }
        Some("A: fly here")
    }
    /// A on the map screen.
    pub fn fly_to(&mut self, to: usize) {
        if !self.knows(FLY) { return if self.flags[F_BEACON + 1] { self.open("It's a long way on foot. Someone in Kilnrow talks of flying.", None) } else { self.synth.sfx(Sfx::Bump) }; }
        let no = if to == self.map { "You're already here." }
            else if !self.been[to] { "You can't fly somewhere you've never been. You'd never find the door." }
            else if landing(to).is_none() { "There's nowhere good to land out there. Pick a village." }
            else if !open_sky(self.map) { "You'd only bump your head. You'll have to walk out from here first." }
            else if self.afloat() { "Nobody can take off from the water. Swim ashore first." }
            else { "" };
        if !no.is_empty() { self.synth.sfx(Sfx::Bump); return self.open(no, None); }
        match self.helper(FLY) {
            Ok(i) => self.open(&format!("Fly to {} on {}?", MAPS[to].name, self.party[i].name()), Some(vec![Ev::Skill(Act::Fly(to, i, 0))])),
            Err(Some(i)) => self.open(&format!("{} could carry you, but it needs a rest first.", self.party[i].name()), None),
            Err(None) => self.open(&format!("None of your kin can carry you. {}", SKILLS[FLY].who), None),
        }
    }
}
