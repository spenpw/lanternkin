//! The people of Nooning, the town by the pool, and what they say: out of doors, at home, at the hearth and in the Well House.
use super::people::who;
use crate::data::{look, Keeper, Look};
use crate::flags::desert::*;
use crate::world::maps::{Lines, F_ALWAYS};

pub(super) const POOL_HOST: Look = look::wear(look::SHORT, [0x2a2230, 0x4aa8a0, 0x7a5038, 0x5a4a3a]);
pub(super) const COOK: Look = look::wear(look::CAP, [0xf8f4ec, 0xf0e8d8, 0xc98f68, 0x5a4a6a]);
pub(super) const POTTER: Look = look::wear(look::BUN, [0x6a3a2a, 0xc8684a, 0x9a6a4a, 0x4a4a5a]);
const IDA_LOOK: Look = look::wear(look::LONG, [0xd8d4dc, 0x3f8f9a, 0x8a5a40, 0x3a4a5a]);

// ---------------------------------------------------------------- out of doors
pub(super) const THIRSTY_ONCE: Lines = &[
    (
        F_ALWAYS,
        "I carried water when I was a girl. Eleven miles there, and eleven back, and you drank half of it on the way. There was a light on that island, where \
        the pool is, only there wasn't a pool. It was a lovely light, and it shone on a lot of thirsty people.\n\
        So the grey ones said: one light, one well. I'd shaken hands before they'd got to the end.",
    ),
    (
        CISTERN,
        "It's how deep? All the way down there, and there's more behind it? I'll have to sit down. I've been washing my face in half a cup for eleven years, \
        to be *polite*.",
    ),
    (
        WELL_LIT,
        "Nobody took the well away! I went and looked, first thing. I drank two glasses, one after the other, standing up, with the light on. I don't think I've \
        ever been so rich.",
    ),
];
pub(super) const POOL_CHILD: Lines = &[
    (
        F_ALWAYS,
        "You can swim in it, if you've got somebody to swim with. You can't *splash*. Miss Welling says that every splash is somebody's cup of tea.",
    ),
    (WELL_LIT, "WE CAN SPLASH! I asked her! She thought about it for ages, and then she did one herself!"),
];
pub(super) const SHADE_SELLER: Lines = &[
    (
        F_ALWAYS,
        "Shade! Nice cool shade, by the hour! That palm's the morning, and this one's the afternoon. Everybody goes indoors at noon and sleeps. That's why \
        it's called Nooning. I don't. I've got stock.",
    ),
    (
        WELL_LIT,
        "It's a whole new business! You get shade off that light, do you see? *Night* shade! It's got edges on it like a knife. I've sold three pieces, and one of \
        them was a cat.",
    ),
];
pub(super) const DOORSTEP_WAITER: Lines = &[
    (
        F_ALWAYS,
        "I'd sooner have the light. There. I know what we got for it, I'm drinking it. But my Sol walks home from the Reach every night, and there used to be a star \
        on the ground that he could walk to. Now I fry onions, with the window open, and he comes home by nose.",
    ),
    (
        WELL_LIT,
        "He came straight in! He didn't fall over the trough! He said, \"what, no onions?\", and I sat down on the step and laughed until I cried.",
    ),
];
pub(super) const POOL_GARDENER: Lines = &[
    (
        F_ALWAYS,
        "Dates, figs, and a sort of melon that nobody's ever owned up to. I give them a thimble each. You can hear them swallow.\n\
        That fat bud over there's a mooncup. You're wasting your time with it in the day. Come back when it's dark.",
    ),
    (WELL_LIT, "Two thimbles! She's said that I may have two! I read it out to them, and the figs stood up."),
];
pub(super) const NIGHT_WASHER: Lines = &[
    (
        F_ALWAYS,
        "I do the washing at night. It's too hot by day, it dries before you've got it out of the tub. And you meet a nicer class of person. Listen, there's a \
        fennec singing. It'll sing that again in a minute.",
    ),
    (
        WELL_LIT,
        "I can see what I'm washing! These were *red*! I've been putting them out for a white wash for eleven years. The whole town's been in pink, and nobody \
        liked to say.",
    ),
];
pub(super) const NIGHT_STROLLER: Lines = &[
    (
        F_ALWAYS,
        "We all come out when the sun's gone down. We sleep at noon, and we live at night. You'd think that we'd want a light, wouldn't you? You'd think so. I'd not say \
        it in front of the Well House.",
    ),
    (WELL_LIT, "I've walked round the pool eleven times. I keep meeting people that I've only ever known by their coughs."),
];
pub(super) const GATE_WATCHER: Lines = &[
    (
        F_ALWAYS,
        "South for the Long Sands and the sea, if you don't mind walking for a month. East for the Dry Reach, where the river was. North for the Red Stairs. \
        And that board says where the caravan's got to. It moves on every morning, so always read the bottom line as well.",
    ),
    (
        INVITED,
        "Old Tarrant's sent Mabel Tarry an invitation? A written one? With a *stamp*? You want to catch her while she's stopped. Read the board, go to where she'll be, \
        and if you're too early, have a lie down under an awning.",
    ),
    (SANDS_LIT, "The caravan was LATE! I ran and told everyone. We all stood at the gate. We'd never had to wait before. It was *exciting*."),
];

