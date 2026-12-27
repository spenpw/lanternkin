//! Every species: the first fifty by hand, the rest worked out from their row in roster.rs.
use super::roster::{Role, Row, ROSTER};
use super::*;
use crate::lazy::Lazy;
use Trait::*;
use Ty::*;

/// The first 256 kin live wild, grow from those that do, or are met in the first story. The two after them are legends
/// of the new one, and then come the kin of the deep. They all stay out of the grass, the trials and the journal's count until the player has seen them.
pub const N_COMMON: usize = 256;
pub const WICKERLORN: u16 = 256;
pub const STILLWICK: u16 = 257;
/// From here on they live only at the bottom of the sea.
pub const FIRST_OF_THE_DEEP: usize = 258;
/// From here on they live only in Solmark, the second land.
pub const FIRST_OF_SOLMARK: usize = 266;

/// The three that Nana offers.
pub const FIRST_KIN: [u16; 3] = [0, 2, 4];

pub struct Species {
    pub name: &'static str,
    pub ty: Ty,
    pub ty2: Option<Ty>,
    pub traits: [Trait; 2],
    /// hp, attack, guard, speed
    pub base: [i32; 4],
    /// The level it blazes up at, and the species it becomes.
    pub evo: Option<(u8, u16)>,
    /// Other forms a heartstone can bring out: (item, species).
    pub alt: Vec<(usize, u16)>,
    /// (level, move). For everything it knows by growing, ask `learnset`.
    pub learn: Vec<(u8, u8)>,
    /// How readily it follows a lantern, in per cent.
    pub catch: u32,
    /// Its page in the journal.
    pub note: &'static str,
}

impl Species {
    pub fn types(&self) -> [Ty; 2] {
        [self.ty, self.ty2.unwrap_or(self.ty)]
    }

    /// How hard a type of move lands on this species.
    pub fn takes(&self, ty: Ty) -> f32 {
        (ty.against(self.ty) * self.ty2.map_or(1.0, |own| ty.against(own))).clamp(0.4, 2.0)
    }
}

/// Every kin: the hand-drawn fifty, then the roster built from the creature kit.
pub static SPECIES: Lazy<Vec<Species>> = Lazy::new(|| {
    let mut all: Vec<Species> = HAND.iter().zip(MAKEUP).map(|(hand, makeup)| by_hand(hand, makeup)).collect();
    let mut from = 0; // level at which the row above blazes up into this one
    for row in ROSTER {
        all.push(from_roster(all.len(), row, from));
        from = row.up;
    }
    for &(from, stone, into) in HEARTS {
        all[from].alt.push((stone, into));
    }
    all
});

fn by_hand(&(name, ty, base, evo, learn, catch, note): &Hand, &(ty2, one, other): &Makeup) -> Species {
    let (alt, learn) = (vec![], learn.to_vec());
    Species { name, ty, ty2, traits: [one, other], base, evo, alt, learn, catch, note }
}

/// Works a kin out from its row. Its number scatters what the row leaves open, so that neighbours differ.
fn from_roster(id: usize, row: &Row, from: u8) -> Species {
    let total = [0, 192, 238, 284, 318, 340][row.tier as usize] as f32;
    let share = match row.role {
        Role::Even => [1.05, 1.0, 1.0, 0.95],
        Role::Swift => [0.92, 1.0, 0.85, 1.23],
        Role::Fierce => [1.02, 1.22, 0.95, 0.81],
        Role::Sturdy => [1.05, 0.92, 1.35, 0.68],
        Role::Hearty => [1.38, 0.95, 1.02, 0.65],
        Role::Glass => [0.85, 1.22, 0.75, 1.18],
    };
    let scatter = |stat: usize| (id * 7 + stat * 5) as i32 % 5 - 2;
    let other_type = row.ty2.unwrap_or(row.ty);
    let first = trait_pool(row.ty)[id % 4];
    let pool = trait_pool(other_type);
    let second = *pool.iter().cycle().skip(id / 4 % 4 + 1).find(|other| **other != first).unwrap();
    Species {
        name: row.name,
        ty: row.ty,
        ty2: row.ty2,
        traits: [first, second],
        base: core::array::from_fn(|stat| (total / 4.0 * share[stat]) as i32 + scatter(stat)),
        evo: (row.up > 0).then_some((row.up, (id + 1) as u16)),
        alt: vec![],
        learn: study(id, row.ty, other_type, from),
        catch: [0, 68, 45, 28, 15, 14][row.tier as usize],
        note: row.note,
    }
}

