//! Who lives in the jungle, what they say, and who wants a battle there.
use super::people::{who, DOUTER};
use crate::data::{look, Keeper, Look};
use crate::flags::jungle::*;
use crate::story::Line;
use crate::world::maps::{Lines, When, BLOOMS, F_ALWAYS, ROPEOFFICE, ROPEWALK, SWALLOWED, TANGLE};

pub(super) const SISTER_LOOK: Look = look::wear(look::CAP, [0x4a3a2a, 0xd88a3a, 0xc98f68, 0x3a4a3a]);
pub(super) const LEAF_HOST: Look = look::wear(look::BUN, [0x2a2230, 0xc85a6a, 0x7a5038, 0x3a4a44]);
pub(super) const HEW: Look = look::wear(look::SHORT, [0x2a2230, 0xb8763a, 0x7a5038, 0x3a4a3a]);
pub(super) const HANDRAIL: Look = look::wear(look::LONG, [0x8a4a2a, 0x3f8f7a, 0xe8b890, 0x4a3f3a]);
pub(super) const SWEEP: Look = look::wear(look::HOOD, [0x4a3a36, 0xe0b060, 0xb07a54, 0x6a5040]);

// ---------------------------------------------------------------- the Tangle
pub(super) const FERN_COUNTER: Keeper = who(
    "Fern-counter Fernanda",
    look::wear(look::BUN, [0x6a3a2a, 0x5a9a4a, 0xe8b890, 0x3a4a3a]),
    [
        "Eight thousand and eleven. Eight thousand and... no. Now I've looked at you. I shall have to start again, so we might as well have a \
        battle first.",
        "One. Two. Two and a half, there's a small one.",
        "They grow while I'm counting. I've started to think that some of them do it on purpose.",
    ],
    (2100, 86),
    &[(291, 48), (299, 48), (300, 49), (297, 49), (301, 50)],
);
pub(super) const ROPE_WALKER: Keeper = who(
    "Rope-walker Ollivant",
    look::wear(look::SHORT, [0x2a2230, 0xe0b040, 0x7a5038, 0x5a3a56]),
    [
        "Bridges are for people who can't make up their minds which side to be on. I use one rope. Watch! ...You weren't watching. Battle, then.",
        "I fell off. I never fall off. Only on the ground.",
        "The trick is not to look down. The other trick is to live on the side that you started from.",
    ],
    (2100, 87),
    &[(293, 48), (285, 48), (289, 49), (184, 49), (294, 50)],
);
pub(super) const HACK_AND_HEW: Keeper = who(
    "Path-cutters Hack and Hew",
    look::wear(look::HARD, [0x4a3a2a, 0xb8763a, 0xc98f68, 0x3a4a3a]),
    [
        "Seven weeks we cut to get to your road! And as soon as we'd got there we turned round, and it had all grown back behind us.\n\
        So we're warm, and we're cross, and there are two of us. Hold on to your hat.",
        "Timber! That's us. We're the timber.",
        "You have to be polite to it. Say \"excuse me\", and then cut. It grows back either way, but it's nicer about it.",
    ],
    (3400, 89),
    &[(297, 49), (296, 49), (301, 50), (293, 50), (282, 49), (297, 51)],
);
pub(super) const SISTER: Lines = &[
    (
        F_ALWAYS,
        "You're the one with the lantern! My brother's been shouting through the leaves about you for a week. Mostly \"nearly!\"\n\
        Keep to the red road. It goes the long way round, over the Long Sway, and up to Overleaf. That's the town. If you walk under it \
        you've gone wrong. If you walk *off* it you've gone wrong as well.",
    ),
    (
        JUNGLE_LIT,
        "I can see what I'm cutting! I've been cutting the same tree twice a day since spring. I've said sorry to it.",
    ),
];
pub(super) const LOST_POSTMAN: Lines = &[
    (
        F_ALWAYS,
        "A letter for the last house on its own. That's this one. Nobody's lived in it for years, but it says \"by hand\", and there's a great deal \
        of dark behind that door. I'm working up to it.",
    ),
    (
        TACET,
        "You've been IN? Was there a hand? Well. I'll put it under the mat, and then it's the mat's.",
    ),
];
pub(super) const ROLL_WATCHER: Lines = &[
    (
        F_ALWAYS,
        "We roll the short bridge up at night, and then nobody remembers to unroll it. It's quite easy, from this side. From that side it's \
        impossible. We get a lot of shouting.",
    ),
    (JUNGLE_LIT, "No need to roll them up now, is there? You can see who's coming. It's mostly my mother-in-law."),
];

