//! Turns the full game's maps of the first story into what core/src/tale.rs reads: who and what is where, and scripts for
//! what they say and do. The words come from the full game, except where they are about something only it has.
use lanternkin::flags::nooks::skills::NANA;
use lanternkin::{
    data::*,
    features::puzzle::BEACON_STONES,
    features::skills::{self, Thing::*, LESSONS, ROADS, SKILLS, VILLAGES, WARDENS, WATERS},
    story,
    world::home::DRAWN,
    world::maps::*,
    world::patches::{patch, Patch},
};
use lanternkin_core::tale::{self, bit, op, NEVER};

use std::sync::LazyLock;

/// The places of the first story: everything up to the Tallow Light.
pub const LITE: std::ops::RangeInclusive<usize> = WICK..=CSALT;

/// Ground that the full game has cleared or built on since Lite was finished: map, x, y and what Lite keeps there.
#[rustfmt::skip]
const KEPT: &[(usize, usize, usize, &str)] = &[
    (WICK, 23, 11, "TTTTTT"),
    (WICK, 8, 12, "T"),
    (WICK, 23, 12, "TTTTTT"),
    (WICK, 8, 13, "T"),
    (WICK, 23, 13, "TTTTTT"),
    (WICK, 7, 14, "TT"),
    (WICK, 23, 14, "TTTTTT"),
    (WICK, 21, 15, "."),
    (WICK, 23, 15, "TTTTTT"),
    (WICK, 21, 16, "TTTTTTTT"),
    (MOSS, 16, 2, "#"),
    (MOSS, 19, 17, "TTTT"),
    (MOSS, 19, 18, "TTTT"),
    (SHORE, 33, 1, "T"),
    (SHORE, 33, 2, "T"),
    (SALT, 24, 1, "T"),
    (SALT, 24, 2, "T"),
];

/// Roads that go on in the full game only, so that they have a word to say about it here.
const ROADS_ON: &[Patch] = &[
    Patch::Add(MOSS, &[(0, 7)], 'E', ':', Entity::Warp(FROGWALK, '1', LEFT)),
    Patch::Add(KILN, &[(13, 0)], 'i', 'V', Entity::Warp(KILNWAY, '1', UP)),
    Patch::Add(SALT, &[(25, 8)], 'i', ':', Entity::Warp(ROPELOFT, '1', UP)),
];

/// The maps as they were first drawn, without anything that the full game's features and later stories add to them.
pub static MAPS: LazyLock<Vec<Map>> = LazyLock::new(|| {
    let mut maps = DRAWN.to_vec();
    for &(map, x, y, kept) in KEPT {
        let map = &mut maps[map];
        let mut rows = map.rows.to_vec();
        let row = rows[y];
        rows[y] = format!("{}{kept}{}", &row[..x], &row[x + kept.len()..]).leak();
        map.rows = rows.leak();
    }
    for map in &mut maps {
        let there = |mark: char| map.rows.iter().any(|row| row.contains(mark));
        map.entities = map.entities.iter().copied().filter(|entity| there(entity.0)).collect::<Vec<_>>().leak();
    }
    patch(&mut maps, ROADS_ON);
    maps
});

/// Words that need changing, and what they become.
const WORDS: &[(&str, &str)] = &[
    (" I measure them for the records and pay for good numbers.", ""),
    (" There's a purse for every finisher.", " Shout for the slow ones, they need it."),
    ("Skyreach Fell is full of them.", "Gullstep Shore has a few."),
    (
        "Open the map, pick a village you know, and",
        "Choose Fly from the menu, pick a village you know, and",
    ),
    (
        "\nAnd the ferry is running again! It goes from the end of the pier, out to the far isles.",
        "\nAnd the ferry is running again! It's full of folk going home.",
    ),
    ("Pick a village you know on the map and press A.", "Choose Fly from the menu."),
    ("Face it and press A.", "Just walk in."),
    ("Face one and press A.", "Walk up to one and try it."),
];
fn word(s: &str) -> String {
    WORDS.iter().fold(s.to_string(), |s, w| s.replace(w.0, w.1))
}

