//! Who lives in the great desert, what they say, and who wants a battle there. The people of Nooning have a file of their own.
use super::people::{who, DOUTER};
use crate::data::{look, Keeper, Look};
use crate::flags::desert::*;
use crate::story::Line;
use crate::world::maps::{Lines, When, EVERNOON, F_ALWAYS, HALFWAY, REDSTAIRS, RIVERBED, SANDS, WELLHOUSE};

pub(super) const MABEL: Look = look::wear(look::BUN, [0x8a4a3a, 0x3f5a8a, 0xb07a54, 0x3a3444]);
pub(super) const CAMEL_MINDER_LOOK: Look = look::wear(look::HOOD, [0x4a3a36, 0x5f8fb0, 0x8a5a40, 0x6a5040]);
const SUN_HAT: Look = look::wear(look::CAP, [0xe8d8a8, 0xc8604a, 0xc98f68, 0x6a5040]);
pub(super) const WATER_SELLER_LOOK: Look = look::wear(look::HOOD, [0xf0e4c8, 0x4aa8a0, 0x9a6a4a, 0x6a5040]);
pub(super) const DROWSE: Look = DOUTER;
pub(super) const NUTT: Look = look::wear(look::HARD, [0x4a3a2a, 0x6a7ab0, 0xe8b890, 0x3a4a56]);

// ---------------------------------------------------------------- the Long Sands
pub(super) const DUNE_NAMER: Keeper = who(
    "Dune-namer Dunstan",
    SUN_HAT,
    [
        "That one's Margaret. That one's Big Margaret. I give them all a name, and in the morning they've moved, and I have to be introduced all over \
        again. It makes a man want a battle.",
        "Flat as Tuesday. Tuesday's a dune.",
        "One of them went off south last spring, right over the hill, and sat down in somebody's road. I got a very cross postcard. That was Gerald.",
    ],
    (2300, 89),
    &[(303, 52), (293, 52), (311, 52), (290, 52), (308, 53)],
);
pub(super) const MIRAGE_PAINTER: Keeper = who(
    "Mirage-painter Keturah",
    look::wear(look::LONG, [0x2a2230, 0x5ab0c0, 0x7a5038, 0x5a4a6a]),
    [
        "Hold still. No, I see, you're real. That's a nuisance, I've done your hat already. I only paint what isn't there. Shall we battle until you \
        go away?",
        "Oh, you're ever so real.",
        "I've done eleven lakes, two palaces, and a man selling ices. I walked four miles to him. I don't like to talk about it.",
    ],
    (2300, 89),
    &[(315, 52), (309, 52), (300, 52), (307, 52), (285, 53)],
);
pub(super) const WATER_SELLER: Lines = &[
    (
        F_ALWAYS,
        "Water! Lovely wet water! I'm only here while it's hot. After dark nobody wants any, and it goes hard in the bucket.\n\
        If you're going on foot, there are awnings along the road. Anybody may lie down in one until the evening, or until the morning. It's the \
        only law we've got.",
    ),
    (
        WELL_LIT,
        "It's all from Nooning, this. You'll have heard. They've a light up there now, and *more people* on the road, and the water's still coming. I've \
        had to buy a second hat.",
    ),
    (SANDS_LIT, "I could sell all night long, with those lit. I don't think that I shall. I've a chair, and I like to look at them."),
];
pub(super) const STAR_COUNTER: Lines = &[
    (
        F_ALWAYS,
        "Ssh. Two thousand and six. You only get me at night, I'm no use in the daytime. Two thousand and seven.\n\
        If you came round by the road, you could have gone straight over the Griddle, you know. It's black stone. By day it'd fry you. By now you \
        could sit on it.",
    ),
    (
        SANDS_LIT,
        "There are nineteen new ones, and they're all in a row, and very low down. ...I know that they're lamps. Let me have it.",
    ),
];
pub(super) const DIGGER_OUT: Lines = &[
    (
        F_ALWAYS,
        "They took the lamps down, and then the sand came up. That's the tops of the old posts, there. The brass ones are newer. They haven't a lamp on \
        them, but there's a number on each, and a bell inside that goes *ting* if you walk into it. So you find your way by bumping.\n\
        Nobody's been lost in eleven years. We've all got sore elbows.",
    ),
    (
        SANDS_LIT,
        "I dug, and they pulled, and up they came, like carrots! And the brass ones went down, all on their own. I put my ear to the sand, and I heard \
        them go. Ting. Ting. Ting. I said thank you. It seemed only right.",
    ),
];