// ---------------------------------------------------------------- the Swallowed House
pub(super) const DOUTER_TACET: Keeper = who(
    "Douter Tacet",
    DOUTER,
    [
        "Good evening. Do speak up, the ferns are listening. This was the last house in the trees to stand on its own. It wouldn't have a bridge, so \
        it kept its lamp, and I've been sent to ask it again.\n\
        Nobody answers. I've knocked at every door, from the inside. I expect that they got tired of being right.",
        "I'd have been so much happier with \"no, thank you\".",
        "They went over to Overleaf in the end, you know. It wasn't for the bridge. Somebody waved. I found the lamp in the pantry, and I was \
        going to... well, it's a very small lamp. Nobody's written it down yet.",
    ],
    (2200, 89),
    &[(298, 49), (196, 49), (299, 50), (287, 50), (300, 51)],
);

// ---------------------------------------------------------------- the Blooms
pub(super) const PETAL_CATCHER: Keeper = who(
    "Petal-catcher Oriel",
    look::wear(look::LONG, [0xe0a040, 0xd8608a, 0xf0c49c, 0x5a4a6a]),
    [
        "Don't move! There's one coming down. ...Got it! You get one petal a week off a flower that size, and it's a week's wages if it doesn't \
        land on you. Now I've got both hands free.",
        "It was the wind. There isn't any wind, but it was.",
        "The big red one by the pond has eleven left. I've got them all written down. I've given them names. I shouldn't have done that.",
    ],
    (2200, 88),
    &[(299, 49), (300, 50), (291, 49), (285, 50), (301, 51)],
);
pub(super) const BEE_KEEPER: Keeper = who(
    "Bee-minder Bastian",
    look::wear(look::HOOD, [0xe8d8a8, 0xe8c860, 0x9a6a4a, 0x4a4a3a]),
    [
        "I mind the bees. I don't keep them. Nobody could keep them, they're the size of loaves. I just mind. Battle? I mind that less.",
        "That stung. You'd be amazed how often I say that.",
        "The honey's lovely. It takes four people and a door to get any.",
    ],
    (2200, 88),
    &[(294, 50), (295, 50), (289, 50), (301, 50), (300, 51)],
);
pub(super) const DOUTER_VESPER: Keeper = who(
    "Douter Vesper",
    DOUTER,
    [
        "Good evening. I'm here to see that everybody is contented, and to write it down. Are they contented? They are, aren't they? It's the only one \
        we've done where people send us *cards*.\n\
        So you'll understand that I can't have you going in there and asking him things.",
        "Oh, put down \"mostly contented\".",
        "I grew up in a house with a gap all round it. I'd have given anything for a bridge. I'd have given a lamp. So I do see. That's \
        what makes it such a difficult job.",
    ],
    (2300, 89),
    &[(295, 50), (196, 50), (298, 50), (282, 51), (189, 51)],
);
pub(super) const SAND_SWEEPER: Lines = &[
    (
        F_ALWAYS,
        "That's the desert, that is. It walked over the hill in the spring, and it sat down in the road. Every morning I sweep it back, and \
        every night it has another think about it.\n\
        There's a way over, they say, for anyone who can find it in the dark. I've only got the one broom. Come back when I'm winning.",
    ),
    (
        JUNGLE_LIT,
        "It's gone! It got up in the night, once there was a light to see by, shook itself, and went home. There are footprints. I didn't \
        think that they had feet.\n\
        The road's open, all the way to the desert. You go on through. I'll do the edges. Nobody ever does the edges.",
    ),
];
pub(super) const FLOWER_LISTENER: Lines = &[
    (
        F_ALWAYS,
        "They open at dusk, all at once. It makes a sound like somebody shaking out a tablecloth. I bring a chair.",
    ),
    (
        JUNGLE_LIT,
        "They turned round last night! Every one of them, to look at the town. I was sitting *behind* them. I've had to move my chair.",
    ),
];
pub(super) const ROPEWALK_NEIGHBOUR: Lines = &[
    (
        F_ALWAYS,
        "That long roof's the Ropewalk. You walk backwards all day in there, twisting. He's walked to the desert and back, has Hitch, and he's never \
        seen any of it.",
    ),
    (
        JUNGLE_LIT,
        "He came out FORWARDS this morning. He stood there for a bit. Then he said \"so that's what's on this side\", and went off to look at it.",
    ),
];

