//! Who lives in Lanternquay, what they say, and who wants a battle.
use crate::data::{look, Keeper, Look};
use crate::flags::quay::QUAY_LIT;
use crate::world::maps::{Lines, F_ALWAYS};

pub const HARBOUR_MASTER: Look = look::wear(look::LONG, [0xd8d4e0, 0x2f4a7a, 0xa87048, 0x22304f]);
const GILL: Look = look::wear(look::HOOD, [0xc09048, 0x6f5a3a, 0xe8b890, 0x3f3448]);

const fn who(
    name: &'static str,
    look: Look,
    [intro, beaten, after]: [&'static str; 3],
    (pay, skill): (i32, u32),
    team: &'static [(u16, u8)],
) -> Keeper {
    Keeper { name, look, intro, beaten, after, pay, skill, team, beacon: None }
}

pub const GILL_TANSY: Keeper = who(
    "Gill Tansy",
    GILL,
    [
        "Bottled light! Genuine Harbour Reserve! Reads by night, keeps by day... You're not buying, are you? You're looking. I don't \
        care for looking.",
        "No refunds!",
        "All right, all right. I only do the corks. It's Quart Marrable you want, and you'll never get up there without a key.",
    ],
    (700, 60),
    &[(190, 24), (204, 24), (235, 22)],
);
pub const DECKHAND_JORY: Keeper = who(
    "Deckhand Jory",
    look::SAILOR,
    [
        "No light, no ships. No ships, no work. I've been polishing the same bollard since Tuesday. Battle me, for pity's sake!",
        "That was the best bit of my week.",
        "If the light comes back I'll be off to sea, and I'll miss this bollard.",
    ],
    (680, 58),
    &[(152, 24), (143, 25)],
);
pub const PLAYER_QUEEN: Keeper = who(
    "Player Queen Isolda",
    look::wear(look::LONG, [0x8a2f4a, 0xc89a3a, 0xf0c49c, 0x4a2448]),
    [
        "At last, the villain enters! You're late. Never mind. We've no light for the third act, so let us do the battle by \
        lantern, and make it a good one.",
        "I die! I die! ...Was that too much? It was a little too much.",
        "Same time tomorrow? You were very convincing.",
    ],
    (820, 64),
    &[(235, 25), (224, 25), (234, 26)],
);
pub const GILL_BIBB: Keeper = who(
    "Gill Bibb",
    GILL,
    [
        "How did you get past the door? You can't be up here! There's a list, and you're not on it. I wrote the list.",
        "I'll put you on the list.",
        "Mind the third step. It's where we keep the third step.",
    ],
    (640, 58),
    &[(239, 25), (241, 25), (228, 25)],
);
pub const GILL_CORK: Keeper = who(
    "Gill Cork",
    GILL,
    [
        "Do you know how hard it is to get a lighthouse into a bottle? You have to be very patient, and it burns your thumbs.",
        "Ow. My other thumb.",
        "To tell you the truth, I liked it better when it was all in one piece.",
    ],
    (640, 60),
    &[(177, 25), (195, 26), (180, 25)],
);
pub const QUART_MARRABLE: Keeper = who(
    "Quart Marrable",
    look::wear(look::LONG, [0x3a2a30, 0xa8843a, 0xe0b090, 0x2a2030]),
    [
        "A Pint carries. A Peck keeps store. I looked at that basket on my head one morning and thought, there is money in this. So \
        I took off the basket.\n\
        The Bushel saves light. I sell it. There's a whole world out past that harbour that's never seen a lighthouse, and it pays \
        in advance. You're standing in my stock.",
        "Then who's going to pay for the straw?",
        "Ada always said I'd boil the sea if I could sell the salt. Go on up. Pell never liked me anyway.",
    ],
    (1800, 74),
    &[(229, 26), (204, 26), (246, 27)],
);
pub const WARDEN_PELL: Keeper = who(
    "Warden Pell",
    look::wear(look::HOOD, [0xe8ecf4, 0x3f8f98, 0x8a5a40, 0x2f3f5f]),
    [
        "Marrable's gone? Then the paper's gone with them, and I'm Warden of something again.\n\
        But a light that size won't come back for the asking. It has to be shown that somebody means it. Lanterns up. Show it!",
        "There! Did you feel that? It's looking at you.",
        "I signed a thing because I was tired, and nobody had climbed the stairs to ask how I was. You climbed the stairs. Thank you.",
    ],
    (2600, 78),
    &[(259, 27), (261, 28), (245, 27)],
);

pub const SHOPPER: Lines = &[
    (F_ALWAYS, "This market used to be open all night. Now everyone buys their cabbages by touch."),
    (QUAY_LIT, "Look at it! You can see the prices from across the canal. I'm not sure that's better."),
];
pub const GRANDPARENT: Lines = &[
    (F_ALWAYS, "Two hundred lanterns over this square, once. They all took their light from the big one. When it sulks, they sulk."),
    (QUAY_LIT, "I've counted them. Two hundred and one. Somebody's put up a new one, and I believe it's for you."),
];
pub const GARDENER: Lines = &[
    (F_ALWAYS, "Night-flowering stock, this is. It's been waiting for a cue."),
    (QUAY_LIT, "It opened! All of it, all at once! I've never been so sneezed at."),
];
pub const LOVER_OF_PLAYS: Lines = &[
    (
        F_ALWAYS,
        "The Moth and Flame is the oldest playhouse in the world. They only know one play, but they do know it.",
    ),
    (QUAY_LIT, "I've seen it forty times. In the end the moth marries the lamp. I always cry."),
];
pub const LAMP_FITTER: Lines = &[
    (
        F_ALWAYS,
        "I've changed every wick from here to the shipyard, and it isn't the wicks. It's coming from up there.",
    ),
    (QUAY_LIT, "It was never the wicks! I told them! I'm going to have that put on a sign."),
];
pub const ANGLER: Lines = &[
    (F_ALWAYS, "The fish come to look at the light. No light, no fish. I've been talking to the bait."),
    (QUAY_LIT, "They're back, and they've brought their relations."),
];
pub const LOOKOUT: Lines = &[
    (
        F_ALWAYS,
        "On a clear night, with the light behind you, you can see another shore from here. A long, dark one, with mountains. It's \
        been a while since we had a clear night.",
    ),
    (QUAY_LIT, "There! See it? Mountains. As big as Tarnholm, and not one lamp on it. Somebody ought to go and look."),
];
pub const PORTER: Lines = &[
    (
        F_ALWAYS,
        "Crates of straw going up to the lighthouse, crates of something heavy coming down. I only carry them.",
    ),
    (
        QUAY_LIT,
        "I carried all of those bottles down. Now I'm carrying them all to the bin. It's steady work.",
    ),
];
pub const BRIDGE_KEEPER: Lines = &[
    (F_ALWAYS, "Mind the edge. We lose one or two to the canal every night, now that nobody can see it."),
    (QUAY_LIT, "Nobody's fallen in all day! I've put my long pole away. I'll miss it a bit."),
];
pub const CHILD: Lines = &[
    (
        F_ALWAYS,
        "I can hold my breath for as long as the light takes to come round. It takes ages now. I went purple.",
    ),
    (QUAY_LIT, "Flash... flash... flash! It's too easy now!"),
];
pub const NEIGHBOUR: Lines = &[
    (F_ALWAYS, "The beam used to go through my bedroom every nine seconds. I complained about it for years. I haven't slept since it stopped."),
    (QUAY_LIT, "Every nine seconds. Straight in the eyes. Oh, it's lovely."),
];
pub const TRAVELLER: Lines = &[
    (
        F_ALWAYS,
        "I've come from Kilnrow to see the biggest light in the world. I think I may have been standing on it.",
    ),
    (QUAY_LIT, "THAT'S what they meant by big."),
];
pub const COOK: Lines = &[(
    F_ALWAYS,
    "Chowder's on. It's always on. There's a bit at the bottom that's older than the building, and we don't stir it.",
)];
pub const OLD_KEEPER: Lines = &[
    (F_ALWAYS, "Pell's a good Warden. Too good to shout for help. That's the trouble with the top of a tower. Nobody hears you being tired."),
    (QUAY_LIT, "I go up on Thursdays now, with a flask. It's a lot of stairs. It's a nice view."),
];
pub const MOTH: Lines = &[
    (F_ALWAYS, "I'm the Moth. I've been the Moth for thirty years. My wings are older than you are."),
    (QUAY_LIT, "We had a full house! One of them clapped so hard that his hat came off."),
];
pub const FLAME: Lines = &[
    (F_ALWAYS, "I play the Flame, and I'm meant to be lit from the lighthouse window. At the moment I'm playing a smell of smoke."),
    (QUAY_LIT, "The beam came through that window right on my line. I've waited my whole life to be lit like that."),
];
pub const CRITIC: Lines = &[
    (F_ALWAYS, "I could see nothing whatever, and it was still too long."),
    (QUAY_LIT, "A triumph. A little too long."),
];
pub const USHER: Lines = &[(F_ALWAYS, "Sit anywhere. Not there. That's the ghost's.")];
pub const SHIPWRIGHT: Lines = &[
    (
        F_ALWAYS,
        "She's the biggest ship we've ever built. The Second Candle. She'll go right across, to the land on the far side. If there's \
        ever a light to steer home by.",
    ),
    (QUAY_LIT, "We've a light to steer home by! Now all she needs is a mast, a rudder, and somebody brave. We're working on the mast."),
];
pub const SAILMAKER: Lines = &[(
    F_ALWAYS,
    "Forty yards of canvas, and I've sewn my sleeve to it again. If she sails before I get loose, tell my family.",
)];
pub const APPRENTICE: Lines = &[(F_ALWAYS, "I'm allowed to do the knots. Not the important ones.")];
pub const BOTTLE_BUYER: Lines = &[
    (
        F_ALWAYS,
        "I bought a bottle to read by. It goes on, and off, and on. I'm on page nine. It's been a month.",
    ),
    (QUAY_LIT, "Mine flew out of the window, cork and all. I got up and waved. It seemed only polite."),
];
pub const MAP_MAKER: Lines = &[
    (
        F_ALWAYS,
        "This is my map of the world. Tarnholm is here, and we're here. And all this, on the right, is where I ran out of world and \
        drew a whale.",
    ),
    (QUAY_LIT, "The lookout says there's a coast behind my whale. A whole country! I'll need a bigger table."),
];
pub const LODGER: Lines = &[(
    F_ALWAYS,
    "There used to be a wall here. I moved a bookcase, and found somebody else's kitchen. We share the rent now.",
)];
pub const LANTERN_PAINTER: Lines = &[
    (F_ALWAYS, "I paint a moth on every one, for luck. Lately I've been painting them by guesswork. Some of them have come out as cows."),
    (QUAY_LIT, "I can see my own brush again! ...Oh dear. They're ALL cows."),
];
pub const PAINTERS_CHILD: Lines = &[(
    F_ALWAYS,
    "I like the cows. Take some lanterns, there's a sack of them in the corner. They're the ones with udders.",
)];
pub const RETIRED_SAILOR: Lines = &[
    (
        F_ALWAYS,
        "I went across once, when I was young. Out past the light, eleven days, and there it was: a whole land with every lamp out. \
        We didn't stay. I've always been sorry that we didn't stay.",
    ),
    (QUAY_LIT, "If that ship goes, I'm going with her. They can roll me aboard in a barrel. I've asked."),
];
pub const SAILORS_FRIEND: Lines = &[(
    F_ALWAYS,
    "Same story every night. It used to be nine days. But the lamps are always out, that bit never changes.",
)];
