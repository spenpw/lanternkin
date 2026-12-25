//! The three ruins of the first story: their maps, their rooms and the hints for them.
use super::*;
use crate::data::*;
use crate::engine::audio::Tune;
use crate::world::maps::*;
use Ent::{Piece as Pc, Warp};

pub const F_TUMBLE: usize = 150; // and 151, 152, then the chest
pub const F_GALLERY: usize = 154; // and 155, 156, then the chest
pub const F_HALL: usize = 158; // to 161, then the chest and the friend

pub(super) const RUINS: &[Room] = &[
    Room { map: TUMBLE, area: [3, 28, 11, 36], flag: F_TUMBLE },
    Room { map: TUMBLE, area: [3, 17, 11, 27], flag: F_TUMBLE + 1 },
    Room { map: TUMBLE, area: [3, 6, 11, 16], flag: F_TUMBLE + 2 },
    Room { map: GALLERY, area: [2, 27, 12, 36], flag: F_GALLERY },
    Room { map: GALLERY, area: [2, 15, 12, 26], flag: F_GALLERY + 1 },
    Room { map: GALLERY, area: [2, 3, 12, 14], flag: F_GALLERY + 2 },
    Room { map: HALL, area: [2, 28, 12, 37], flag: F_HALL },
    Room { map: HALL, area: [2, 21, 12, 27], flag: F_HALL + 1 },
    Room { map: HALL, area: [2, 12, 12, 20], flag: F_HALL + 2 },
    Room { map: HALL, area: [2, 5, 12, 11], flag: F_HALL + 3 },
];

/// What the stones at the three beacons say. The last bowls in the Lampwrights' Hall ask for it.
pub const BEACON_STONES: [&str; 3] = [
    "Cut into its foot: 'MOSS LIGHT. SECOND BUILT, FOR THE LAKE.'",
    "Cut into its foot: 'KILN LIGHT. THIRD BUILT, FOR THE ROAD.'",
    "Cut into its foot: 'SALT LIGHT. FIRST BUILT, FOR THE SHIPS.'",
];

// ---------------------------------------------------------------- maps

/// Quiet, unhaunted places: no wild kin, and colour returns when the last room is solved.
const fn ruin(
    name: &'static str,
    lit_by: usize,
    rows: &'static [&'static str],
    ents: &'static [(char, char, Ent)],
) -> Map {
    Map {
        name,
        biome: Biome::Cave,
        tune: Tune::Cave,
        roof: 0,
        lit_by,
        dark: false,
        wild: &[],
        lvls: (0, 0),
        rows,
        ents,
    }
}

pub const TUMBLE_MAP: Map = ruin(
    "The Tumbledown",
    F_TUMBLE + 2,
    &[
        "%%%%%%%%%%%%%%%",
        "%%%%%%%%%%%%%%%",
        "%%%%%%^qqq^%%%%",
        "%%%%%%qq$qq%%%%",
        "%%%%%%qqqqq%%%%",
        "%%%%%%%%%%o%%%%",
        "%%%%%%%%%%G%%%%",
        "%%%qqqqPqqqP%%%",
        "%%%qqqqqqqqq%%%",
        "%%%%%%%%O%%%%%%",
        "%%%qq%qqqBqq%%%",
        "%%%qBqq%Bqqq%%%",
        "%%%qqqqqqqqq%%%",
        "%%%qqq%qqqqq%%%",
        "%%%ooooooooo%%%",
        "%%%oNoooooXo%%%",
        "%%%ooooooooo%%%",
        "%%%%%G%%%%%%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qqqqqPq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%%%%O%%%%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qBqqqBq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%ooooooo%%%%",
        "%%%%oNoooSo%%%%",
        "%%%%ooooooo%%%%",
        "%%%%%%%%%G%%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qqqPqqq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%qBqqqqq%%%%",
        "%%%%qqqqqqq%%%%",
        "%%%%ooooooo%%%%",
        "%%%%oNoooEo%%%%",
        "%%%%ooooooo%%%%",
        "%%%%%%ooo%%%%%%",
        "%%%%%%%o%%%%%%%",
        "%%%%%%%1%%%%%%%",
    ],
    &[
        ('1', 'o', Warp(CAVE, '7', DOWN)),
        ('B', 'q', Pc(Boulder)),
        ('P', 'q', Pc(Plate)),
        ('O', 'q', Pc(Pit)),
        ('G', 'q', Pc(Gate(0, false))),
        ('N', 'o', Pc(Bell)),
        (
            'E',
            'o',
            Pc(Tablet(
                "Round stones roll on flat flags, never on gravel. Lean on one and walk. Set it on the bronze plate, \
                and the gate will lift.\n\
                Wedged it in a corner? Ring the bell, and the room puts itself back.",
            )),
        ),
        ('S', 'o', Pc(Tablet("A hole is only a floor that nobody has finished."))),
        (
            'X',
            'o',
            Pc(Tablet("Three stones, two plates, one hole. Before you push, look where you will need to stand.")),
        ),
        (
            '$',
            'q',
            Pc(Chest(F_TUMBLE + 3, &[Prize::Item(CRAGHEART, 1), Prize::Charm(CLOVER), Prize::Item(EMBERSEED, 2)])),
        ),
    ],
);