// ---------------------------------------------------------------- Overleaf, out of doors
pub(super) const BRIDGE_COUNTER: Lines = &[
    (
        F_ALWAYS,
        "Mind the gap! There's gap all round. Welcome to Overleaf! We had fifty-four houses up here, once, and every one had a lamp in it, and \
        nobody had ever met. You could see them all, winking away. You couldn't *borrow an egg*.\n\
        Then the grey people came, and it was one bridge for each lamp. I've been next door every night since.",
    ),
    (
        JUNGLE_LIT,
        "One light, and we all have to share it. I thought there'd be arguments. There are! They're lovely. Everybody comes.",
    ),
];
pub(super) const WEDDING_AUNT: Lines = &[
    (
        F_ALWAYS,
        "Thirty weddings in eleven years. There'd been two before that, and one was a mistake. You try courting somebody across a forty-foot drop. \
        You've to shout all the soft bits.",
    ),
    (JUNGLE_LIT, "Now I can see who's holding hands. I'm having the time of my life."),
];
pub(super) const BRIDGE_CHILD: Lines = &[
    (
        F_ALWAYS,
        "If you jump in the middle, the whole town goes up and down. I'm not allowed to. Watch this.",
    ),
    (
        CONTRACT,
        "What's a grey thread look like? Our bridge is made of Grandad's washing line, and a hammock, and the good skipping rope. I know, because it was MY \
        skipping rope.",
    ),
    (JUNGLE_LIT, "I carried it over the last bridge! The jar! In both hands! I didn't jump. I didn't jump ONCE."),
];
pub(super) const LAMP_MISSER: Lines = &[
    (
        F_ALWAYS,
        "I'll tell you, if you don't tell them. I liked my lamp. I sat by it, and I read, and nobody came. There. Now everybody comes. They're \
        very kind. They bring *soup*.\n\
        I wouldn't go back. I'd only like to be asked which I wanted, some evenings.",
    ),
    (
        JUNGLE_LIT,
        "There's just light enough on my step to read by, if I sit on the end. They all know that it's my end. They say good evening, and they \
        go on past. It's perfect.",
    ),
];
pub(super) const SKY_GARDENER: Lines = &[
    (
        F_ALWAYS,
        "Everything grows up here. That's the trouble. I left a walking stick out overnight, and I had to pick it.",
    ),
    (
        JUNGLE_LIT,
        "It's put out eleven leaves since you lit that. I'm not talking about a plant. It's the door.",
    ),
];
pub(super) const OFFICE_NEIGHBOUR: Lines = &[
    (
        F_ALWAYS,
        "That's the Rope Office. The contract hangs up in there, in a frame. It's the most polite thing that I've ever read. There are \
        two of them who stand in front of it, so that you don't have to go to the trouble.",
    ),
    (
        CONTRACT,
        "It's got a BACK? We all signed that! Nobody said that it had a back. We named the *town* after it!",
    ),
    (JUNGLE_LIT, "We've turned it round in its frame. It's a nicer read from that side."),
];
pub(super) const KNOT_LOVER: Lines = &[
    (
        F_ALWAYS,
        "Every bridge has its mother knot, where it's tied to the tree. That one's ours. The big ones are on the Long Sway, down in the Tangle, and \
        at the far end of the Blooms. You can tell who mended them. It's like handwriting.",
    ),
    (JUNGLE_LIT, "I had a look at them all by lamplight. I found my mother's. I'd know that granny knot anywhere."),
];
pub(super) const EDGE_WATCHER: Lines = &[
    (
        F_ALWAYS,
        "The hearth's over there, across the thin one. Don't worry about it. It only creaks when it likes you.",
    ),
    (
        JUNGLE_LIT,
        "You can see the bottom now! I wish I hadn't looked. I'd always told people that it was about six feet.",
    ),
];

pub(super) const SCHOOL_RUN: Lines = &[
    (
        F_ALWAYS,
        "Fourteen bridges to school, and mine forgets his hat on the thirteenth. We used to teach them at home, out of the window. I'd shout a letter, \
        and the next house would shout a word.",
    ),
    (JUNGLE_LIT, "He can see the hat now. He goes back for it himself. I stand here like a lemon, with nothing to carry."),
];

