//! Who lives in the river country, what they say, and who wants a battle there.
use super::people::{who, DOUTER};
use crate::data::{look, Keeper, Look};
use crate::flags::{jungle::JUNGLE_LIT, river::*};
use crate::story::Line;
use crate::world::maps::{Lines, When, EVENING, F_ALWAYS, MILL, SEDGEWAYS, SLUICES, WATERSTAIR};

pub(super) const TILLERWOMAN: Look = look::wear(look::BUN, [0x8a4a2a, 0x3f7a8a, 0xb07a54, 0x4a3f3a]);
pub(super) const HEARTH_KEEPER: Look = look::wear(look::LONG, [0x3a2a2a, 0xd88a4a, 0x8a5a40, 0x4a3a56]);
pub(super) const PATH_CUTTER_LOOK: Look = look::wear(look::CAP, [0x4a3a2a, 0x5a8a4a, 0xc98f68, 0x3a4a3a]);
pub(super) const MRS_OXBOW: Look = look::wear(look::BUN, [0xc8c4d0, 0x4a7a8a, 0xf0c8a4, 0x3f4a5a]);

// ---------------------------------------------------------------- the Sedgeways
pub(super) const EELER_FENNIMORE: Keeper = who(
    "Eeler Fennimore",
    look::wear(look::CAP, [0x5a4a3a, 0x4a6a4a, 0xd8a47c, 0x3a3f3a]),
    [
        "Stand still! Not you, the eel. You can move about. In fact, since you've frightened it off, you can give me a battle.",
        "I had a bigger team than that. It got away.",
        "The oldest eel in this river wears spectacles. I've never caught him. He's corrected my grammar twice.",
    ],
    (1800, 85),
    &[(290, 46), (145, 46), (150, 47), (279, 46), (288, 47)],
);
pub(super) const KITE_ISKRA: Keeper = who(
    "Kite-flyer Iskra",
    look::wear(look::LONG, [0x2a2a3a, 0xd8604a, 0xc98f68, 0x3a3f56]),
    [
        "The wind's good on the Holm, and it's the only thing that is. I've been here since Tuesday. The town went off without me. Battle?",
        "Down it comes. They always do, in the end. That's what the string is for.",
        "There's a wheel by the gangway, you say? You just TURN it? ...I've been shouting.",
    ],
    (1800, 85),
    &[(184, 46), (285, 47), (164, 46), (289, 46), (280, 48)],
);
pub(super) const THE_OXBOWS: Keeper = who(
    "Mr and Mrs Oxbow",
    look::wear(look::HOOD, [0xd8d4dc, 0x6a7a4a, 0xf0c8a4, 0x4a4a3a]),
    [
        "We used to walk to the Water Stair every Sunday. Then the road went under the river, so now we walk to the end of the road, and look \
        at it.\n\
        We're having a battle about whose idea it was to come today. You take one side, dear, and we'll both take the other.",
        "It was my idea. It was *her* idea. It was a lovely idea.",
        "People ask what we'd do if the road came back. We'd miss the sitting down.",
    ],
    (3000, 88),
    &[(288, 47), (284, 48), (150, 47), (282, 48), (183, 47), (286, 48)],
);
pub(super) const REED_CUTTER: Lines = &[
    (
        F_ALWAYS,
        "I cut reeds for thatch. I know what you're thinking. A town made of boats, and it wants thatch? You try sleeping under a plank in October.",
    ),
    (
        RIVER_LIT,
        "It came round the bend last night with that lamp up, and every reed on this bank had a shadow, and they all bowed. I'm not \
        a fanciful man. They bowed.",
    ),
];
pub(super) const HERMIT: Lines = &[
    (
        F_ALWAYS,
        "I moved to an island to be alone. Then a town started stopping here. Forty-six chimneys! I've written to complain. They delivered the \
        answer in person, with a cake.",
    ),
    (
        RIVER_LIT,
        "It shines right in at my window now, whenever it calls. I've written to complain. ...I left the curtain open, to have something to \
        complain about.",
    ),
];
pub(super) const STONE_SKIPPER: Lines = &[
    (F_ALWAYS, "Seven skips! Then it hit the town. They skipped it BACK."),
    (LOG, "Those grey people went past on their barge, and I waved. One of them waved back! Then she looked at her hand, like it wasn't meant to."),
];