#[derive(Default, Clone)]
struct Script(Vec<u8>);
impl Script {
    fn op(mut self, b: &[u8]) -> Self {
        self.0.extend(b);
        self
    }
    fn text(mut self, s: &str) -> Self {
        let s = word(s);
        assert!(s.is_ascii(), "{s}: the calculator's letters are plain ones");
        self.0.extend((s.len() as u16).to_le_bytes());
        self.0.extend(s.bytes());
        self
    }
    fn say(self, s: &str) -> Self {
        self.op(&[op::SAY]).text(s)
    }
    fn set(self, f: u8) -> Self {
        self.op(&[op::SET, f])
    }
    fn end(self) -> Self {
        self.op(&[op::END])
    }
    fn then(mut self, inner: Script) -> Self {
        self.0.extend((inner.0.len() as u16).to_le_bytes());
        self.0.extend(inner.0);
        self
    }
    /// `inner` happens only if the test in `b` holds.
    fn when(self, b: &[u8], inner: Script) -> Self {
        self.op(b).then(inner)
    }
    fn ask(self, s: &str, yes: Script) -> Self {
        self.op(&[op::ASK]).text(s).then(yes)
    }
    fn join(self, sp: u16, lvl: u8) -> Self {
        let s = sp.to_le_bytes();
        self.op(&[op::JOIN, s[0], s[1], lvl])
    }
}
fn new() -> Script {
    Script::default()
}

/// Someone or something on a map, while `on` is set and `off` isn't.
pub struct Stand {
    pub x: i32,
    pub y: i32,
    pub on: u8,
    pub off: u8,
    bits: u8,
    dir: u8,
    script: Script,
}
fn byte(n: usize) -> u8 {
    u8::try_from(n).expect("fits a byte")
}

/// When something is there at all, by flags. None if it never is in this edition.
pub fn when(e: &Entity) -> Option<(u8, u8)> {
    Some(match e {
        Entity::Fog(f) => (NEVER, byte(*f)),
        Entity::Item(i, ..) => (NEVER, byte(item_flag(*i))),
        Entity::Nook(i, _) => (NEVER, tale::F_NOOK + byte(*i)),
        Entity::Starter(_) => (NEVER, tale::F_START),
        Entity::Boss => (NEVER, tale::F_END),
        Entity::Later(f, ..) | Entity::Stall(_, _, f) => (byte(*f), NEVER),
        Entity::If(w, _, Entity::Thing(_)) if w.on == [skills::F_GAP] => (tale::F_GAP, NEVER),
        Entity::If(w, _, Entity::Thing(_)) if w.off == [skills::F_GAP] => (NEVER, tale::F_GAP),
        Entity::Asker(..) | Entity::Trial | Entity::If(..) => return None,
        Entity::Npc(..)
        | Entity::Pastime(..)
        | Entity::Keeper(..)
        | Entity::Sign(_)
        | Entity::Beacon(_)
        | Entity::Host(_)
        | Entity::Shop(_)
        | Entity::Warp(..)
        | Entity::Thing(_) => (NEVER, NEVER),
        Entity::Guardian(..) | Entity::Piece(_) | Entity::Mist(..) | Entity::Actor(..) => {
            panic!("the first story has nothing like this")
        }
    })
}
/// The ground there: what a condition of the later story would have opened stays shut.
pub fn tile(m: &Map, x: i32, y: i32) -> char {
    let c = m.raw(x, y);
    match m.entities.iter().find(|e| e.0 == c) {
        Some((_, _, Entity::If(w, shut, _))) if w.off != [skills::F_GAP] => {
            if *shut == '.' && solid(*shut) {
                '#'
            } else {
                *shut
            }
        }
        // The sea takes the middle of the causeway; the planks are a thing that bridges it.
        Some((_, _, Entity::If(..))) => '~',
        Some(e) => e.1,
        None => c,
    }
}