// ---------------------------------------------------------------- the Dry Reach
pub(super) const SHELL_SEEKER: Keeper = who(
    "Shell-seeker Pell",
    look::wear(look::SHORT, [0x8a4a2a, 0xe0b0a0, 0xe8b890, 0x4a5a6a]),
    [
        "This is the best beach in Solmark! There's so much of it. There's only the one thing missing, and it means that my towel stays dry. You \
        look as if you'd float. Let's see.",
        "I'm all washed up. I've waited years to say that here.",
        "I found an oyster. It opened up, had a look, and shut again. I know just how it feels.",
    ],
    (2400, 89),
    &[(312, 53), (267, 53), (309, 53), (289, 53), (308, 54)],
);
pub(super) const DOUTER_EBB: Keeper = who(
    "Douter Ebb",
    DOUTER,
    [
        "Good evening. I'm so glad that somebody's come. I'm to sit here and see to it that the river stays quiet. It went before I got here. It's been \
        *extremely* quiet.\n\
        We didn't take it, you know. Everybody thinks so. Do please battle me, I've had nothing to write down since March.",
        "Lost to: one person, with a lantern. There. That's a whole line.",
        "It only went under. If you put your ear to the clay, you can hear it. I'm not supposed to tell anyone. I'm not supposed to put my ear to things.",
    ],
    (2400, 90),
    &[(313, 53), (316, 53), (298, 53), (315, 53), (282, 54)],
);
pub(super) const FERRYMAN: Lines = &[
    (
        F_ALWAYS,
        "Next sailing, any time now. My mother had this ferry, and her mother did. The river's only a bit late.\n\
        You *could* walk across. People do. I look the other way, so as not to embarrass them.",
    ),
    (
        CISTERN,
        "Under there? All of it? Going by in the dark, all this time, right under my boat? ...Well. Then I've not been out of work. I've just been \
        upstairs.",
    ),
    (SANDS_LIT, "I've hung a lamp on the bow. There's no need for it. But a ferry with a lamp on is *running*, isn't it? Anyone can see that."),
];
pub(super) const ROOF_CHILD: Lines = &[
    (
        F_ALWAYS,
        "That's a ROOF. We thought that it was a rock, and then my brother fell in the chimney. There's a whole town down there! It's all doors, and some of \
        them only open when it's dark, and nobody's EVER put a light out in it. My aunt Phyllida's written a book about it. She's stuck in chapter one.",
    ),
    (
        CISTERN,
        "Did you see the beds? There are only THREE. In a whole city! Who gets the beds?",
    ),
];
pub(super) const DEW_GATHERER: Lines = &[
    (
        F_ALWAYS,
        "There's a whole river in the air, if you're up late enough. I hang the sheets out dry, and I wring them out wet. It's two cups a night. My \
        husband says there's a well in Nooning. I say, where's the *sport* in that?",
    ),
    (SANDS_LIT, "I can see the drops coming now. They're all little lamps, for about a minute. I've been wringing the sheets out very slowly."),
];

// ---------------------------------------------------------------- Evernoon
pub(super) const DIGGER_PHYLLIDA: Keeper = who(
    "Digger Phyllida",
    look::wear(look::HARD, [0xd8d4dc, 0xb0844a, 0xf0c8a4, 0x4a4a3a]),
    [
        "Mind the dust, that's evidence. I've been down here for eleven weeks, and I still can't tell you why there are no curtains. No curtains, no \
        shutters, no candles, and only three *beds*, for a whole city. Battle me, it helps me to think.",
        "Oh! What if they... no. No, it's gone.",
        "Chapter one. \"In this city it was never night.\" It's a wonderful first line. I've no idea what it means.",
    ],
    (2500, 90),
    &[(304, 53), (285, 53), (307, 54), (313, 53), (310, 54)],
);
pub(super) const LULL_AND_DROWSE: Keeper = who(
    "Douters Lull and Drowse",
    DOUTER,
    [
        "Good evening. ...Is it? We were sent down to put that out. The little lamp, on the step. It's the last one in the whole of the desert, and it \
        isn't in anybody's book.\n\
        We thought that we'd just sit down by it for a minute first. That was in the spring.\n\
        We can't let you by. If you touch it, we shall have to write that we were *here*.",
        "Oh dear. Now we're wide awake. It's horrid.",
        "It was left on for somebody who was late. It says so on the wall. And nobody ever came, and it's still on. You can't put out a thing like that. You'd \
        feel that they'd be along at any minute.",
    ],
    (4200, 91),
    &[(305, 54), (313, 54), (316, 54), (275, 54), (306, 55), (298, 55)],
);