// ---------------------------------------------------------------- the Long Nap, which is the hearth
pub(super) const NAP_GUEST: Lines = &[
    (
        F_ALWAYS,
        "Don't get up at noon. I got up at noon. I went out for a paper. I came back, and I was a different colour.",
    ),
    (WELL_LIT, "I've been asleep for two days. Did I miss anything? ...Is that a *light*?"),
];
pub(super) const COOK_WAITS: Lines = &[
    (
        F_ALWAYS,
        "Tarrant, cook. Sit anywhere, but not there. That one's taken.\n\
        It's for Mabel Tarry. She said that she'd be in for her supper as soon as she had an evening. That was eleven years ago. I put it out every Tuesday, and I \
        keep it warm, and then I have it for my lunch.",
    ),
    (
        SANDS_LIT,
        "She was forty minutes late for it, and eleven years. She had two helpings. I'd got a speech ready. I said \"mind, it's hot\".",
    ),
];
pub(super) const MABEL_AT_SUPPER: Lines = &[(
    SANDS_LIT,
    "Mabel Tarry: Sit down, there's plenty. The wagons know the way. They've got nineteen lamps to look at, and Juno's got the whistle.\n\
    I go round with them for three days, and I stop here for one. It was the only way to make it come out even. I've written it into the timetable: \
    \"Tuesday. Supper. As long as it takes.\"",
)];