// ---------------------------------------------------------------- Overleaf, indoors
pub(super) const SOUP_ROUND: Lines = &[
    (
        F_ALWAYS,
        "I'm making soup for the woman in the end house. She sits all on her own. She says she likes it. Well, she *would* say that. I'll take two sorts.",
    ),
    (JUNGLE_LIT, "I took her some soup, and she said \"not tonight, thank you, I'm reading\". And I thought, oh! And I went home, and it was nice."),
];
pub(super) const HAMMOCK_GUEST: Lines = &[
    (F_ALWAYS, "The beds here swing. I slept like a baby. I mean that I woke up every two hours, and shouted."),
    (JUNGLE_LIT, "I'd been here three days, and I hadn't noticed that there were *views*. I'm staying another three, lying down."),
];
pub(super) const PARROT_TRADER: Lines = &[
    (
        F_ALWAYS,
        "I sell messages by parrot. You tell it, and it flies, and it tells them. It also tells them what you said about them just before. I've had \
        some complaints.",
    ),
    (JUNGLE_LIT, "\"Lights ON! Lights ON!\" That's all I can get out of them this morning. Every bird. I've got eleven orders to go out."),
];
pub(super) const NEWLYWED: Lines = &[
    (
        F_ALWAYS,
        "He lived in the next tree for twenty years. I thought he was a coat on a peg. Then they put a bridge up, and the coat came over with a pie.",
    ),
    (JUNGLE_LIT, "It turns out that he's got freckles. Eleven years I've been married to a man with freckles!"),
];
pub(super) const COAT_ON_A_PEG: Lines =
    &[(F_ALWAYS, "It was a good pie."), (JUNGLE_LIT, "She keeps looking at me. I've put a tie on.")];
pub(super) const TEACHER: Lines = &[
    (
        F_ALWAYS,
        "We've a school now! Fourteen children, and they come over fourteen bridges. Before, I'd stand at my window and hold up a big card with \
        a sum on it.",
    ),
    (
        CONTRACT,
        "\"See overleaf.\" It says so at the bottom, does it? I teach *reading*. I've been past that frame every day for eleven years. Please don't tell \
        the children.",
    ),
    (JUNGLE_LIT, "We did shadows today. I had a whole lesson planned about it, and then they'd already found them, and nobody sat down."),
];
pub(super) const PUPIL: Lines = &[(
    F_ALWAYS,
    "Seven eights are the number of planks to Gran's. I don't know what that is. I just know when I'm there.",
)];
pub(super) const HERMIT_WIFE: Lines = &[
    (
        F_ALWAYS,
        "We were the last house on its own, down in the Tangle. He said that he'd never sell his lamp for a bit of string. We sat there for six \
        years, being right.\n\
        Then a girl over here waved at us. It was only the once. I had my bag packed by lunch.",
    ),
    (JUNGLE_LIT, "He's gone out to look at it. He says it isn't as good as ours was. He's been saying so to everyone, on every bridge, all evening."),
];
pub(super) const HERMIT_MAN: Lines = &[
    (
        F_ALWAYS,
        "It's still down there in the pantry, that lamp. I didn't sell it, and I didn't fetch it. If you're ever in that house, mind the stairs. There \
        aren't any.",
    ),
    (JUNGLE_LIT, "It isn't as good as ours was. ...It's further from the soup, that's all I'm saying. Do sit down."),
];

// ---------------------------------------------------------------- the Rope Office
pub(super) const HEM_AND_HAW: Keeper = who(
    "Douters Hem and Haw",
    DOUTER,
    [
        "Good evening! Er, good evening. You'll be wanting to look at the contract. Everybody does, and it's a lovely one. Nobody lost by it.\n\
        It's only that they all look at the *front*. You've got a turning-things-over sort of face. We'd feel so much better if we could beat you.",
        "Oh. Well. Um. We never said that it had a back. We did write it on the front that it had a back.",
        "It's quite in order for you to read it. It always was. We're very strict about that. It has to be written down, and it has to be true, and \
        nobody has to have noticed.",
    ],
    (4000, 92),
    &[(296, 52), (298, 51), (282, 51), (196, 52), (300, 51), (285, 52)],
);
pub(super) const ROPE_CLERK: Lines = &[
    (
        F_ALWAYS,
        "Every bridge has a card. When it was put up, and every time it was mended, and who with. I ran out of cards the second year. I use the backs of \
        old envelopes, now.",
    ),
    (
        CONTRACT,
        "Grey thread? I can tell you what went *into* them. Creeper, bootlaces, a fishing net, eleven sorts of string. I can't tell you what's \
        still there of the old. You'd have to go and look at the knots.",
    ),
    (JUNGLE_LIT, "I'm starting a card for the lamp. \"Put up: last night. By: everyone.\" There's no room for that on the line."),
];