// ---------------------------------------------------------------- the Drowned Mill
pub(super) const DOUTER_GLOAM: Keeper = who(
    "Douter Gloam",
    DOUTER,
    [
        "Good evening. It's always evening down here, that's why I was so pleased to be sent. There was a miller's lamp on the price list. I \
        can't find it. I've been looking for three days, in the dark, on principle.\n\
        I don't suppose that I could borrow yours? No. No, I'd have to put it out first.",
        "Oh. I can see the way up from here. How embarrassing.",
        "We used to get letters, you know. \"Well done\", in that lovely dark ink. It's only ever numbers now.",
    ],
    (1900, 88),
    &[(290, 47), (282, 47), (196, 47), (287, 48), (234, 49)],
);

// ---------------------------------------------------------------- the Water Stair
pub(super) const LOCK_HAND_WEIR: Keeper = who(
    "Lock-hand Weir",
    look::wear(look::SHORT, [0x9a5a3a, 0x4f7a9a, 0xe8b890, 0x3f4a56]),
    [
        "Three locks, eighteen gates, and every one of them has to be leaned on. I haven't got a hobby. I've got shoulders. Come on, then!",
        "I should have leaned the other way.",
        "Hester used to work these gates every hour. Then the road flooded and nobody minded, so she just... stopped. You can't tell her anything. \
        Well. I can't.",
    ],
    (2000, 88),
    &[(240, 46), (286, 47), (242, 46), (283, 47), (282, 48)],
);
pub(super) const BARGE_BOY_TADGE: Keeper = who(
    "Barge-boy Tadge",
    look::wear(look::CAP, [0xd8a050, 0x9a4a5a, 0xf0c49c, 0x3a3f56]),
    [
        "I'm not lost, I'm early. The town'll be back. It's always back. Want a battle while you're early as well?",
        "Now I'm late AND I've lost.",
        "I fell asleep on the bank once, and when I woke up my house had gone to the seaside. Mum left a note on a duck.",
    ],
    (1900, 87),
    &[(180, 47), (290, 47), (280, 48), (289, 48), (281, 47)],
);
pub(super) const DOUTER_DREGS: Keeper = who(
    "Douter Dregs",
    DOUTER,
    [
        "Good evening. We'd so like to thank you for opening the lock. Some of our people have been waiting on that coast to be fetched \
        for eleven years, and nobody liked to mention it.\n\
        I'm to stop anybody who comes up here with a lantern. It's awfully awkward. After you've been so kind.",
        "There. I did try. You'll say that I tried?",
        "Can I tell you something? I've put out four hundred lamps, and I've never seen the big one that they're for. I asked once. They gave me \
        a nicer hat.",
    ],
    (2000, 88),
    &[(196, 47), (285, 48), (193, 47), (275, 48), (189, 49)],
);
pub(super) const WASHERWOMAN: Lines = &[
    (
        F_ALWAYS,
        "Miss Locke's in, up those steps. She's glad they sold it, and she'll tell you so before you've asked. That's what I noticed. Before you've \
        *asked*.",
    ),
    (RIVER_LIT, "She was out here at dawn, working the top lock, with her sleeves up. Singing! I can't say it was good."),
];
pub(super) const DUCK_COUNTER: Lines = &[
    (F_ALWAYS, "Two hundred and four ducks. When the town comes in it's two hundred and five, and I can't work out which one's theirs."),
    (RIVER_LIT, "They all sleep under the mast now, all round the light. Two hundred and five. I've given that one a name. It's Lucky."),
];
pub(super) const STUCK_BOATMAN: Lines = &[
    (
        F_ALWAYS,
        "You see that road north? Neither do I. It was there in spring. Something put out a leaf, and the next day I couldn't find the milestone.",
    ),
    (RIVER_LIT, "The road's back! They came out through the leaves at breakfast, all over sawdust, and asked me the way to the river. I was IN it. I shan't be needing the bigger boat."),
];
pub(super) const PATH_CUTTER: Lines = &[
    (
        F_ALWAYS,
        "Sorry, my friend, that's the jungle. It got out. It does that, if nobody trims it, and nobody's trimmed it for eleven years, because \
        nobody could see it.\n\
        There's a whole crew cutting from the other end, my sister with them, and they'll come out just about here. It won't be today. You're not \
        missing it, I promise. The minute there's a gap I'll shout for you.",
    ),
    (
        RIVER_LIT,
        "There! It's through! I was sitting just here, and a hand came out of the leaves and shook mine. My sister! They'd seen a light go by, far off, low down, \
        over the tops of the trees, and they cut twice as much that day.\n\
        Straight on, past the big root. Keep to the red road. She'll tell you the rest, she's never been able to help it.",
    ),
];

