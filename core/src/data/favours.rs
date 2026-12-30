//! Favours people ask for, and what they give in return.
use super::*;
use Ty::*;

pub enum Goal {
    Bring(usize, i32),
    Befriend(u16),
    Friends(usize),
    Defeat(Ty, i32),
    Blaze(i32),
}

pub enum Prize {
    Item(usize, i32),
    Charm(u8),
}

pub struct Quest {
    pub name: &'static str,
    pub place: &'static str,
    pub ask: &'static str,
    pub goal: Goal,
    pub done: &'static str,
    pub prize: Prize,
    pub coins: i32,
}

pub const QUESTS: &[Quest] = &[
    Quest {
        name: "Thistle Tea",
        place: "Fernway",
        ask: "My tea has gone weak as rain. Would you bring me 4 Petals? Moss and Glow kin leave them behind.",
        goal: Goal::Bring(0, 4),
        done: "Oh, that's a proper brew! Here, take some honey for the road.",
        prize: Prize::Item(HONEY, 3),
        coins: 60,
    },
    Quest {
        name: "Night Light",
        place: "Mossmere",
        ask: "My little one can't sleep without a night light. Befriend a Dimlet and show us how you did it?",
        goal: Goal::Befriend(14),
        done: "Look at it snuggle in! You must take this knot. I tied it while I waited.",
        prize: Prize::Charm(FOCUS_KNOT),
        coins: 80,
    },
    Quest {
        name: "Stone Practice",
        place: "Kilnrow",
        ask: "I grind blades, but there's no challenge left. Best 6 Stone kin, then tell me about it.",
        goal: Goal::Defeat(Stone, 6),
        done: "Six! I can hear it in your voice. Take my second-best whetstone.",
        prize: Prize::Charm(WHETSTONE),
        coins: 120,
    },
    Quest {
        name: "Cold Ovens",
        place: "Kilnrow",
        ask: "The bakery ovens keep dying. 6 Cinders would see us through the week.",
        goal: Goal::Bring(1, 6),
        done: "Feel that heat! This stone's been in the oven forty years. It never cools now.",
        prize: Prize::Charm(WARM_STONE),
        coins: 100,
    },
    Quest {
        name: "Ten Friends",
        place: "Mossmere Hearth",
        ask: "I keep a guest book for kin. Befriend 10 different kinds and I'll put you on the first page.",
        goal: Goal::Friends(10),
        done: "Ten names, ten pawprints. These lanterns are for the next ten.",
        prize: Prize::Item(BRIGHT, 5),
        coins: 150,
    },
    Quest {
        name: "Storm Study",
        place: "Gullstep Shore",
        ask: "I'm charting how storms move. Best 5 Spark kin so I can watch the sky while you do.",
        goal: Goal::Defeat(Spark, 5),
        done: "Marvellous readings! Take my spare vane. The weather will listen to you now.",
        prize: Prize::Charm(VANE),
        coins: 160,
    },
    Quest {
        name: "Growing Up",
        place: "Saltspire",
        ask: "I paint kin at the moment they blaze up. Help 3 of yours do it and describe each one to me.",
        goal: Goal::Blaze(3),
        done: "Hold still, I'm getting the last one down... There. This locket held my first sketch.",
        prize: Prize::Charm(LOCKET),
        coins: 200,
    },
    Quest {
        name: "The Lost Lamb",
        place: "Whisperwood",
        ask: "One of my flock walked into a cloud and never walked out. If you befriend a Drizzlamb, I'll know it's \
            safe.",
        goal: Goal::Befriend(28),
        done: "That's her! She likes you better. That's all right. Take my coat button to remember us.",
        prize: Prize::Charm(OAK_BUTTON),
        coins: 120,
    },
    Quest {
        name: "Echoes Below",
        place: "Sunken Vault",
        ask: "The shadows down here repeat everything I say. Best 8 Gloom kin and maybe I'll get some peace.",
        goal: Goal::Defeat(Gloom, 8),
        done: "...Hello? Hello! No echo! Here, I chipped this off the ceiling.",
        prize: Prize::Charm(PRISM),
        coins: 300,
    },
    Quest {
        name: "Island Naturalist",
        place: "Wickhollow",
        ask: "My life's work is a book of every kin on Tarnholm. I've drawn four. Could you befriend 30 kinds?",
        goal: Goal::Friends(30),
        done: "Thirty! I shall need a bigger book. This wick has never once gone out. It's yours.",
        prize: Prize::Charm(LAST_WICK),
        coins: 800,
    },
    // Favours in Solmark. The feat for doing everybody's favours only counts the ones at home, above.
    Quest {
        name: "Sleepy Heads",
        place: "Dimhaven",
        ask: "My brother says there's a fish down there in a nightcap. I say he's been on that pier too long. Befriend a \
            Nightcapelin, would you, and settle it?",
        goal: Goal::Befriend(278),
        done: "It's *yawning*! He was right. I'll have to be nice to him for a week. Have this, I dredged it up with the pots.",
        prize: Prize::Charm(LOCKET),
        coins: 900,
    },
    Quest {
        name: "No Name Given",
        place: "The Sedgeways",
        ask: "I'm writing down every bird on this river. There's a tall one in a grey cloak, and when I ask its name it looks at \
            the horizon. Befriend a Heronymous and see if it'll tell you.",
        goal: Goal::Befriend(285),
        done: "It told you NOTHING? Marvellous. I'll put it down as \"anonymous\". It nodded at that. Take this, for your trouble.",
        prize: Prize::Charm(PRISM),
        coins: 1200,
    },
    Quest {
        name: "Shipshape",
        place: "Little Raftering",
        ask: "Every spring the town gets a new coat of shell-lime, or the worms have it. I'm 8 Shells short. Tide and Gale kin \
            leave them behind.",
        goal: Goal::Bring(2, 8),
        done: "That's the whole north side done! Sixty-one boats, and not one worm. Here, everybody chipped in.",
        prize: Prize::Item(BRIGHT, 10),
        coins: 1500,
    },
    Quest {
        name: "Somebody to Hug",
        place: "The Tangle",
        ask: "My gran says there's a kin in here that hugs you, and won't let go until you feel better. I've had a very long week. \
            Befriend an Embracelet, and let it have a look at me?",
        goal: Goal::Befriend(291),
        done: "Oh. Oh, that's... no, leave it. Five more minutes. You can take what you like out of my bag.",
        prize: Prize::Charm(OAK_BUTTON),
        coins: 1300,
    },
    Quest {
        name: "Something to Throw",
        place: "Overleaf",
        ask: "There's a wedding on the south bridge on Saturday, and nothing to throw but the hats. 10 Petals would do it. Moss and Glow \
            kin leave them behind.",
        goal: Goal::Bring(0, 10),
        done: "Ten! They'll be coming down on the Tangle for a week. People will think it's snowing. Have some cake, it's early cake.",
        prize: Prize::Item(BRIGHT, 10),
        coins: 1600,
    },
    Quest {
        name: "The One That Looks Back",
        place: "The Blooms",
        ask: "I've painted every flower in this place. Then on Tuesday one of them was painting ME. It had a hat on. Befriend an Orchidden, \
            and ask if I may see the picture?",
        goal: Goal::Befriend(299),
        done: "It's very good. It's done my nose just as it is. I shall have to be much more careful with other people's. Here, with my thanks.",
        prize: Prize::Charm(VANE),
        coins: 1500,
    },
    Quest {
        name: "One Post Too Many",
        place: "The Long Sands",
        ask: "There are nineteen posts on this road. I count them every day. This morning there were twenty, and when I turned round the last one had \
            *ducked*. Befriend a Meekat, would you, and ask if it's been standing behind me?",
        goal: Goal::Befriend(303),
        done: "It was standing guard over ME? All this time? ...Nobody's ever stood guard over me. Here. I feel two inches taller.",
        prize: Prize::Charm(SWIFT_BELL),
        coins: 1700,
    },
    Quest {
        name: "Round the Edge",
        place: "Nooning",
        ask: "I'm laying a picture all the way round the pool, in small stones, like the ones that the old people did. I'm 12 Shards short of a sky. Stone and \
            Gloom kin leave them behind.",
        goal: Goal::Bring(3, 12),
        done: "Twelve! Then there's enough for a night with *stars* in it. I'm putting you in the corner, with your lantern. You'll be six stones high.",
        prize: Prize::Item(BRIGHT, 12),
        coins: 1800,
    },
    Quest {
        name: "Refreshments",
        place: "The Red Stairs",
        ask: "I run the station buffet. There's cheese, there's cake, and by ten in the morning it's all one thing. They say there's a cold sort of mouse that only \
            comes out after dark. Befriend a Chinchilly, and ask it to come and sit by the butter?",
        goal: Goal::Befriend(316),
        done: "Look at that! The butter's got *edges*! And it doesn't mind at all, it's gone to sleep in the salad. First passenger gets a free tea. That's you.",
        prize: Prize::Charm(WARM_STONE),
        coins: 1900,
    },
];