pub const GALLERY_MAP: Map = ruin(
    "Glasslight Gallery",
    F_GALLERY + 2,
    &[
        "%%%%%%%%%%%%%%%",
        "%%%%%^q$q^%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%%%G%%%%%%%",
        "%%qqqqcq*qbqq%%",
        "%%>qq*qqqqqbq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqq~~qqqqq%%",
        "%%qqqqqqqqdq*%%",
        "%%qYqqqqqqqcq%%",
        "%%qqqqqqqqqqq%%",
        "%%qbqqaqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        "%%%%%%%G%%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qqaqqq*qqqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqbqqYqqbqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqqqqq*qcqq%%",
        "%%qqqqqAqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooSo%%",
        "%%ooooooooooo%%",
        "%%%%%%%%G%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qq*qqqqqbqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qqq~~~~qqqq%%",
        "%%>qqqqqqqcqq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooEo%%",
        "%%ooooooooooo%%",
        "%%%%%%ooo%%%%%%",
        "%%%%%%%o%%%%%%%",
        "%%%%%%%1%%%%%%%",
    ],
    &[
        ('1', 'o', Warp(GROTTO, '2', DOWN)),
        ('>', 'q', Pc(Lamp(RIGHT))),
        ('A', 'q', Pc(Lamp(UP))),
        ('*', 'q', Pc(Crystal)),
        ('Y', 'q', Pc(Prism)),
        ('G', 'q', Pc(Gate(0, false))),
        ('N', 'o', Pc(Bell)),
        ('a', 'q', Pc(Mirror(true, true))),
        ('b', 'q', Pc(Mirror(true, false))),
        ('c', 'q', Pc(Mirror(false, true))),
        ('d', 'q', Pc(Mirror(false, false))),
        (
            'E',
            'o',
            Pc(Tablet(
                "Light walks straight until glass tells it otherwise. Turn the mirrors, and wake the crystal.\n\
                The bell puts every mirror back where it began.",
            )),
        ),
        ('S', 'o', Pc(Tablet("Ask a prism left or right, and it says yes."))),
        (
            'X',
            'o',
            Pc(Tablet(
                "One lamp, three crystals, and every mirror has a part. Start at the lamp and follow the light.",
            )),
        ),
        (
            '$',
            'q',
            Pc(Chest(F_GALLERY + 3, &[Prize::Charm(PRISM), Prize::Item(DAYHEART, 1), Prize::Item(BRIGHT, 3)])),
        ),
    ],
);