// ---------------------------------------------------------------- the Good Evening
pub(super) const WANE_AND_DWINDLE: Keeper = who(
    "Douters Wane and Dwindle",
    DOUTER,
    [
        "Good evening! Good evening. Welcome aboard the Good Evening. We do hope that you'll wipe your feet and leave.\n\
        That's our log, on the desk. It's private. Everything in it is perfectly true, and we should hate for anybody to read it. Would \
        you mind very much being stopped?",
        "Oh. We've been stopped instead. Oh dear.",
        "We write down everything. It's a rule. Nobody ever told us not to read it back, and now that I have, I wish that somebody had.",
    ],
    (3800, 92),
    &[(286, 50), (282, 49), (287, 49), (285, 50), (196, 50), (290, 50)],
);

// ---------------------------------------------------------------- the Sluice House
pub(super) const SLUICE_HAND_BRISA: Keeper = who(
    "Sluice-hand Brisa",
    look::wear(look::SHORT, [0x3a2a3a, 0x5a9a8a, 0xb07a54, 0x3a4a56]),
    [
        "Boots off! Now battle! That's the order it goes in here. I've been apprentice for two years, and I've mostly learned about boots.",
        "Boots back on, then. Up you go.",
        "There's a crate upstairs that I'm not allowed to dust. She does it herself, on Sundays. I'm allowed to dust *everything*. I'm asked to.",
    ],
    (2100, 89),
    &[(280, 48), (201, 48), (284, 49), (246, 48), (288, 49)],
);
/// Three of them are quick and three are slow, to be right for the water half of the time.
pub(super) const WARDEN_LOCKE: Keeper = who(
    "Hester Locke",
    look::wear(look::BUN, [0xb8b4c0, 0x2f6a7a, 0xe0b090, 0x3a3f4a]),
    [
        "So. You've read it. \"She says it's no trouble to keep.\"\n\
        I'll tell you what I tell everybody, and then I'll tell you the rest. Every boat on this river used to sleep where the light was, because \
        it was dark everywhere else. The whole town tied to one post! We sold it, and that same night they cast off. They've been everywhere. \
        They've been *happy*. I did that, and I'd do it again.\n\
        And the rest is behind me, in a crate. They paid, and they never came. I could have told somebody, any day for eleven years.\n\
        I'm not giving it up because I'm sorry. You'll have to get it past me. My lock, my water. It goes up, and it goes down.",
        "All right! All right. Open the gates.",
        "It was never the light that tied us down. It was the post. Eleven years, and it took a child to say it.",
    ],
    (5200, 86),
    &[(289, 50), (280, 50), (288, 50), (286, 51), (285, 50), (284, 52)],
);
pub(super) const WHEEL_OILER: Lines = &[
    (
        F_ALWAYS,
        "I oil the wheels. There are four floors of them, and they all undo each other. If you ask me it wasn't built to keep the water in. It \
        was built to give people time to change their minds.",
    ),
    (RIVER_LIT, "She came down the stairs with one end of that crate, and she was *smiling*. I dropped my oil. Mind the third step."),
];

