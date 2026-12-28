//! Who sails with the Second Candle, who lives on the cold coast, what they say, and who wants a battle.
use crate::data::{look, Keeper, Look};
use crate::flags::{
    river::RIVER_LIT,
    solmark::{BILL, COAST_LIT, LANDED},
};
use crate::story::Line;
use crate::world::maps::{Lines, When, CUPBOARD, F_ALWAYS, LARDER, LOCKMOUTH, SHIVER};

pub(super) const CAPTAIN: Look = look::wear(look::LONG, [0xe8e4f0, 0x2f3f78, 0x8a5a40, 0x2a2f48]);
pub(super) const MATE: Look = look::wear(look::SHORT, [0xd87a3a, 0x3f8f98, 0xf0c49c, 0x2f3f66]);
pub(super) const COOK: Look = look::wear(look::BUN, [0x5a3a2a, 0xe8e0d0, 0xc98f68, 0x6a4a40]);
pub(super) const REEVE: Look = look::wear(look::BUN, [0xc8c4d0, 0x6a3f4a, 0xf0c8a8, 0x3f3448]);
pub(super) const LOCK_KEEPER_LOOK: Look = look::wear(look::CAP, [0xd8d4dc, 0x3f6f5a, 0xb07a54, 0x3a3f4a]);
pub(super) const CHILD_LOOK: Look = look::wear(look::HOOD, [0x8a94b0, 0xd8b070, 0xf0c49c, 0x4a4a60]);
pub(super) const KITTEN_KEEPER: Look = look::wear(look::LONG, [0x7a4a30, 0x8a7ab0, 0xe8b890, 0x4a3f56]);
/// Grey from top to toe, with brass buttons.
pub(super) const DOUTER: Look = look::wear(look::HOOD, [0x6a6a78, 0x4a4a5a, 0xe0c0a8, 0x2a2a38]);