/// Every (level, move) of a kin, with those of whatever it grew from. What it learns past level 50 is its own.
pub fn learnset(kind: usize) -> Vec<(u8, u8)> {
    let mut lessons = lessons_so_far(kind);
    lessons.extend(late_lessons(kind));
    lessons
}

/// The same up to level 50.
fn lessons_so_far(kind: usize) -> Vec<(u8, u8)> {
    let grows_into_it = |young: &Species| {
        young.evo.is_some_and(|(_, into)| into as usize == kind)
            || young.alt.iter().any(|(_, into)| *into as usize == kind)
    };
    let mut lessons = SPECIES.iter().position(grows_into_it).map_or(vec![], lessons_so_far);
    lessons.extend_from_slice(&SPECIES[kind].learn);
    lessons.sort_by_key(|(level, _)| *level);
    lessons
}

/// What every kin learns past level 50, by its own types only, whatever it was before: something mighty of its second
/// type, if it has one, and then all three of its first. The earliest comes after 50, so that a team which finished
/// Tarnholm's story still meets its foes there as they always were.
fn late_lessons(kind: usize) -> Vec<(u8, u8)> {
    let species = &SPECIES[kind];
    let late = (kind % 3) as u8;
    let [reliable, mighty, greatest] = mastery(species.ty);
    let second = species.ty2.map(|ty| (51 + late, mastery(ty)[1]));
    second
        .into_iter()
        .chain([(56 + late, reliable), (64 + late, mighty), (74 + late, greatest)])
        .collect()
}

/// Whether this is one of the moves that no kin learns before level 51.
pub fn is_late_move(id: u8) -> bool {
    mastery(MOVES[id as usize].ty).contains(&id)
}

/// The three moves of each type that are only learned past level 50, in the order they come.
fn mastery(ty: Ty) -> [u8; 3] {
    match ty {
        Plain => [105, 106, 107],
        Moss => [108, 109, 110],
        Ember => [111, 112, 113],
        Tide => [114, 115, 116],
        Gale => [117, 118, 119],
        Stone => [120, 121, 122],
        Spark => [123, 124, 125],
        Gloom => [126, 127, 128],
        Glow => [129, 130, 131],
    }
}

/// Heartstone changes: (from, stone, into).
#[rustfmt::skip]
const HEARTS: &[(usize, usize, u16)] = &[
    (72, COALHEART, 141), (72, DAYHEART, 246), (206, BOLTHEART, 184), (192, GALEHEART, 193), (98, NIGHTHEART, 234),
    (181, CRAGHEART, 227), (183, NIGHTHEART, 229),
    (110, FERNHEART, 224), (51, CRAGHEART, 173), (51, NIGHTHEART, 196), (164, DAYHEART, 201), (119, COALHEART, 212),
    (114, COALHEART, 240), (210, NIGHTHEART, 236), (174, BOLTHEART, 242),
    (84, DAYHEART, 249), (169, COALHEART, 218), (42, RILLHEART, 150), (122, FERNHEART, 91), (18, GALEHEART, 157),
    (59, RILLHEART, 187), (34, BOLTHEART, 238),
];

fn trait_pool(ty: Ty) -> [Trait; 4] {
    match ty {
        Plain => [Lucky, Steadfast, Quickstep, Hoarder],
        Moss => [Spiny, WindRider, Patient, DewDrinker],
        Ember => [HotTouch, SunRunner, Kindled, Sunbringer],
        Tide => [DewDrinker, Rainbringer, Frugal, Unshaken],
        Gale => [WindRider, Windcaller, Quickstep, Lucky],
        Stone => [RoundShell, Unshaken, Spiny, Steadfast],
        Spark => [Quickstep, Hoarder, Kindled, Rainbringer],
        Gloom => [FogBorn, Fogweaver, MirrorHide, Lucky],
        Glow => [Sunbringer, MirrorHide, Kindled, Frugal],
    }
}