// ---------------------------------------------------------------- the Red Stairs
pub(super) const ECHO_TESTER: Keeper = who(
    "Echo-tester Colm",
    look::wear(look::CAP, [0x6a3a2a, 0x7a9a5a, 0xf0c49c, 0x4a3f56]),
    [
        "HELLO! ...Wait for it. ...*Hello.* Four seconds. It was three on Monday. I don't know where it's been, but it came back out of breath. A \
        battle ought to make a good one.",
        "OW! ...*Ow.*",
        "I shouted \"who's there?\" once. It said \"who's asking?\". I've brought a friend with me ever since.",
    ],
    (2500, 90),
    &[(306, 54), (289, 54), (304, 54), (307, 54), (290, 55)],
);
pub(super) const BOLT_AND_NUTT: Keeper = who(
    "Platelayers Bolt and Nutt",
    look::wear(look::HARD, [0x8a4a2a, 0xe08a3a, 0xc98f68, 0x3a4a56]),
    [
        "Mind the line! There isn't one yet, but mind it. We're laying the railway. We've done the station, and the clock, and the bench, and the bit where \
        you say goodbye.\n\
        We haven't done any *rails*. That's next. Battle while we wait for them?",
        "That's us off the rails. We'd have to have some, first.",
        "It'll go all the way to the canyon. There's a tunnel. We dug it from this side, and they dug it from that side, and they do say that you can hear \
        each other in it now, on a quiet day.",
    ],
    (4200, 91),
    &[(308, 55), (312, 54), (313, 55), (310, 54), (311, 55), (290, 55)],
);
pub(super) const DOUTER_MURK: Keeper = who(
    "Douter Murk",
    DOUTER,
    [
        "Good evening. This is the Halfway House, and everything in here is quite all right. She's never been late. Nineteen brass posts, one timetable, and \
        nobody lost. It's the only one of our bargains that I'd have signed myself.\n\
        So I'd so much rather that you didn't go in there and make her *think*.",
        "Put down that I stood in the doorway. I did stand in the doorway.",
        "Eleven years, and nobody's asked her whether she's tired. We did think of it. There wasn't a box for it on the form.",
    ],
    (2600, 91),
    &[(313, 55), (306, 55), (315, 55), (187, 55), (293, 56)],
);
pub(super) const STATIONMASTER: Lines = &[
    (
        F_ALWAYS,
        "Red Stairs! Red Stairs! Change here for the canyon! ...There, I've said it. I say it every hour. There isn't a train yet, but you've got to keep \
        your hand in.\n\
        The tunnel's shut until the rails come. The next train is \"soon\". I painted that myself, and I left room for a number.",
    ),
    (
        SANDS_LIT,
        "They can see us from the other end now! There was a lamp in the tunnel last night, a long way down, going up and down. I waved mine. It \
        waved back. It's *very nearly* a railway.\n\
        You'll be the first to know. There's a seat with your name on it. It says LANTERN.",
    ),
];
pub(super) const ICE_CUTTER: Lines = &[
    (
        F_ALWAYS,
        "I cut the ice off the steps while it's dark, and I sell it in Nooning before it's noticed. The old steps freeze solid as soon as the sun's gone. \
        If you want to go up *that* way, go in the daytime. If you want to go up it at night, you'll need to be ice.",
    ),
    (SANDS_LIT, "I can see where I've been cutting. I've cut the same step for nine years. It's a very good step."),
];

// ---------------------------------------------------------------- the caravan
pub(super) const CAMEL_MINDER: Lines = &[
    (
        F_ALWAYS,
        "I see to the camels. They're asleep. They're asleep when they're walking, too. It's all done by timetable. A new stop every morning: the Sands, \
        the Reach, Nooning, the Stairs, and round again. If you miss us, stay where you are, and we'll be back.",
    ),
    (
        WELL_LIT,
        "There's a light in Nooning! I never saw it before I was right underneath it. You could nearly find the place without us. Don't tell her that I \
        said so.",
    ),
    (
        ASKED,
        "She's never left us before. She's at the Halfway House, up on the Red Stairs, \"for one hour, no more\". She's made us synchronise. I haven't got a \
        watch. I nodded.",
    ),
    (
        SANDS_LIT,
        "We were twenty minutes late this morning! We stopped to look at something! It was a *lizard*! I've never had such a day.",
    ),
];
pub(super) const MABEL_ON_THE_ROAD: Lines = &[
    (
        F_ALWAYS,
        "Mabel Tarry: Warden, yes. Of the sand, not of the town. If you want to talk you'll have to talk quickly. We've four minutes for talking.\n\
        I sold the Lead Lamp. It used to go on the front wagon, and it got us lost no more than twice a year. Now I have nineteen brass posts and a \
        timetable, and I've not lost one person in eleven years. Not one. Do you know what I'd have given for that? I gave it.",
    ),
    (
        WELL_LIT,
        "Mabel Tarry: Ida's let one in, has she? Good. Well, it's her well. Mine doesn't work like that. If I'm late, once, by a minute, then the posts go. It's \
        in the bargain. So I'm not late. That's time.",
    ),
    (
        INVITED,
        "Mabel Tarry: What's this? An envelope? ...\"Supper, Tuesday, seven o'clock. It's still warm. T.\"\n\
        He puts one out every week. I go past that window every four days, and there's a plate in it. I always think, *next time*.\n\
        I can't. It's four minutes to eat, and he'd want to talk, and then I'd want to stay. ...I'd want to stay. Oh, bother.\n\
        Look. Come to the Halfway House, on the Red Stairs. I rake the yards there. It's the only place where I ever stand still. You'd better come and \
        tell me why I should be late, and you'd better be good at it.",
    ),
];