pub(super) const fn who(
    name: &'static str,
    look: Look,
    [intro, beaten, after]: [&'static str; 3],
    (pay, skill): (i32, u32),
    team: &'static [(u16, u8)],
) -> Keeper {
    Keeper { name, look, intro, beaten, after, pay, skill, team, beacon: None }
}

pub(super) const WINKLE_MERRIN: Keeper = who(
    "Winkle-picker Merrin",
    look::wear(look::BUN, [0xb8703a, 0x4f8f9a, 0xf0c8a4, 0x3f4f5a]),
    [
        "You're lit up like a teapot! You'll frighten the winkles. Well, since they've gone in, we've time for a battle.",
        "My winkles saw that. They'll never let me forget it.",
        "They come out when it's dark, you see. It's been a very good eleven years for winkles.",
    ],
    (1500, 80),
    &[(147, 45), (146, 45), (274, 45), (267, 46)],
);
pub(super) const COMBER_ULF: Keeper = who(
    "Beachcomber Ulf",
    look::wear(look::HOOD, [0x8a7a5a, 0x5a7a6a, 0xd8a47c, 0x4a4038]),
    [
        "Finders keepers! That's the law of the beach. I found this ship, and I found this hat, and now I've found you.",
        "Finders weepers, then.",
        "I don't take anything that's lost, mind. Only what's left. There's a difference, and the Douters never learned it.",
    ],
    (1500, 80),
    &[(175, 45), (187, 45), (272, 45), (277, 46)],
);
pub(super) const LIGHTERMAN_GANT: Keeper = who(
    "Lighterman Gant",
    look::wear(look::CAP, [0x4a3a30, 0xb0603a, 0xb07a54, 0x3a3f4a]),
    [
        "I'm a lighterman! That's a man with a barge, so don't get your hopes up. Everyone who comes here with a lantern gets their hopes up.",
        "Sunk, with all hands.",
        "I've had a barge full of onions tied up here since the lock stopped. I wouldn't stand over there if I were you.",
    ],
    (1600, 82),
    &[(154, 45), (179, 45), (272, 45), (150, 46)],
);
pub(super) const THATCHER_CLOVE: Keeper = who(
    "Thatcher Clove",
    look::wear(look::LONG, [0x5a3a2a, 0x7a9a5a, 0xc98f68, 0x4a4a3a]),
    [
        "Hush a moment. Hear that? No, nor do I. I come over here for exactly that. Quietly, then: lanterns up.",
        "That was quite loud, in the end.",
        "Behind the brambles there's a place where the old lamplighters kept their dinner. I've never had the shears for it.",
    ],
    (1600, 84),
    &[(189, 45), (145, 45), (275, 45), (272, 46)],
);
pub(super) const DOUTER_MARROW: Keeper = who(
    "Douter Marrow",
    DOUTER,
    [
        "Good evening. This is private property, all of it paid for, and I have the receipts. I'll have to ask you to put that out. \
        No? Then I shall have to do it for you. Do excuse me.",
        "How very bright of you.",
        "I only count them. Four hundred and twelve. They go up the river as soon as there is a river to go up.",
    ],
    (1700, 84),
    &[(275, 45), (73, 45), (269, 45), (247, 44)],
);
pub(super) const DOUTER_SNUFF: Keeper = who(
    "Douter Snuff",
    DOUTER,
    [
        "Good evening. Do you have an appointment? I'm afraid nobody does. May I take your lantern? I'll look after it for ever.",
        "Ah. You'd rather keep it. I do see.",
        "People think that we're thieves. We have never once taken a thing. We make an offer, and then we wait for a bad winter.",
    ],
    (1700, 85),
    &[(97, 45), (85, 46), (275, 45), (278, 45)],
);
pub(super) const DOUTER_DAMP: Keeper = who(
    "Douter Damp",
    DOUTER,
    [
        "Good evening. I heard you from two floors down, and I saw you from three. That's just what's wrong with it, you know. \
        It *shows*.",
        "I believe I've gone out.",
        "I used to be afraid of the dark. Then I was given a snuffer, and I was the one who made it. It's a great comfort. ...It was.",
    ],
    (1750, 86),
    &[(187, 46), (247, 45), (189, 46), (275, 46)],
);
pub(super) const PINCH_AND_SMOTHER: Keeper = who(
    "Douters Pinch and Smother",
    DOUTER,
    [
        "Good evening. Good evening. We're so sorry, there's nothing up here to see. We saw to that ourselves.\n\
        That lantern isn't in the book. Everything that shines on this coast is in the book. One of us will hold you, and one of us \
        will put it out. It won't hurt. It will only be dark.",
        "Oh dear. Oh dear. We shall have to write a letter.",
        "The Nightwright isn't unkind. The Nightwright is building something. One lamp, for everybody. It's very nearly ready. It has been \
        very nearly ready for years.",
    ],
    (3200, 90),
    &[(85, 46), (274, 46), (73, 47), (270, 46), (275, 47), (268, 48)],
);

/// The coast's Warden, once he has said yes. His kin have waited under the same lamp posts as he has.
pub(super) const WARDEN_TINE: Keeper = who(
    "Gaffer Tine",
    look::ELDER,
    [
        "Me? No, no. I only ever held the ladder. A Warden is somebody who'd have said no.\n\
        ...I'll tell you what I did, though. Every dusk for eleven years I took my pole and walked the round, and I stopped at every post. \
        In case.\n\
        That flame hasn't been out in a wind since it was cut down to one. I'd want to know that it can stand it, and that I can. So blow \
        on it. As hard as you like. I'll be lighting them as fast as you put them out.",
        "Still burning! Did you see? You blew and you blew, and it's still burning.",
        "I'd say yes, if they asked again. I'd say no, too. That's the job, isn't it? Being somebody who can say either.",
    ],
    (4200, 90),
    &[(270, 47), (133, 47), (278, 47), (274, 48), (15, 48), (268, 49)],
);

/// Whoever has already battled has something new to say about the lamps, and so have the signs.
pub(super) const ONCE_LIT: &[Line] = &[
    lit(SHIVER, 'A', "They've all gone back in, right up the beach. I'll have to pick them by day, like everybody else. Oh, well. I can see my feet."),
    lit(SHIVER, 'C', "You can see the whole beach by it! There's far more left on it than I thought. I'm going to need another hat."),
    lit(LOCKMOUTH, 'A', "The river's open, and I'm off. Tomorrow. The onions have grown roots. I believe the barge has, too."),
    lit(LOCKMOUTH, 'B', "It's louder, with a light on. Everyone's up. I can hear people *laughing*. I suppose one can thatch to it."),
    lit(LOCKMOUTH, 'S', "THE FIRST LOCK\nOpens at lamplighting. Shuts at lamplighting.\nOPEN. Mind the river, it's been waiting."),
    lit(LARDER, 'A', "I had four hundred and twelve, and now I have none. It balances. I'm told that's good. I've never had so little to count."),
    lit(CUPBOARD, 'A', "They put it back, and it hurts my eyes, and I stayed to look. Don't write that down."),
    lit(CUPBOARD, 'B', "I'm the only one who can see the snuffer now. I mean that it has a shadow. I had no idea it was so *small*."),
    lit(CUPBOARD, 'P', "Good evening. It is, isn't it? We've had our letter answered. It only said: \"Let them.\" The Nightwright has never let anybody."),
    lit(CUPBOARD, 'S', "THE TALL CUPBOARD\nPickles, one flight down. The top is for LOOKING OUT. Kindly don't lean on the light."),
];

const fn lit(map: usize, mark: char, text: &'static str) -> Line {
    Line { map, mark, when: When::after(&[COAST_LIT]), text }
}

// ---------------------------------------------------------------- on board
pub(super) const MATE_AT_SEA: Lines = &[(
    F_ALWAYS,
    "All quiet! The captain's at the wheel till dawn, and I'm on watch for icebergs. I've got a bell. I've always wanted to ring it.",
)];
pub(super) const SAILMAKER: Lines = &[
    (
        F_ALWAYS,
        "I said I'd sewn my sleeve to it. Nobody listened. Up went the sail, and up went I. It's a wonderful view, and I'd like to come \
        down now.",
    ),
    (LANDED, "They cut me loose, and I've sewn myself on again. I missed the view."),
];
pub(super) const OLD_SAILOR: Lines = &[
    (
        F_ALWAYS,
        "I said they could roll me aboard in a barrel, and they took me at my word! It's snug. I'll come out when I see the shore.\n\
        Eleven days, it took us. Or nine. This captain says one night, and I say: wait till we're there.",
    ),
    (
        LANDED,
        "One night! ...We must have gone the long way round, that time. Eleven days, and there was the pier, as close as you are, and not \
        a lamp on it. So we never knew.\n\
        I'll stay in the barrel, thank you. I know where everything is.",
    ),
];
pub(super) const MAP_MAKER: Lines = &[
    (
        F_ALWAYS,
        "I've brought a bigger table, four pens, and a whale, in case there's a corner left over. So far I've drawn the sea. It took no \
        time at all.",
    ),
    (
        LANDED,
        "A third page! A whole third page, and only the bottom corner filled in. Go and walk about, will you? I'll draw whatever you \
        tell me.",
    ),
];
pub(super) const STOWAWAY: Lines = &[
    (
        F_ALWAYS,
        "I'm not a stowaway. I'm a passenger who hasn't told anybody yet. Is it soup again? I like it when it's soup.",
    ),
    (LANDED, "The cook found me. She asked if I could peel. So now I'm crew!"),
];
pub(super) const SEASICK: Lines = &[
    (F_ALWAYS, "I'm perfectly well as long as nobody says the word \"up\"."),
    (LANDED, "Is it over? Is the floor going to stay there? I'll just lie here and check."),
];

// ---------------------------------------------------------------- Dimhaven, out of doors
pub(super) const SWEEPER: Lines = &[
    (F_ALWAYS, "Mind where you step, it's dark. It's always dark. You don't notice until somebody comes along with one of *those*."),
    (BILL, "I swept the square today and thought: it's filthy! Eleven years, and I'd never seen it. Come back tomorrow and stand just there."),
    (COAST_LIT, "I stood in the square last night with all the lamps on, and I could see everything I'd missed. There's a broom in the gutter. It's mine. I lost it nine years ago."),
];
pub(super) const STALLKEEPER: Lines = &[
    (F_ALWAYS, "Turnips! Or possibly swedes. You'll have to take them home and find out."),
    (
        BILL,
        "They were turnips! I held one up to your lantern. I've been calling them swedes since spring.",
    ),
    (
        COAST_LIT,
        "Turnips, swedes, AND a cabbage I'd been selling as a hat. I've apologised to him. He says he'll keep it.",
    ),
];
pub(super) const GARDENER: Lines = &[
    (F_ALWAYS, "Mushrooms, mostly. I had roses once. They don't care for it. They grow towards the sea now, as if somebody were out there."),
    (BILL, "The roses are leaning this way. This way! Don't move. You're very good for them."),
    (COAST_LIT, "They've stopped leaning. They don't know which lamp to choose. I've never seen a rose look so pleased and so confused."),
];
pub(super) const POST_COUNTER: Lines = &[
    (
        F_ALWAYS,
        "Three hundred lamp posts, and we still paint them every year. Nobody's ever asked what for. My mother says they're to lean on.",
    ),
    (BILL, "They had LAMPS on them? All of them? ...I've leaned on every one, and I never looked up."),
    (COAST_LIT, "Three hundred, all lit! I counted. Then I went round again, in case, and then once more, because it was nice."),
];
pub(super) const KNOCKER_UP: Lines = &[
    (
        F_ALWAYS,
        "I'm the knocker-up. I go round with a long pole and tap on the windows, or nobody would know that it's morning. In winter I \
        have to guess.",
    ),
    (BILL, "I'll tell you a secret. The pole used to have a hook on the end, for lighting lamps. I just never had the heart to get a new pole."),
    (COAST_LIT, "The hook's back on the pole. I light them at dusk with Gaffer Tine and tap at the windows at dawn. I haven't slept for two days, and I don't mind at all."),
];
pub(super) const CHILD: Lines = &[
    (F_ALWAYS, "Can I hold it? Is it alive? Does it bite? What does it eat? Does it know it's glowing?"),
    (BILL, "When I grow up I'm going to have one of those, and I'm not going to sell it to ANYBODY."),
    (COAST_LIT, "We've got THREE HUNDRED. And I still like yours best. Don't tell the lamps."),
];
pub(super) const ANGLER: Lines = &[
    (F_ALWAYS, "There's a fish down there in a nightcap. I've stopped telling people."),
    (BILL, "I held a lantern over the side, and a hundred of them came up, all yawning. So that's what they were waiting for."),
    (COAST_LIT, "Now that there's a light on the pier, they all come up at once and look at me. I daren't put the line in. They've got their *nightcaps* on."),
];
pub(super) const HARBOUR_HAND: Lines = &[
    (F_ALWAYS, "You came in at night? Without hitting anything? Nobody's done that since before I was born. We just listen for the crunch."),
    (BILL, "So the Tall Cupboard was for the *ships*. I've kept my boots in there."),
    (COAST_LIT, "Three boats in last night, and not one crunch. I didn't know what to do with my face."),
];
pub(super) const NEIGHBOUR: Lines = &[
    (
        F_ALWAYS,
        "They came to the door, one winter. Two of them, all in grey, ever so polite. They wiped their feet. They bought the candle by \
        my bed, and it was a fair price. I've never slept well since.",
    ),
    (BILL, "I found the coin they gave me. I never spent it, you know. It's a funny thing. It's always cold."),
    (COAST_LIT, "I've a candle by my bed again, a new one. And the Reeve came round for my cold coin, to put it with the first payment. I was glad to see it go. We'll all be short, this winter. I slept, though."),
];
pub(super) const FISH_DRIER: Lines = &[
    (F_ALWAYS, "It all goes in the Cold Larder, over in the Shiver. It's a good larder. Somebody's been keeping crates in it, and they're not ours."),
    (BILL, "Lamps? In with the cod? All this time I've been saying good morning to our own lamps!"),
    (COAST_LIT, "We carried them home from the larder, all four hundred and twelve, singing. Then somebody asked who was going to pay for it. So then we carried them home a bit more quietly."),
];
pub(super) const KIN_WATCHER: Lines = &[
    (
        F_ALWAYS,
        "Kin don't come into town much, now. They used to sit under the lamps of an evening. That gull still visits, but it's only after \
        my chips.",
    ),
    (BILL, "Something small and shy followed you up from the pier. It stopped at the edge of your light and sat down. I haven't seen that since I was a girl."),
    (COAST_LIT, "They're back under the lamps, every evening, all of them in a row. The gull's there too. He says he was here first."),
];

// ---------------------------------------------------------------- Dimhaven, indoors
pub(super) const HEARTH_GUEST: Lines = &[
    (
        F_ALWAYS,
        "They couldn't buy the hearth. It was in the small print: anything that is chiefly WARM. So the whole town comes here, and pretends \
        it's for the soup.",
    ),
    (BILL, "The small print! I ought to read the small print more. Do you know, I read the small print by the fire."),
    (COAST_LIT, "We've read the small print on what we owe them. It takes eleven years to pay back eleven years. I could have told them that without the print."),
];
pub(super) const HEARTH_COOK: Lines = &[
    (
        F_ALWAYS,
        "It's fish soup. It was fish soup yesterday. I can see you don't believe me, but wait until tomorrow.",
    ),
    (COAST_LIT, "It's fish soup, and now you can see that it's fish soup. I've had complaints."),
];
pub(super) const FIRE_WATCHER: Lines = &[
    (F_ALWAYS, "Somebody always sits up with it. We're down to one light in this town, and I'm not having it go out on my night."),
    (BILL, "You've another one, on your belt. That makes two. I might even get some sleep."),
    (COAST_LIT, "Somebody else can sit up tonight. I'm going to go to bed, with the shutters open, and look at the ceiling. I hear it's got a crack in it."),
];
pub(super) const STORYTELLER: Lines = &[
    (
        F_ALWAYS,
        "Solmark was the brightest country there was. That's how it starts. So bright that they could see us from the moon, and so rich that \
        we were bored of it. Then the children ask what \"bright\" means, and I have to stop.",
    ),
    (BILL, "I've got to the part about the Nightwright. Nobody knows what comes next. It's a terrible place to stop."),
    (COAST_LIT, "I didn't have to explain \"bright\" last night. I only pointed at the window. Then I had to explain \"debt\", and that took a good deal longer."),
];
pub(super) const CLERK: Lines = &[
    (F_ALWAYS, "Income: one payment, yearly, on the first. Expenses: fish. It's a very short book."),
    (BILL, "I've done the sum again. What we were paid, against what we'd pay to have it back. I had to turn the book sideways."),
    (COAST_LIT, "The first payment came back. By return of post, every coin of it, with a note in very dark ink: \"Keep it. It won't be needed much longer.\" The Reeve's sent it off again. I don't like that note. I've put it in the drawer, and I don't like the drawer now, either."),
];
pub(super) const LAMPLIGHTER: Lines = &[
    (
        F_ALWAYS,
        "Gaffer Tine. Lamplighter. Forty-one years. Then one evening I went out with my ladder, and there was a young man on it already, \
        putting them out. He said thank you to each one.",
    ),
    (
        BILL,
        "They showed you the paper, did they? Then I'll tell you what's not on it. A light won't stay sold. You can hang it where you like, \
        but it remembers which street it was for.",
    ),
];
pub(super) const WARDEN_AT_WORK: Lines = &[(
    F_ALWAYS,
    "Gaffer Tine: Warden, they call me. I said I'd hold the ladder until they found somebody proper, and they said that's what the last one \
    ought to have said.\n\
    There's a list on my kitchen wall now, with everyone's name and a night of the week. If I'm ever offered a lot of money, there are three \
    hundred people who'd have to say yes. I made sure of that.",
)];
pub(super) const REEVE_AFTER: Lines = &[
    (
        F_ALWAYS,
        "Reeve Haddow: Ten payments still to make. I've sold my good table, and I find I can write perfectly well on my knee.\n\
        They didn't cheat us, you know. That's what I can't get past. They asked, and I said yes, because it was easier to be cold together \
        in the dark than to look at the boats. You'll meet people up that river who said yes too. Be kind. They'll have had a winter.",
    ),
    (
        RIVER_LIT,
        "Reeve Haddow: The river as well? And Hester Locke signed for that. I knew her when we were girls. She never could throw anything away.",
    ),
];
pub(super) const LAMPLIGHTERS_WIFE: Lines = &[
    (F_ALWAYS, "He still goes out at dusk with the ladder. He says he's checking the posts. I leave the door open, so that he can find it."),
    (BILL, "He's down in the cellar, oiling something. He's whistling. I'd forgotten that he whistles."),
    (COAST_LIT, "He came in at midnight and said \"All lit.\" He used to say that every night, for forty-one years. I'd quite forgotten that I used to say \"Good\"."),
];
pub(super) const CANDLE_MAKER: Lines = &[
    (F_ALWAYS, "I'm a candle maker. I know. I've gone into soap."),
    (
        BILL,
        "I found the old moulds! They're all full of soap. It'll take me a week. Then we'll see who's in the book.",
    ),
    (
        COAST_LIT,
        "Real candles! The first batch smells of lavender, and it lathers a bit. I'm calling it a feature.",
    ),
];
pub(super) const CANDLE_MAKERS_BOY: Lines = &[
    (F_ALWAYS, "Our soap's got a string in the middle. Dad says it's habit."),
    (COAST_LIT, "I lit the string in the soap. It goes!"),
];
pub(super) const MOTHER: Lines = &[
    (F_ALWAYS, "This one's never seen a light, and he's a bit afraid of it. Could you stand there for a while, and not do anything?"),
    (BILL, "He asked me to leave the shutter open last night, in case you went by."),
    (COAST_LIT, "He won't let me shut them now. He goes to sleep looking at the lamp outside. I always said that he was afraid of the light. He'd only never met it properly."),
];
pub(super) const AFRAID_OF_THE_LIGHT: Lines = &[
    (
        F_ALWAYS,
        "It makes a black thing on the floor that does everything I do! ...Is that one mine? Can I keep it?",
    ),
    (BILL, "I've named my shadow Percy. He's only here when you are."),
    (COAST_LIT, "I've got FOUR shadows in the square! One for each lamp. I've only got one Percy, though. The others are his cousins."),
];
pub(super) const PICKLER: Lines = &[
    (
        F_ALWAYS,
        "Come for a pickle? It's a marvellous cupboard. Cool, dry, and ninety feet tall. Goodness knows who builds a cupboard with a \
        balcony.\n\
        There are some people in grey upstairs. They've never bought one egg.",
    ),
    (BILL, "A LIGHTHOUSE? With my eggs in it? ...I'll have them out by Friday. Saturday. There are a lot of eggs."),
    (COAST_LIT, "I moved nine hundred jars in one night. One of them's still up there, behind the lamp. If you see a green flash at sea, that's the gherkins."),
];

// ---------------------------------------------------------------- the coast road
pub(super) const PAINTER: Lines = &[
    (F_ALWAYS, "I paint the sea. I've nineteen greys. A man offered me money for the colours, once. I said no, and then I couldn't find them."),
    (BILL, "Hold still. There's something orange on that rock, just where you're standing. I haven't mixed an orange in years!"),
    (COAST_LIT, "I've painted it lit. It took all nineteen greys, and then I found a yellow in my other coat. I think I must have hidden it from myself."),
];
pub(super) const BUILDER: Lines = &[
    (
        F_ALWAYS,
        "It's a tower. I don't know what it's for. I just think that there ought to be something on top.",
    ),
    (
        BILL,
        "I put a shell on top, and it shone when you went past! I KNEW there ought to be something on top!",
    ),
    (
        COAST_LIT,
        "It's a LIGHTHOUSE. I'd been building a lighthouse! I'm doing the stairs next. They're quite small.",
    ),
];
pub(super) const WATCHER: Lines = &[
    (
        F_ALWAYS,
        "On a clear night you can see a spark, right out there, low down. It goes round. My husband said it was a star, and I said that \
        stars don't blink every nine seconds.",
    ),
    (
        BILL,
        "It's a lighthouse, and you've been inside it? And there are people there? Tell them that I see it. Tell them that I've waved every \
        night since it came back.",
    ),
    (COAST_LIT, "I waved, and then ours went on, and theirs went round, and ours went round. I'm telling you, they waved back."),
];
pub(super) const LOCK_KEEPER: Lines = &[
    (
        F_ALWAYS,
        "Perpetua Sluys, lock-keeper. I'm sorry, my love, but it's shut. The lock opens at lamplighting. The harbour lamp goes up, I see it \
        from here, and I know that the tide's turned and it's safe to let the river through. That's how it's always worked.\n\
        And there hasn't been a lamplighting for eleven years. If I guess wrong, the river goes into people's kitchens. So I wait. I'd let \
        you by if I could.",
    ),
    (
        BILL,
        "So that's where it went. Up my own river, crate by crate, and I opened the gate for them. The last thing I ever opened it for.\n\
        You get that lamp lit, my love, and I'll have this gate open before you've finished the sentence. I've kept the wheel greased.",
    ),
    (COAST_LIT, "I saw it! I had the wheel round before I knew that I'd stood up. There's your river, my love, and I opened it at lamplighting, like a decent person.\nThere was a grey barge waiting on the far side. It's called the Good Evening. It turned round in my lock and went back up the river, and they thanked me for my trouble. I can't stop thinking about it."),
];
pub(super) const TRAVELLER: Lines = &[
    (F_ALWAYS, "I'm on my way home to the river country. I've been on my way for eleven years. I've got quite good at waiting."),
    (BILL, "If somebody's going to light that lamp, I'd better pack. Again. I've been unpacked since the spring."),
];