pub const HALL_MAP: Map = ruin(
    "Lampwrights' Hall",
    F_HALL + 3,
    &[
        "%%%%%%%%%%%%%%%",
        "%%%%%^qqq^%%%%%",
        "%%%%qqqFqqq%%%%",
        "%%%%q$qqqqq%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%%%G%%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qsqqtqyqqzq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        "%%%G%%%%%%%%%%%",
        "%%qqW%qjq%qiq%%",
        "%%qqq%qqqeqqq%%",
        "%%%a%%%c%%%b%%%",
        "%%qqq%hqq%qqj%%",
        "%%qqqdqqqeqqq%%",
        "%%%%%%ooo%%%%%%",
        "%%%oNoooooSo%%%",
        "%%%ooooooooo%%%",
        "%%%%%%%G%%%%%%%",
        "%%%qqqqqqqqq%%%",
        "%%%qmqqkqqlq%%%",
        "%%%qqqqqqqqq%%%",
        "%%%ooooooooo%%%",
        "%%%oNoooooEo%%%",
        "%%%ooooooooo%%%",
        "%%%%%%%G%%%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%Wqqqq%%%%%",
        "%%%%%%%e%%%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%qqqqq%%%%%",
        "%%%%%%%f%%%%%%%",
        "%%ooooooo%qqh%%",
        "%%oNogoRoaqqq%%",
        "%%ooooooo%qqq%%",
        "%%%%ooo%%%%%%%%",
        "%%%%%o%%%%%%%%%",
        "%%%%%1%%%%%%%%%",
    ],
    &[
        ('1', 'o', Warp(VAULT, '2', DOWN)),
        ('G', 'q', Pc(Gate(0, false))),
        ('N', 'o', Pc(Bell)),
        ('W', 'q', Pc(Wheel)),
        ('a', 'q', Pc(Gate(1, false))),
        ('f', 'q', Pc(Gate(1, true))),
        ('e', 'q', Pc(Gate(2, false))),
        ('b', 'q', Pc(Gate(2, true))),
        ('c', 'q', Pc(Gate(3, false))),
        ('d', 'q', Pc(Gate(3, true))),
        ('g', 'o', Pc(Lever(1))),
        ('h', 'q', Pc(Lever(2))),
        ('i', 'q', Pc(Lever(1 | 2))),
        ('j', 'q', Pc(Lever(2 | 4))),
        ('k', 'q', Pc(Bowl(0, Emblem::Sun, "A stone bowl, carved with a rising sun."))),
        ('l', 'q', Pc(Bowl(1, Emblem::Kettle, "A stone bowl, carved with a supper kettle."))),
        ('m', 'q', Pc(Bowl(2, Emblem::Moon, "A stone bowl, carved with a moon."))),
        ('t', 'q', Pc(Bowl(0, Emblem::Wave, "A bowl carved with a wave. The rim says SALT."))),
        ('z', 'q', Pc(Bowl(1, Emblem::Leaf, "A bowl carved with a leaf. The rim says MOSS."))),
        ('s', 'q', Pc(Bowl(2, Emblem::Brick, "A bowl set with red bricks. The rim says KILN."))),
        ('y', 'q', Pc(Bowl(3, Emblem::Candle, "A bowl carved with a candle. The rim says TALLOW."))),
        (
            'R',
            'o',
            Pc(Tablet(
                "A lever flips every gate that wears its mark. Shut ones open, and open ones shut.\n\
                The great wheel frees them all. If you lose your way, ring the bell.",
            )),
        ),
        (
            'E',
            'o',
            Pc(Tablet("One wakes you. One feeds you. One sees you to bed.\nLight us the way a day goes by.")),
        ),
        ('S', 'o', Pc(Tablet("Some levers wear two marks. Mind what you shut behind you."))),
        (
            'X',
            'o',
            Pc(Tablet(
                "Four bowls, for the four great lights of Tarnholm. Wake them in the order we built them.\n\
                Tallow came last. If you've forgotten the rest, the beacons haven't. Read the stones at their feet.",
            )),
        ),
        (
            '$',
            'q',
            Pc(Chest(F_HALL + 4, &[Prize::Charm(LOCKET), Prize::Item(NIGHTHEART, 1), Prize::Item(HONEY, 3)])),
        ),
        ('F', 'q', Pc(Friend(166, 24, F_HALL + 5))),
    ],
);