// ---------------------------------------------------------------- Little Raftering, out of doors
pub(super) const BESS: Lines = &[
    (
        F_ALWAYS,
        "Bess Quant: Bess Quant, at the tiller. She's sixty-one boats and a duck house, and she steers like a wardrobe. There's only water enough for one \
        reach at a time, so wherever the water is, that's where we live.",
    ),
    (
        RIVER_LIT,
        "Bess Quant: I steer by our own light now. It's a funny feeling. You look up to see where you are, and it's *you*.",
    ),
];
pub(super) const MARKET_WOMAN: Lines = &[
    (
        F_ALWAYS,
        "Fresh reeds, fresh eels, fresh gossip! It was fresh when we left, anyway. That was two moorings ago.",
    ),
    (
        RIVER_LIT,
        "I can sell until midnight now! I don't, but I *could*. I tell everyone so until midnight.",
    ),
];
pub(super) const RAFT_CHILD: Lines = &[
    (F_ALWAYS, "Our school's on that raft. When it drifts off, there's no school. I never touch the rope. I only look at it."),
    (LOG, "We're playing Douters. One of you says good evening, ever so politely, and everybody else has to give you their biscuit."),
    (RIVER_LIT, "I can read under my blanket now without anything! Mum says that's not what it's for. It's EXACTLY what it's for."),
];
pub(super) const OLD_BOATMAN: Lines = &[
    (
        F_ALWAYS,
        "My father was born, married and buried within sight of the River Light, and never went round that bend. I've been round it four \
        thousand times. Don't you go feeling sorry for us in the dark.",
    ),
    (
        RIVER_LIT,
        "I voted no. I'll not be tied up again. ...Well, and we aren't, are we? I went to bed at the Holm, and it was still shining when I \
        woke up at the Stair. I suppose it's just a lamp that lives with us.",
    ),
];
pub(super) const PLANK_LAYER: Lines = &[
    (F_ALWAYS, "Every time somebody marries, we tie on another raft. It's been a good year. We've started to go round corners in two goes."),
    (RIVER_LIT, "I found a hammer that I dropped nine years ago. It was in the loaf bin. I've questions for my wife."),
];
pub(super) const LETTER_CARRIER: Lines = &[
    (F_ALWAYS, "I deliver the post. The addresses stay the same, and it's the place that moves. Number six, Little Raftering, wherever that may be."),
    (
        RIVER_LIT,
        "Miss Locke gave me eleven little bags, to go upriver to the Nightwright. No street, no town. \"They'll know,\" she says. I've never had \
        a letter that I was a bit afraid of.",
    ),
];
pub(super) const HOME_AT_LAST: Lines = &[
    (
        F_ALWAYS,
        "Eleven years at that lock! I got home, and home had moved. It took me a day to catch it up. They'd kept my chair. They'd kept my \
        *dinner*. I'm not going to eat that.",
    ),
    (RIVER_LIT, "I said there'd be a light on when I got home. I've been saying it for eleven years. It's a bit late, but I'm counting it."),
];
pub(super) const RAFT_GARDENER: Lines = &[
    (F_ALWAYS, "It's a floating garden. The carrots come out in the river, and you have to be quick. The fish have got quite healthy."),
    (RIVER_LIT, "My beans always climb towards the bank, wherever we are. Since last night they've been climbing the mast. I've told them about the hook."),
];
pub(super) const MILLER: Lines = &[
    (
        F_ALWAYS,
        "I was the miller, down in the Sedgeways, until the mill filled up. You can still get in. There's something with spectacles living in the \
        wheel pit. We've agreed that it's his now.",
    ),
    (GLOAM, "One of the grey ones was looking for my lamp? I dropped it in the mill pond the day before they came to ask. Nobody's lamp now. Ha!"),
];
pub(super) const LAMP_CHILD: Lines = &[
    (F_ALWAYS, "I've got a jam jar, and I'm saving it in case somebody gives me a light. It's got a lid, so it won't get out. ...Do they mind lids?"),
    (
        RIVER_LIT,
        "That was me who said it! \"Put it on us!\" Everyone clapped. I was only thinking that I'd be able to see it from bed. And I took the \
        lid off my jar.",
    ),
    (
        JUNGLE_LIT,
        "My jar's gone up into the JUNGLE! I lit it off the big one, and I held it over the side, and a man with leaves in his hat took it. It got all the \
        way. I've started on another jar. You never know.",
    ),
];
pub(super) const GLAD_OF_IT: Lines = &[
    (
        F_ALWAYS,
        "Sorry? Goodness, no. Selling that light's the best thing we ever did. We've got the river! You're from away, so I'll say it kindly: not \
        everyone in the dark is waiting to be rescued.",
    ),
    (
        RIVER_LIT,
        "I still say that we were right to sell it. And I like having it back. You can think two things. There's room.",
    ),
];
pub(super) const NOT_SO_GLAD: Lines = &[
    (
        F_ALWAYS,
        "They all say they're glad. So do I. Only, my sister lived on the bank, and with no light at the post she never knew where to find us any more. \
        I leave a lantern out when we pass her house. It isn't lit. It's just so she'd know.",
    ),
    (
        RIVER_LIT,
        "We came past the old house last night with the light up. Somebody was standing at the gate, waving a tablecloth. Eighty-one, and she \
        nearly fell in.",
    ),
];
pub(super) const NET_MENDER: Lines = &[
    (F_ALWAYS, "Want the road? Ask Bess, or turn a wheel ashore. She'll grumble at either. It's the water that decides, and it always says yes."),
    (RIVER_LIT, "I've been mending this net by feel for years. I had a look at it this morning. I'm starting again."),
];