// ---------------------------------------------------------------- the Ropewalk
pub(super) const APPRENTICE_TWINE: Keeper = who(
    "Apprentice Twine",
    look::wear(look::SHORT, [0xd87a3a, 0x7a9a4a, 0xf0c49c, 0x4a3f3a]),
    [
        "Mind behind you! No, mind behind ME. I walk backwards, that's the job. I've met everybody I know by bumping into them. Battle?",
        "I didn't see that coming. I never do.",
        "He won't leave a bridge till it's right. If there's a bad strand he has it out, and he puts in a good one. All of them, every year. \
        He never throws the bad bits away, either. They're in that basket.",
    ],
    (2400, 89),
    &[(293, 51), (291, 50), (297, 51), (299, 51), (289, 52)],
);
pub(super) const WARDEN_HITCH: Keeper = who(
    "Rafe Hitch",
    look::wear(look::CAP, [0xd8d4dc, 0x8a5a3a, 0x9a6a4a, 0x3a3f3a]),
    [
        "None of it? You looked at all three? ...None of it.\n\
        I never noticed. You'd think I would. You take out one bad strand, and you put in a good one, and you go on to the next. I've \
        been round fifty-four bridges eleven times. It never came to me that I'd *finished*.\n\
        So it's ours. All of it, and has been for years. And I'll tell you what frightens me. I grew up with a lamp of my own. I know \
        what it is to sit by a good light and never go out of the door. You give them each a lamp back, and who's going to cross my \
        bridges?\n\
        I shook hands on this, and I'd like it pulled out of me properly. Take the other end. I'll not let go first.",
        "...I let go. Well. Would you look at that. It's still up.",
        "You don't tie a knot so that it never comes undone. You tie it so that you can. My father told me that. I'd put it down to his age.",
    ],
    (5600, 88),
    &[(297, 52), (294, 52), (300, 52), (296, 53), (301, 53), (292, 54)],
);
pub(super) const HEMP_WOMAN: Lines = &[
    (
        F_ALWAYS,
        "It goes in at that end as leaves and it comes out at the top as rope. You'll come out as rope, too, if you don't watch your scarf.",
    ),
    (JUNGLE_LIT, "He's making a lamp cord. Just the one. He's done it four times, because he wants it to be *right*, and I've never heard him hum before."),
];

/// People who have already battled, once the jungle has its light back.
pub(super) const JUNGLE_LIT_UP: &[Line] = &[
    lit(TANGLE, 'A', "Eight thousand and forty! I finished! I could see the last one. It was behind me the whole time."),
    lit(TANGLE, 'B', "I did the Long Sway last night with the light behind me. My shadow was on the leaves, forty feet high, and it didn't fall off either."),
    lit(TANGLE, 'M', "They've asked us to cut them a window, up there, so that the light gets down to the road. Politely! We're to do it politely."),
    lit(SWALLOWED, 'A', "I wrote to say that the last lamp in the trees wasn't to be had. It's the first time I've ever not finished something. I feel quite tall."),
    lit(BLOOMS, 'A', "Four petals in one night! They're all leaning out to look at it. I ran about like a hen."),
    lit(BLOOMS, 'B', "The bees go home by it now. They queue. You haven't lived until you've seen a loaf-sized bee wait its turn."),
    lit(BLOOMS, 'C', "I've put \"contented\". I looked at it, and I crossed out \"mostly\". I'm going to be in such trouble."),
    lit(ROPEOFFICE, 'P', "It's perfectly in order. \"As long as our rope holds.\" It didn't, so they aren't. Er, somebody will have to write and tell the \
        Nightwright, and we've, um, both got a sore hand."),
    lit(ROPEWALK, 'Q', "He's let me do the end of the new cord. The very END. That's the bit that you can see!"),
];

const fn lit(map: usize, mark: char, text: &'static str) -> Line {
    Line { map, mark, when: When::after(&[JUNGLE_LIT]), text }
}