// ---------------------------------------------------------------- at home
pub(super) const OLD_WELL_DIGGER: Lines = &[
    (
        F_ALWAYS,
        "I helped them to dig it. They were very civil, they brought their own spades. Forty feet down, my pick went *clonk*. I said, that's not rock, that's a *tile*. \
        And they said, very politely, that it was time for tea.\n\
        By the time that I'd got back, there was water, and the hole was round. I've always wondered whose tile it was.",
    ),
    (
        CISTERN,
        "A whole CITY? I put my pick through their *ceiling*? Oh, I do hope that nobody was in.",
    ),
    (WELL_LIT, "I'd like to go down and say sorry about that tile. I've been practising. I've bought a new one."),
];
pub(super) const DIGGERS_WIFE: Lines = &[
    (
        F_ALWAYS,
        "He talks about that tile in his sleep. \"Clonk,\" he says. I've been married to a clonk for eleven years.",
    ),
    (WELL_LIT, "He slept right through! Not one clonk. I lay awake all night, waiting for it."),
];
pub(super) const NIGHT_BAKER: Lines = &[
    (
        F_ALWAYS,
        "I bake on the roof. You don't need an oven in this town, you need a *lid*. Dough goes up at eleven, and it comes down by twelve.",
    ),
    (WELL_LIT, "People have started to look at what they're eating. I've had to begin putting the currants in properly."),
];
pub(super) const SLEEPY_BOY: Lines = &[
    (
        F_ALWAYS,
        "I'm not allowed out in the hot, and I'm not allowed out in the dark. That leaves about ten minutes. I'm VERY fast.",
    ),
    (WELL_LIT, "It isn't dark any more, is it? So I'm allowed. I've checked, and she can't find anything wrong with it."),
];
pub(super) const WATER_COUNTER: Lines = &[
    (
        F_ALWAYS,
        "I keep the book. So many buckets up, and so many people. Miss Welling has me read it out to her every evening, and every evening it's the same, and she says \"for \
        now\".\n\
        She's never let the rope right down to the end. She says that you don't ask a friend how much money they've got.",
    ),
    (
        CISTERN,
        "She never knew? None of us did. You'd better go and tell her. Tell her *gently*. She's in the Well House, right at the end, over the bucket.",
    ),
    (WELL_LIT, "She's thrown the book in the pool! Not in a temper. She said that she wanted to see if it'd float."),
];

// ---------------------------------------------------------------- the Well House
pub(super) const BUCKET_BOY: Keeper = who(
    "Bucket-boy Tam",
    look::wear(look::SHORT, [0x2a2230, 0x4aa8a0, 0xc98f68, 0x4a3f3a]),
    [
        "Stand clear! They're all on ropes, two to a rope. When one goes down, the other comes up. I went up in one at breakfast, and somebody else's breakfast \
        came down. Battle?",
        "And down I go.",
        "She tells every new bucket the same thing. \"Not to the end,\" she says. I used to think that it was a story about a dragon.",
    ],
    (2500, 90),
    &[(290, 53), (309, 54), (289, 54), (315, 54), (267, 54)],
);
pub(super) const IDA_WAITS: &str = "Mind your head. Ida Welling. Warden, and I look after the rope.\n\
    You'll have come about the light. Everybody with a lantern does. It isn't here. We sold it for a well, and I'd sell it again tomorrow. Have you ever been \
    thirsty? I don't mean \"I'd like a drink\". Well, then.\n\
    A light fetches people, and people drink. I don't know how much is down there. I've never let the rope to the end. If you're so good at finding things, \
    go and find the bottom of my well. They say that there's an old city under the Dry Reach, and it must stand in *something*.";
pub(super) const WARDEN_WELLING: Keeper = who(
    "Ida Welling",
    IDA_LOOK,
    [
        "You found my bucket? From *underneath*?\n\
        ...A lake. A whole river of it, going by. And I've stood here, and counted cups.\n\
        I'll tell you what it is. When you've been thirsty, you never stop. You can stand up to your neck in it, and you still count. I made a whole town count. I told the \
        children not to splash.\n\
        I'm not sorry about the bargain. It was a good one. But I ought to have let that rope down, and I was frightened to, and I called it being careful.\n\
        So let's see what I'm like when I'm not careful. It gets hot in here at noon. You'll want to stop and drink. I always did.",
        "Well. That's the bottom, then. It wasn't so bad.",
        "I let it all the way down now, once a day. I don't need the water. I like to hear it land.",
    ],
    (6000, 89),
    &[(302, 55), (310, 55), (309, 54), (290, 56), (315, 56), (308, 56)],
);
pub(super) const ROPE_LISTENER: Lines = &[
    (
        F_ALWAYS,
        "Put your ear to the rope. No, go on. There! That's not a drip. That's a *lot* of drips. I told Ida, and she told me not to say it so loud.",
    ),
    (WELL_LIT, "You should've seen her face when it came up lit. She said \"careful, careful\", and then she stopped, and she said, \"oh, never mind\"."),
];