// ---------------------------------------------------------------- Little Raftering, indoors
pub(super) const SEASICK_GUEST: Lines = &[
    (F_ALWAYS, "I only came in for a bowl of soup. That was at the Holm. I don't know where I am now, and I'm afraid to ask."),
    (RIVER_LIT, "I looked out, and there was a light in the window, and it was *moving with us*. It helps, you know. It gives you something to look at."),
];
pub(super) const SOUP_JUDGE: Lines =
    &[(F_ALWAYS, "It's eel. It's very good. If anybody in spectacles asks, it's leek.")];
pub(super) const RIVER_WRITER: Lines = &[
    (
        F_ALWAYS,
        "I'm writing a history of the town. The trouble is the first line. \"Little Raftering lies...\" And then I have to go out and look.",
    ),
    (
        LOG,
        "Three hundred and forty lights in one year, and none taken back? I've done some sums for my history. If somebody lit all of those \
        in one place, we'd see it from here, wouldn't we? We'd see it from the MOON.",
    ),
];
pub(super) const SPOON_WOMAN: Lines = &[
    (
        F_ALWAYS,
        "They paid us in coin, and I put every bit of mine into spoons. You always know where you are with a spoon.",
    ),
    (
        RIVER_LIT,
        "They *shine*! All of them! I'd only ever counted them. I didn't know I had the good ones.",
    ),
];
pub(super) const SPOON_HUSBAND: Lines = &[(F_ALWAYS, "We have two hundred and six spoons. We have one pan.")];
pub(super) const LAMP_BOATMAN: Lines = &[
    (
        F_ALWAYS,
        "I used to row round and trim it. The River Light. It stood on a post by the Sluice House, and I cried like a baby when it was sold. I \
        never saw it go, though. That's a funny thing. You'd think I'd have seen the boat.",
    ),
    (
        RIVER_LIT,
        "It was there all the time! Up HER stairs! I went to shout at her. She'd kept it so clean. There wasn't a mark on it. I said \"You've \
        used the wrong polish\", and then we both had to sit down.",
    ),
];
pub(super) const BOATMANS_GIRL: Lines = &[
    (F_ALWAYS, "Dad's teaching me to trim a lamp. We use a turnip."),
    (RIVER_LIT, "I'm the lamp girl! It's official! It's a lot brighter than the turnip."),
];
pub(super) const DOCTOR: Lines = &[
    (F_ALWAYS, "Doctor Splint. It's mostly splinters. I do them by candle stub, and I say \"this won't hurt\" very quietly, because I can't see."),
    (RIVER_LIT, "I can see what I'm doing. So can the patients. I'm not sure that it's an improvement for everybody."),
];
pub(super) const PATIENT: Lines = &[(F_ALWAYS, "It's a splinter. It's always a splinter. We live on *planks*.")];

/// Signs, and people who have already battled, once the river has its light back.
pub(super) const RIVER_LIT_UP: &[Line] = &[
    lit(SEDGEWAYS, 'A', "He came up last night to look at the light, spectacles and all. We nodded to each other. I put the line away."),
    lit(SEDGEWAYS, 'B', "I flew the kite at midnight! You can, now, when the town's in. You should have seen its *shadow*."),
    lit(SEDGEWAYS, 'O', "We sat at the end of the road and watched it go by, all lit up, with the river underneath. She held my hand. It was my idea."),
    lit(MILL, 'A', "I've had a letter. It says \"Never mind the miller's lamp. Has anybody found the green one?\" We've none of us ever seen a green one."),
    lit(WATERSTAIR, 'A', "She's back on the gates! We did all eighteen before breakfast. I ache all over. Isn't it grand?"),
    lit(WATERSTAIR, 'C', "We shan't be buying that one back. I looked at it for quite a long time, and then I had to go and be alone with my hat."),
    lit(WATERSTAIR, 'F', "I can find my house at night now. I look up, and it's the bright one. It's still not where I left it."),
    lit(EVENING, 'P', "We've written it down. \"One light: taken back.\" It's the first time that column's ever been used. The ink looked surprised."),
    lit(SLUICES, 'Q', "So THAT's what was in the crate. And I'm allowed to polish it, every Sunday! With my boots on, even, because it's outside."),
];

const fn lit(map: usize, mark: char, text: &'static str) -> Line {
    Line { map, mark, when: When::after(&[RIVER_LIT]), text }
}