/// Moves by type: free, quick or cheap, middling, clever, mighty, ultimate.
fn school(ty: Ty) -> [&'static [u8]; 6] {
    match ty {
        Plain => [&[0, 1], &[92], &[4, 53], &[2, 3, 94], &[93, 53], &[95, 59]],
        Moss => [&[5], &[60, 7], &[6, 47], &[9, 62, 10], &[8, 57, 61], &[63]],
        Ember => [&[11], &[43, 64], &[12, 49], &[14, 66, 38], &[13, 65], &[67]],
        Tide => [&[15], &[42, 18, 58], &[16, 68], &[39, 70, 45], &[17, 69], &[71]],
        Gale => [&[19], &[72], &[20, 73], &[22, 40, 74], &[21, 48], &[75]],
        Stone => [&[23], &[76, 78], &[24, 46], &[50, 2], &[25, 77], &[79]],
        Spark => [&[26], &[80], &[27, 55], &[29, 44, 82], &[28, 81], &[83]],
        Gloom => [&[30], &[54, 33, 84], &[85, 84], &[31, 51, 41, 86], &[32], &[87]],
        Glow => [&[34], &[88], &[35, 56], &[52, 90, 37, 38], &[36, 89], &[91]],
    }
}

/// What a roster kin learns, and when. `from` is the level it blazed up at, or 0 for a first form.
fn study(id: usize, ty: Ty, other_type: Ty, from: u8) -> Vec<(u8, u8)> {
    let [free, quick, middling, clever, mighty, ultimate] = school(ty);
    let [_, _, middling2, clever2, mighty2, ultimate2] = school(other_type);
    let pick = |moves: &[u8], shift: usize| moves[(id / 3 + shift) % moves.len()];
    let late = (id % 3) as u8;
    if from == 0 {
        vec![
            (1, pick(school(Plain)[0], id)),
            (1 + late, pick(free, 0)),
            (6 + late, pick(quick, 0)),
            (9 + late, pick(clever, 0)),
            (13 + late, pick(middling2, 1)),
            (18 + late, pick(middling, 0)),
            (22 + late, pick(clever2, 1)),
            (27 + late, pick(mighty, 0)),
            (33 + late, pick(mighty2, 1)),
            (40 + late, pick(ultimate, 0)),
        ]
    } else {
        vec![
            (from + 1, pick(middling2, 0)),
            (from + 4 + late, pick(mighty, 1)),
            (from + 8 + late, pick(clever2, 0)),
            (from + 12 + late, pick(ultimate2, 0)),
        ]
    }
}