/// The last of these that is true by now.
fn news(talk: &[(usize, &str)]) -> Script {
    let mut s = new();
    for (f, t) in talk.iter().rev() {
        if *f == F_ALWAYS {
            return s.say(t);
        }
        s = s.when(&[op::IF, byte(*f)], new().say(t).end());
    }
    s
}
fn known(k: usize) -> u8 {
    tale::F_SKILL + byte(k)
}
fn teacher(k: usize) -> String {
    format!(
        "{} in {} would know a way, if that beacon were burning.",
        KEEPERS[WARDENS[skills::taught_by(k)].keeper].name,
        MAPS[LESSONS.iter().find(|l| l.skill == k).unwrap().map].name
    )
}
fn nobody(k: usize) -> String {
    let l = LESSONS.iter().find(|l| l.skill == k).unwrap();
    format!(
        "None of your kin can help just now. {}{}",
        SKILLS[k].who,
        if l.spare.is_some() {
            format!(" Somebody in {} has one to spare.", MAPS[l.map].name)
        } else {
            String::new()
        }
    )
}
fn elsewhere(to: usize, under: char) -> &'static str {
    match (to, under) {
        (LOW, _) => "The ferry has just left. There'll be another, in a longer story than this one.",
        (BAKERY, _) => "The bakery is shut. A note on the door says: 'Gone to look at the view.'",
        (_, 'D') => "You knock. Nobody's home.",
        (_, 'V') => "The way in is choked with rubble. Something old is behind it, but that's a longer story.",
        _ => "The road goes on from here, into a longer story than this one.",
    }
}
fn duel(k: usize) -> Script {
    let kp = &KEEPERS[k];
    let mut s = new()
        .say(&format!("{}: {}", kp.name, kp.intro))
        .op(&[op::DUEL, byte(k)])
        .set(byte(k))
        .say(&format!("{}: {}", kp.name, kp.beaten));
    if kp.pay > 0 {
        let p = (kp.pay as u16).to_le_bytes();
        s = s.op(&[op::PAY, p[0], p[1]]);
    }
    let Some(n) = kp.beacon else { return s };
    let w = &WARDENS[n];
    s = s.op(&[op::LIGHT, tale::F_BEACON + byte(n)]).say(&format!(
        "The {} Light burns again! Colour floods back, and somewhere nearby the fog lets go.",
        ["Moss", "Kiln", "Salt"][n]
    ));
    if n == 2 {
        s = s.set(tale::F_GAP);
    }
    s = s.say(&format!("{}: {}", kp.name, w.first));
    for (says, _, skill) in w.shows.iter().flatten() {
        s = s.say(&format!("{}: {says}", kp.name)).set(known(*skill)).say(&format!(
            "You learned to ask kin to {}! {}\n{}",
            SKILLS[*skill].name.to_lowercase(),
            SKILLS[*skill].how,
            SKILLS[*skill].who
        ));
    }
    s.say(&format!("{}: {}", kp.name, w.last))
}
fn hearts(i: usize) -> &'static [usize] {
    [&[FERNHEART, RILLHEART][..], &[COALHEART, CRAGHEART, FERNHEART], &[RILLHEART, GALEHEART, BOLTHEART]][i]
}
fn sells(more: &[usize]) -> Script {
    let mut b = vec![op::SHOP, byte(more.len())];
    b.extend(more.iter().map(|i| byte(*i)));
    new().op(&b)
}