// ---------------------------------------------------------------- the Halfway House
pub(super) const OUTRIDER_JUNO: Keeper = who(
    "Outrider Juno",
    look::wear(look::LONG, [0x3a2a2a, 0xe8b040, 0x8a5a40, 0x4a5a7a]),
    [
        "I ride in front, and I shout what's coming. It's always sand. You're the first thing in a month that wasn't, so you'll excuse me if I make the most \
        of it.",
        "Something's coming! It was you. It came.",
        "She checks every wagon herself, and then every wheel, and then us. She counts us twice. She lost somebody once, before the posts. He turned up. He'd \
        only stopped to look at a flower. She's never got over it.",
    ],
    (2700, 91),
    &[(304, 55), (308, 55), (310, 55), (311, 55), (293, 56)],
);
pub(super) const WARDEN_TARRY: Keeper = who(
    "Mabel Tarry",
    MABEL,
    [
        "You did the yards. Every bit of them once, and nothing twice. That's how it should be done. That's how I've done all of it.\n\
        I'll tell you what frightens me. It isn't the posts. It's that I've never once stopped, so I don't know what happens when I do. Suppose I sit down \
        to supper, and somebody's out there, in the dark, looking for a brass post that isn't there any more?\n\
        But it's *his* supper, and it's been warm for eleven years. That's longer than my camels.\n\
        So. You've until the whistle. If you can hold me up, I'll be held up. All change!",
        "...What's the time? No. Don't tell me. Don't tell me!",
        "I had two helpings. Then I looked up, and it was *tomorrow*. Nobody was lost. They'd all sat down on the step, to wait for me.",
    ],
    (6000, 90),
    &[(304, 56), (311, 56), (306, 57), (314, 57), (312, 57), (308, 58)],
);

/// People who have already battled, once the lamps stand along the road again.
pub(super) const DESERT_LIT_UP: &[Line] = &[
    lit(SANDS, 'A', "They look quite different with a lamp on them. Margaret's got a *dimple*."),
    lit(SANDS, 'B', "I've been painting the lamps. They're really there! It's a whole new line of work for me. I don't know if I've the nerve."),
    lit(RIVERBED, 'A', "I went out with a lantern last night, and all of the shells had it in them. Every one. I only took the one home."),
    lit(RIVERBED, 'B', "I've written \"river: quiet\", and I've put \"I think\". They'll send somebody. I hope that it's somebody nice."),
    lit(EVERNOON, 'P', "Chapter two! \"They left a lamp on.\" It's six words with the comma. I had a lie down afterwards. I think that I'm starting to \
        understand them."),
    lit(EVERNOON, 'Q', "It's still on. They've lit half the desert from it, and it hasn't got any smaller. We're to come back at once, they say. We've \
        written that we'll be a little late."),
    lit(REDSTAIRS, 'A', "I shouted \"IT'S LIT!\", and it said \"I can see that\"."),
    lit(REDSTAIRS, 'M', "We can work nights! We've been working nights for years, but now we can see what we did. We've had to take up the whole platform."),
    lit(REDSTAIRS, 'B', "She was forty minutes late, and she kept her word. I've been through the bargain three times. We've had to give her our \
        condolences. She sent back a slice of pie."),
    lit(WELLHOUSE, 'Q', "I'm to ring a bell now, if the bucket ever comes up light. I've got a bell! I've been hoping. No. No, I haven't been hoping."),
    lit(HALFWAY, 'Q', "She said \"take your time\". To ME. I went round the back and had a bit of a cry, and then I took it."),
];

const fn lit(map: usize, mark: char, text: &'static str) -> Line {
    Line { map, mark, when: When::after(&[SANDS_LIT]), text }
}