type Makeup = (Option<Ty>, Trait, Trait);
type Hand = (&'static str, Ty, [i32; 4], Option<(u8, u16)>, &'static [(u8, u8)], u32, &'static str);

const fn s(
    name: &'static str,
    ty: Ty,
    base: [i32; 4],
    evo: Option<(u8, u16)>,
    learn: &'static [(u8, u8)],
    catch: u32,
    note: &'static str,
) -> Hand {
    (name, ty, base, evo, learn, catch, note)
}

#[rustfmt::skip]
const HAND: &[Hand] = &[
    s("Cobbin", Stone, [54,48,58,38], Some((14,1)), &[(1,0),(1,23),(6,2),(9,24),(13,3)], 45,
        "It gathers river cobbles for its back and is terribly proud of the arrangement."),
    s("Cairnox", Stone, [76,72,82,42], None, &[(16,4),(20,25),(24,2)], 25,
        "Travellers once followed Cairnox over the fells. Each stone on its back marks a journey."),
    s("Crickle", Spark, [46,52,42,62], Some((14,3)), &[(1,1),(1,26),(6,29),(9,27),(13,3)], 45,
        "Fiddles its legs to make sparks. The tune is always slightly flat."),
    s("Boltrill", Spark, [64,76,56,82], None, &[(16,1),(20,28),(24,35)], 25,
        "Its bow draws lightning down in time with the music. Never clap off-beat."),
    s("Tuffet", Gale, [50,50,46,56], Some((14,5)), &[(1,0),(1,19),(6,22),(9,20),(13,3)], 45,
        "Wears a scrap of cloud as a scarf. It rains a little when the chick is sad."),
    s("Galemantle", Gale, [70,74,60,76], None, &[(16,2),(20,21),(24,37)], 25,
        "It spreads its cloak of storm cloud over smaller birds in bad weather."),
    s("Thistlepip", Moss, [44,46,40,50], Some((13,7)), &[(1,0),(3,5),(7,1),(10,6)], 85,
        "Naps inside thistle blooms. Pickers have learned to knock first."),
    s("Brambadger", Moss, [70,72,66,50], None, &[(14,3),(18,8),(22,7)], 40,
        "Its mane fruits in autumn. It shares the berries, but only if asked nicely."),
    s("Loamling", Moss, [56,40,60,24], Some((16,9)), &[(1,5),(5,2),(8,7),(12,9)], 70,
        "Whatever is planted in its shell grows, including things nobody planted."),
    s("Bowerback", Moss, [92,60,82,28], None, &[(17,10),(21,8)], 30,
        "A whole orchard rides on its shell. Beekeepers follow it politely."),
    s("Rillet", Tide, [50,48,46,54], Some((15,11)), &[(1,0),(3,15),(7,18),(11,16)], 70,
        "The lamp on its tail guides minnows home through dark water."),
    s("Weirwyrm", Tide, [74,72,64,66], None, &[(16,3),(20,17),(25,37)], 25,
        "It curls around old sluice gates and minds the level of the river."),
    s("Ashlet", Ember, [44,54,42,54], Some((15,13)), &[(1,0),(3,11),(7,14),(11,12)], 70,
        "Hatches from coals left in a hearth overnight. Expects breakfast."),
    s("Kilnhen", Ember, [74,74,66,48], None, &[(16,2),(20,13)], 30,
        "Bakes a small loaf in its belly each morning. The crust is excellent."),
    s("Dimlet", Gloom, [46,48,46,46], Some((15,15)), &[(1,0),(4,30),(8,31),(11,33)], 75,
        "Swaddles itself in scraps of evening to stay cosy."),
    s("Gloamoth", Gloom, [64,72,56,78], None, &[(16,9),(20,32)], 30,
        "The lamps on its wings look like windows. Lost walkers find that comforting."),
    s("Glimble", Glow, [54,48,52,40], Some((17,17)), &[(1,0),(4,34),(9,35),(13,2)], 60,
        "Drifts along at knee height, humming. It is ticklish underneath."),
    s("Lumedusa", Glow, [82,68,68,52], None, &[(18,37),(21,36)], 25,
        "Old halls hung them from the rafters by invitation. They liked the dancing."),
    s("Kytling", Gale, [48,56,44,70], None, &[(1,0),(4,19),(9,20),(14,22),(19,21)], 60,
        "A kite that got away and never stopped being pleased about it."),
    s("Druzel", Stone, [52,54,72,30], None, &[(1,0),(5,23),(9,2),(12,24),(20,25)], 55,
        "Taps on cave walls and listens. The crystals ring back with gossip."),
    s("Barnabub", Tide, [60,56,72,34], None, &[(1,0),(5,15),(10,2),(13,16),(20,17)], 55,
        "Moved into a bell buoy and rings it whenever company calls."),
    s("Waxipede", Ember, [58,64,48,44], None, &[(1,0),(5,11),(9,14),(12,12),(20,13)], 50,
        "Each segment burns at its own pace. It only counts birthdays by the tallest."),
    s("Ampibbit", Spark, [64,60,56,46], None, &[(1,0),(5,26),(10,29),(13,27),(20,28)], 50,
        "Its throat charges as it croaks. A full chorus can light a harbour."),
    s("Hushling", Gloom, [50,58,46,58], None, &[(1,30),(8,33),(14,31),(20,32)], 45,
        "A scrap of fog that forgot what it was lost from. Fond of warm pockets."),
    s("Umbrahart", Gloom, [138,76,72,60], None, &[(1,30),(1,33),(1,31),(1,32)], 0,
        "The heart of the Hush. Its antler lamps have been dark for a hundred years."),
    s("Dawnhart", Glow, [90,82,72,72], None, &[(1,34),(1,35),(1,37),(1,36)], 20,
        "Where it walks at first light, the frost forgets to settle."),
    s("Truffin", Moss, [54,46,48,40], Some((16,27)), &[(1,0),(3,5),(7,9),(11,47)], 70,
        "Roots about for truffles and is always surprised to find the one on its own head."),
    s("Mycoboar", Moss, [84,74,70,46], None, &[(16,54),(20,57),(24,53)], 30,
        "The mushrooms on its back glow when it is pleased. A forest at night is full of pleased boars."),
    s("Drizzlamb", Tide, [50,42,50,50], Some((17,29)), &[(1,0),(3,15),(7,39),(11,18),(14,20)], 60,
        "A lamb that wandered into a raincloud and came out wearing it."),
    s("Nimbram", Tide, [78,64,72,62], None, &[(17,45),(20,44),(24,17)], 25,
        "Farmers leave gates open for Nimbram in dry summers and close them again quickly."),
    s("Matchit", Ember, [44,54,40,62], Some((16,31)), &[(1,1),(3,11),(7,43),(11,49)], 65,
        "Strikes its tail on tree bark. Woodland kin have asked it, kindly, to stop."),
    s("Bonfurl", Ember, [64,78,54,86], None, &[(17,48),(20,38),(24,13)], 25,
        "Glides from hilltop to hilltop at midsummer, lighting each bonfire as it lands."),
    s("Tickadee", Gale, [44,50,46,64], Some((18,33)), &[(1,19),(4,26),(8,29),(12,20)], 60,
        "Someone built the first one. Nobody knows who built the rest."),
    s("Belfrey", Gale, [72,66,68,70], None, &[(18,44),(21,48),(25,28)], 25,
        "It strikes the hour from inside its own chest. Never late, never sorry."),
    s("Pewterpup", Stone, [54,54,60,42], Some((18,35)), &[(1,0),(4,23),(8,2),(12,46)], 60,
        "Rusts a little when left out in the rain, and sulks until polished."),
    s("Forgehound", Stone, [78,82,78,56], None, &[(18,12),(21,50),(25,25)], 25,
        "Blacksmiths once shared their fires with it. It still brings them horseshoes."),
    s("Blotlet", Gloom, [48,50,44,56], Some((18,37)), &[(1,0),(4,30),(8,54),(12,58)], 60,
        "Leaves a small neat puddle wherever it naps. Some of them look like maps."),
    s("Quillpus", Gloom, [72,74,62,64], None, &[(18,41),(21,17),(25,32)], 25,
        "Has written nine books and lent out all of them. It remembers who has which."),
    s("Wickub", Glow, [52,54,48,54], Some((20,39)), &[(1,0),(4,34),(9,3),(13,56)], 50,
        "Its tuft goes out when it sneezes. It pretends not to notice."),
    s("Chandelion", Glow, [80,82,68,68], None, &[(20,38),(23,12),(27,36)], 20,
        "Great halls were built tall so that Chandelion could sit in them comfortably."),
    s("Sedgeling", Moss, [48,48,44,56], Some((17,41)), &[(1,19),(4,15),(8,5),(12,47)], 65,
        "Stands very still and believes that makes it a reed. The fish are not so sure."),
    s("Herondell", Moss, [72,72,60,70], None, &[(17,42),(20,10),(24,57)], 25,
        "Ducklings nest among its feathers. It walks carefully all spring."),
    s("Steepotter", Tide, [66,58,62,54], None, &[(1,15),(5,43),(10,37),(15,16),(20,45)], 45,
        "It will not discuss anything important until the tea has steeped."),
    s("Dustbun", Gloom, [46,50,44,72], None, &[(1,1),(5,30),(9,22),(13,51),(18,33)], 60,
        "Lives under wardrobes. Multiplies when nobody is looking."),
    s("Cawlico", Gloom, [58,66,50,68], None, &[(1,30),(6,19),(10,31),(15,20),(20,59)], 50,
        "Sewn from the scraps of nine scarecrows. It holds no grudges, but it does remember."),
    s("Geminnow", Stone, [50,60,64,60], None, &[(1,15),(6,23),(11,56),(16,42),(21,24)], 45,
        "Cut like a jewel and twice as vain. Always turns its best facet to the light."),
    s("Thrumbee", Spark, [56,62,50,66], None, &[(1,26),(6,5),(10,55),(15,57),(20,28)], 50,
        "The hum of one can light a reading lamp. A hive could run a tram."),
    s("Menhirk", Stone, [90,64,88,20], None, &[(1,23),(6,50),(12,34),(17,56),(22,25)], 35,
        "It stood in one place for four thousand years and then thought better of it."),
    s("Auroryx", Glow, [84,84,74,88], None, &[(1,34),(1,48),(1,56),(1,40),(26,36)], 18,
        "Seen on the high fell on the coldest nights, running just ahead of the lights."),
    s("Fathomaw", Tide, [110,88,82,44], None, &[(1,15),(1,58),(1,54),(1,45),(1,41),(28,17)], 18,
        "It swallowed a lighthouse lamp so the deep would have one too."),
];

/// Second type and the two possible traits, by species.
#[rustfmt::skip]
const MAKEUP: &[Makeup] = &[
    (None, RoundShell, Spiny), (Some(Ember), RoundShell, Steadfast), (None, Quickstep, Kindled),
    (None, Lucky, Rainbringer), (None, WindRider, Kindled), (Some(Tide), WindRider, Rainbringer),
    (None, Spiny, Lucky), (Some(Stone), Spiny, Unshaken), (None, RoundShell, Patient),
    (Some(Stone), DewDrinker, RoundShell), (None, DewDrinker, Kindled), (Some(Gale), DewDrinker, Unshaken),
    (None, HotTouch, Kindled), (Some(Stone), HotTouch, Sunbringer), (None, FogBorn, Hoarder),
    (Some(Gale), FogBorn, Lucky), (None, Patient, MirrorHide), (Some(Tide), MirrorHide, Sunbringer),
    (None, WindRider, Windcaller), (Some(Glow), Steadfast, MirrorHide), (Some(Stone), RoundShell, DewDrinker),
    (Some(Glow), Kindled, HotTouch), (Some(Tide), Rainbringer, Frugal), (None, FogBorn, Fogweaver),
    (None, Fogweaver, Fogweaver), (None, Sunbringer, Steadfast),
    (Some(Gloom), Hoarder, Patient), (Some(Gloom), Hoarder, Spiny), (Some(Gale), Rainbringer, DewDrinker),
    (Some(Gale), Rainbringer, Unshaken), (None, Quickstep, HotTouch), (Some(Gale), SunRunner, HotTouch),
    (Some(Spark), Quickstep, Windcaller), (Some(Spark), Windcaller, Steadfast), (None, Steadfast, Kindled),
    (Some(Ember), Steadfast, HotTouch), (Some(Tide), FogBorn, Frugal), (Some(Tide), Frugal, Fogweaver),
    (None, SunRunner, Kindled), (Some(Ember), Sunbringer, SunRunner), (Some(Tide), Patient, DewDrinker),
    (Some(Tide), DewDrinker, WindRider), (Some(Ember), HotTouch, Patient), (Some(Gale), Quickstep, FogBorn),
    (Some(Gale), Lucky, MirrorHide), (Some(Tide), MirrorHide, Lucky), (Some(Moss), Hoarder, WindRider),
    (Some(Glow), Unshaken, RoundShell), (Some(Gale), Windcaller, SunRunner), (Some(Gloom), Fogweaver, Hoarder),
];