/// Everything on a map that the first story has a use for.
pub fn cast(id: usize) -> Vec<Stand> {
    let m = &MAPS[id];
    let mut all = vec![];
    for y in 0..m.h() {
        for x in 0..m.w() {
            let Some(ent) = m.ent(x, y) else { continue };
            let Some((on, off)) = when(ent) else { continue };
            let c = m.raw(x, y);
            let (mut bits, mut dir) = (bit::SOLID, 0);
            let script = match ent {
            Entity::Npc(_, d, talk) | Entity::Later(_, _, d, talk) | Entity::Pastime(_, _, d, talk) => {
                dir = *d;
                let mut s = new();
                for l in LESSONS.iter().filter(|l| l.map == id && l.who == c) {
                    let Some((sp, lvl, says)) = l.spare else { continue };
                    s = s.when(&[op::IF, known(l.skill)], new().when(&[op::LACKING, byte(l.skill)], new().say(says).join(sp, lvl).end()));
                }
                s.0.extend(news(talk).0);
                s
            }
            Entity::Sign(s) => new().say(s),
            Entity::Fog(f) => {
                bits |= bit::BUMP;
                new().say(match *f {
                    F_START => "The Hush lies thick on the road. You'd need a kin's light to get through.",
                    F_BEACON => "A wall of cold fog. It won't part until the Moss Light burns again.",
                    82 => "A wall of cold fog. It won't part until the Kiln Light burns again.",
                    _ => "A wall of cold fog. It won't part until the Salt Light burns again.",
                })
            }
            Entity::Item(i, it, n) => new().set(byte(item_flag(*i))).op(&[op::GIVE, byte(*it), byte(*n as usize)]),
            Entity::Keeper(k, d) => {
                (dir, bits) = (*d, bits | bit::SIGHT);
                let kp = &KEEPERS[*k];
                new().when(&[op::IF, byte(*k)], new().say(&format!("{}: {}", kp.name, kp.after)).end()).op(&duel(*k).0)
            }
            Entity::Beacon(n) => new().when(&[op::IF, tale::F_BEACON + byte(*n)], new().say("The beacon burns steadily. Moths and small kin circle the glow.").say(BEACON_STONES[*n]).end())
                .say("The great brazier is cold and wet with fog.").say(BEACON_STONES[*n]),
            Entity::Host(_) => new().say("Welcome to the hearth! Come in, sit down, get warm.").op(&[op::HEAL]).ask("Would you like to visit the kin lodge out back?", new().op(&[op::LODGE])),
            Entity::Shop(_) => new().say("Lamp oil, honey, lanterns! What'll it be?").op(&sells(&[]).0),
            Entity::Stall(i, ..) => new().say("Heartstones, still warm! And the usual, of course.").op(&sells(hearts(*i)).0),
            Entity::Starter(sp) => {
                let s = &SPECIES[*sp as usize];
                let kind = s.ty.name();
                let one = if "AEIOU".contains(&kind[..1]) { "an" } else { "a" };
                new().ask(&format!("{}, {one} {kind} kin. {}\nIt looks up at your lantern. Travel together?", s.name, s.note), new().set(tale::F_START).join(*sp, 5)
                    .say("The other two curl up by Nana's hearth, quite content.\nNana Tallow: What a pair you make! Now, bouts. The dots by a kin's name are its Focus. Strong moves spend it, and every turn brings a little back. Brace to gather more.\nGo north through Fernway to Mossmere. Find Warden Brindle, and wake the Moss Light. I'll keep the fire in."))
            }
            Entity::Boss => new().say("The great lamp is dark. The fog in the room breathes in...\n...and turns to look at you.").op(&[op::BOSS, 24, 0, 24])
                .say("The fog falls away. Beneath it stands a stag, blinking at your lantern as if it had never seen anything so kind.\nIt was never wicked. It was only left alone in the dark.\nYou lift your light to the old lamp, and the Tallow Light wakes.")
                .op(&[op::LIGHT, tale::F_END]).join(25, 25).op(&[op::ENDING]),
            Entity::Nook(i, Find(loot)) => loot.iter().fold(new().set(tale::F_NOOK + byte(*i)), |s, p| match p {
                Prize::Item(it, n) => s.op(&[op::GIVE, byte(*it), byte(*n as usize)]),
                // There are no charms here.
                Prize::Charm(_) => s.op(&[op::GIVE, byte(BRIGHT), 3]),
            }),
            Entity::Nook(i, Snag(k)) => {
                let road = ROADS.iter().find(|r| r.nook == *i);
                if road.is_some() { bits |= bit::BUMP; }
                let what = road.map_or(match *k { skills::PRUNE => "Brambles have grown right across the way.", skills::SHINE => "The dark here is old and thick. Your lantern won't go in.", _ => "A great stone, cracked right through." }, |r| r.what);
                let how = match *k { skills::PRUNE => "prune it back", skills::SHINE => "shine a way through", _ => "crumble it" };
                new().when(&[op::IF, known(*k)], new()
                    .when(&[op::HELPER, byte(*k)], new().ask(&format!("{what}\nAsk {{}} to {how}?"), new().set(tale::F_NOOK + byte(*i))).end())
                    .say(&format!("{what}\n{}", nobody(*k))).end())
                    .say(&format!("{what}\n{}", teacher(*k)))
            }
            Entity::Warp(to, mark, d) => if LITE.contains(to) {
                bits = bit::STEP;
                let (tx, ty) = MAPS[*to].find(*mark).expect("checked by the game's own tests");
                let (dx, dy) = delta(*d);
                new().op(&[op::GO, byte(*to), (tx + dx) as u8, (ty + dy) as u8, *d])
            } else { bits |= bit::BUMP; new().say(elsewhere(*to, tile(m, x, y))) },
            // The planks across the gap, and what the sea says where they were.
            Entity::If(w, ..) if w.off == [skills::F_GAP] => {
                all.push(Stand { x, y, on: tale::F_GAP, off: NEVER, bits: bit::BUMP, dir: 0, script: new().say(&format!("The sea has taken the middle of the causeway. Only a few old posts still stand.\n{}", nobody(skills::SWIM))) });
                bits = bit::BRIDGE;
                new()
            }
            Entity::If(..) => { bits = bit::STEP; new() }
            Entity::Thing(_) => new().when(&[op::IF, tale::F_GAP], new().say("You lean on the old winch. It groans, thinks about it, and turns.\nNew planks rattle out across the gap, one by one. The causeway is whole again!").op(&[op::UNSET, tale::F_GAP]).end())
                .say("The winch has done its work. The planks are down, and they'll hold."),
            _ => unreachable!("`when` leaves these out"),
        };
            all.push(Stand { x, y, on, off, bits, dir, script });
        }
    }
    all
}

fn list(o: &mut Vec<u8>, all: &[Vec<u8>]) {
    o.push(byte(all.len()));
    o.extend(all.iter().flatten());
}
fn long(s: &[u8]) -> Vec<u8> {
    let mut b = u16::try_from(s.len()).unwrap().to_le_bytes().to_vec();
    b.extend(s);
    b
}
fn wild(w: impl Iterator<Item = (u16, u32)>) -> Vec<Vec<u8>> {
    w.map(|w| {
        let b = w.0.to_le_bytes();
        vec![b[0], b[1], byte(w.1 as usize)]
    })
    .collect()
}
/// The first part of a place's file, before anything to do with pictures. `Place::read` says what it is made of.
pub fn front(id: usize, back: usize) -> Vec<u8> {
    let m = &MAPS[id];
    let mut o = long(m.name.as_bytes());
    let sky = [Weather::Clear, Weather::Sun, Weather::Rain, Weather::Gale, Weather::Fog]
        .iter()
        .position(|w| *w == story::sky(id))
        .unwrap();
    // Muted by this much in 32 until the light is back.
    let gloom = if matches!(m.biome, Biome::Marsh | Biome::Tower) { 13 } else { 10 };
    let waters = WATERS.iter().find(|w| w.0 == id);
    o.extend([
        m.w() as u8,
        m.h() as u8,
        byte(back),
        byte(sky),
        byte(m.lit_by),
        gloom,
        m.dark as u8 | (skills::open_sky(id) as u8) << 1 | (waters.is_some() as u8) << 2,
        m.lvls.0,
        m.lvls.1,
    ]);
    list(&mut o, &wild(m.wild.iter().copied()));
    list(&mut o, &wild(waters.iter().flat_map(|w| w.1).map(|k| (k.0 as u16, k.1))));
    let (mut scripts, mut things) = (Vec::<Vec<u8>>::new(), vec![]);
    for t in cast(id) {
        let s = long(&t.script.0);
        let i = scripts.iter().position(|o| *o == s).unwrap_or_else(|| {
            scripts.push(s);
            scripts.len() - 1
        });
        things.push(vec![t.x as u8, t.y as u8, t.on, t.off, t.bits, t.dir, byte(i)]);
    }
    list(&mut o, &scripts);
    list(&mut o, &things);
    for y in 0..m.h() {
        for x in 0..m.w() {
            o.push(u8::try_from(tile(m, x, y)).unwrap());
        }
    }
    o
}
/// What belongs to no place: `World::new` reads it.
pub fn tale() -> Vec<u8> {
    let mut o: Vec<u8> = (0..SPECIES.len())
        .map(|sp| (0..skills::N_SKILLS).map(|k| (skills::suits(sp, k) as u8) << k).sum())
        .collect();
    list(
        &mut o,
        &VILLAGES
            .iter()
            .filter(|v| LITE.contains(&v.0))
            .map(|v| {
                let (x, y) = skills::landing(v.0).unwrap();
                let mut b = vec![byte(v.0), x as u8, y as u8];
                b.extend(long(MAPS[v.0].name.as_bytes()));
                b
            })
            .collect::<Vec<_>>(),
    );
    let nana = new().when(&[op::IF, tale::F_NOOK + byte(NANA)], new().end()).when(&[op::UNLESS, tale::F_BEACON + 1], new().end()).set(tale::F_NOOK + byte(NANA))
        .say("Nana Tallow: I saw you coming over the roofs! I was out on the step before you'd landed, knees and all.")
        .when(&[op::IF, tale::F_BEACON + 2], new().say("Nana Tallow: Flying home just to say hello. Sable's idea, was it? Always lovely manners. Never could sit still for spelling."))
        .when(&[op::UNLESS, tale::F_BEACON + 2], new().say("Nana Tallow: Two lights, and you flew home to tell me! Sable's idea, was it? Always lovely manners. Never could sit still for spelling.\nThe Salt Light's next, then. Poor Marlo. Three years, and nobody to share a pot of honey with."))
        .say("Nana Tallow: Here, take this with you. And land on the grass next time, love, not the washing.").op(&[op::GIVE, byte(HONEY), 3]);
    let common = [
        new().say("Long ago, the island of Tarnholm kept three beacons, and the kin of light came gladly to its shores.\nThen the Hush rolled in from the sea. One by one, the beacons went dark.\nThis morning, Nana Tallow has asked for you."),
        new().say("The hearth is warm. You and your kin rest a while.").op(&[op::HEAL]),
        new().say("Rows of well-loved books. One is titled 'Moths: A Defence'."),
        new().say("The water is cold and clear."),
        new().say("A lamp post. It hums a little when you stand close."),
        nana,
        new().say("The Hush lies low on this water. No kin will swim here until the light is back."),
        new().say(&format!("The water is cold and clear.\n{}", nobody(skills::SWIM))),
    ];
    list(&mut o, &common.iter().map(|s| long(&s.0)).collect::<Vec<_>>());
    o
}
