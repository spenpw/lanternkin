//! Every number the save file remembers things by, in one place: story flags, and nooks.
//!
//! A flag says that something has happened, and `Game::flags` holds them all. A nook is something that can be cleared or
//! found once, like a hedge or a box in the grass, and `Game::cleared` holds those. Numbers are never reused or changed,
//! or old saves would go wrong. Take a new one from a gap, under the name of whatever it belongs to. A test checks that
//! no two clash.

/// Room in the save for flags and for nooks.
pub const N_FLAGS: usize = 512;
pub const N_NOOKS: usize = 192;

/// `NAME = 5;` names one number, and `NAME = 5, 3 of them;` the first of three.
macro_rules! registry {
    ($table:ident, $limit:ident: $($(#[$about:meta])* $owner:ident {
        $($(#[$doc:meta])* $name:ident = $first:literal $(, $count:literal of them)?;)*
    })*) => {
        $($(#[$about])* pub mod $owner {
            $($(#[$doc])* pub const $name: usize = $first;)*
        })*
        #[cfg(test)]
        pub(super) const $table: &[(&str, usize, usize)] = &[$($(
            (concat!(stringify!($owner), "::", stringify!($name)), $first, 1 $(- 1 + $count)?),
        )*)*];
    };
}

registry! { FLAGS, N_FLAGS:
    /// The first story.
    world {
        /// Each keeper of the first story, beaten: their place in `KEEPERS` is their flag.
        F_KEEPER = 0, 34 of them;
        /// Treasures, taken: use `item_flag`.
        F_ITEM = 40, 40 of them;
        F_ITEM_MORE = 100, 50 of them;
        /// Nana's light has been lit, and the first kin has joined.
        F_START = 80;
        /// The Moss, Kiln and Salt Lights burn.
        F_BEACON = 81, 3 of them;
        /// The Tallow Light burns, and the first story is over.
        F_END = 84;
        /// Never set.
        F_NONE = 90;
        /// Always set.
        F_ALWAYS = 91;
    }
    puzzle {
        /// Each room solved, then the chest.
        F_TUMBLE = 150, 4 of them;
        F_GALLERY = 154, 4 of them;
        /// Each room, then the chest and the friend.
        F_HALL = 158, 6 of them;
    }
    skills {
        /// Each skill learned.
        F_SKILL = 164, 5 of them;
        /// The sea has the middle of the causeway. Set as Marlo teaches swimming and unset at the winch, so saves from
        /// before never see it.
        F_GAP = 169;
    }
    village {
        /// Each pastime explained, and then the market.
        F_TOLD = 170, 4 of them;
        /// Each pastime's keepsake handed over.
        F_KEEPSAKE = 174, 3 of them;
        /// The player has a fishing pole.
        F_POLE = 85;
    }
    lessons {
        F_TOLD_LESSON = 177;
        F_TOLD_TUTOR = 178;
    }
    bicycle {
        /// The bicycle is the player's.
        F_BIKE = 179;
        /// Tansy has shown how to run.
        F_RUN = 180;
        /// The buns got there hot.
        F_BUNS = 181;
    }
    rekindle {
        /// The player has been told how relit lanterns work.
        F_TOLD = 182;
    }
    flame {
        /// The lantern folder has explained flames.
        F_TOLD = 183;
    }
    candlewood {
        /// The keeper has explained the wood.
        F_TOLD = 186;
        /// The keepsake for winning over all twelve has been handed over.
        F_KEEPSAKE = 187;
    }
    pairs {
        /// Each pair, beaten.
        TWINS = 184;
        NETS = 185;
        SISTERS = 188;
        FLAMES = 189;
        /// The battles at Saltspire. Goes out again after each.
        TANDEM = 255;
    }
    sound {
        /// The two who battle out on the Long Sound, beaten.
        BRYN = 256;
        RHOSWEN = 257;
    }
    deeps {
        /// The kettle found, the bell mended with it, and each of the five lamps lit. Then the Race is calm.
        KETTLE = 258;
        DIVE = 259;
        LAMP_LIT = 260, 5 of them;
        CALM = 265;
        NETTIE = 266;
    }
    quay {
        /// Lanternquay: whoever battles there, the lighthouse key, and the light itself.
        TANSY = 270;
        KEY = 271;
        PLAYER = 272;
        DECKHAND = 273;
        BIBB = 274;
        CORK = 275;
        QUART = 276;
        WARDEN = 277;
        QUAY_LIT = 278;
    }
    solmark {
        /// The Second Candle has sailed for the first time.
        CAST_OFF = 279;
        /// She lies at Dimhaven's pier just now, and so whoever she brought is in Solmark.
        ACROSS = 280;
        /// She is out at sea. Only on the first voyage: later ones take no time.
        AT_SEA = 281;
        /// The player has set foot on Solmark.
        LANDED = 282;
        /// The bill of sale at the top of the lighthouse has been read.
        BILL = 283;
        /// The coast has its light back, and a Warden to look after it.
        COAST_LIT = 284;
        /// Whoever battles there, beaten.
        MERRIN = 285;
        ULF = 286;
        GANT = 287;
        CLOVE = 288;
        MARROW = 289;
        SNUFF = 290;
        DAMP = 291;
        PAIR = 292;
        /// The rooms of the Lamplighters' Walk, solved.
        WALK = 293, 5 of them;
        /// Gaffer Tine, beaten, and so the coast's Warden.
        TINE = 298;
    }
    river {
        /// Which landing the floating town is moored at: neither for the first, and `HIGH` counts before `MID`.
        MID = 299;
        HIGH = 300;
        /// The river has its light back, on the mast of the town.
        RIVER_LIT = 301;
        /// The rooms of the Sluice House, solved.
        SLUICE = 302, 4 of them;
        /// The Warden of the river, and whoever else battles there, beaten.
        LOCKE = 306;
        FENNIMORE = 307;
        ISKRA = 308;
        OXBOWS = 309;
        GLOAM = 310;
        WEIR = 311;
        TADGE = 312;
        DREGS = 313;
        DIMMERS = 314;
        BRISA = 315;
        /// The Good Evening's log has been read.
        LOG = 316;
    }
    jungle {
        /// The jungle has its light back, at the top of the tree where all the bridges meet.
        JUNGLE_LIT = 317;
        /// The rooms of the Ropewalk, solved.
        ROPES = 318, 4 of them;
        /// The Warden of the jungle, and whoever else battles there, beaten.
        HITCH = 322;
        FERNANDA = 323;
        OLLIVANT = 324;
        SAWYERS = 325;
        TACET = 326;
        ORIEL = 327;
        BASTIAN = 328;
        VESPER = 329;
        TALLIERS = 330;
        TWINE = 331;
        /// Both sides of the contract in the Rope Office have been read.
        CONTRACT = 332;
        /// Knots looked at: on the Long Sway in the Tangle, in Overleaf, and at the far end of the Blooms.
        KNOTS = 333, 3 of them;
        /// Rolled-up bridges that have been let down, for good: in the Tangle, and in the Blooms.
        ROLLS = 336, 2 of them;
    }
    desert {
        /// The great desert has its light back, all but its town: the lamps stand along the road again.
        SANDS_LIT = 338;
        /// Nooning, the town by the pool, has a light.
        WELL_LIT = 339;
        /// The sun is off the sand, and whoever is out at night is out. Settled when nobody can see it: see `solmark::hours`.
        BY_NIGHT = 340;
        /// Where the caravan is camped: at exactly one of its four stops. Settled in the same way: see `solmark::caravan`.
        CAMPS = 341, 4 of them;
        /// The bottom of Nooning's well has been seen from below.
        CISTERN = 345;
        /// The cook in Nooning has handed over an invitation to supper, and Mabel Tarry has had it.
        INVITED = 346;
        ASKED = 347;
        /// The rooms of the Well House, and the yards of the Halfway House, solved.
        WELLS = 348, 3 of them;
        RAKED = 351, 3 of them;
        /// The two Wardens of the desert, and whoever else battles there, beaten.
        IDA = 354;
        TARRY = 355;
        DUNSTAN = 356;
        KETURAH = 357;
        PELL = 358;
        EBB = 359;
        PHYLLIDA = 360;
        LULLABY = 361;
        TAM = 362;
        COLM = 363;
        PLATELAYERS = 364;
        MURK = 365;
        JUNO = 366;
    }
    legends_a {
        AURORYX = 92;
        FATHOMAW = 93;
        BOREALISK = 94;
        ELDERGROVE = 95;
    }
    legends_b {
        THUNDRAUGHT = 96;
        CALDERON = 97;
        CHRONOCOG = 98;
        STARWARDEN = 99;
        /// Stillwick has been befriended.
        STILL = 241;
    }
    corrie {
        /// Corrie's seven bouts, in order.
        FERNWAY = 190;
        LAKE = 191;
        OVENS = 192;
        /// On the pier: a few steps from Ada, and it must not send her away.
        PIER = 193;
        /// On the Flats.
        BASKET = 194;
        LANDING = 195;
        STAIRS = 196;
        /// The letter for old saves has been shown.
        LETTER = 248;
    }
    trials_home {
        POSY = 197;
        TOBIT = 198;
        RUNA = 199;
        DUNSTAN = 200;
        NETTIE = 201;
        GWENNA = 202;
        JEM = 203;
        PERRIN = 204;
        /// The Wardens' keepsakes, in the order of `KEEPSAKES`. The last three are handed over by trials_isles.
        WHISTLE = 234;
        GLOVE = 235;
        BELL = 236;
        SCARF = 237;
        GLASS = 238;
        COAL = 239;
    }
    trials_isles {
        /// Eluned and Osk.
        ELUNED = 205, 2 of them;
        /// Ines, Roe and Fitch.
        INES = 207, 3 of them;
        /// Ragna, Ottmar and Idris.
        RAGNA = 210, 3 of them;
    }
    bushel {
        WILF = 213;
        MAGS = 214;
        ORRIN = 215;
        BODKIN = 216;
        LETTICE = 217;
        /// Wilf, the second time.
        WILF_AGAIN = 218;
        DORRIE = 219;
        CLEM = 220;
        HOBDAY = 221;
        TIBB = 225;
        SKERRY = 226;
        SPRAKE = 227;
        SKERRY_AGAIN = 228;
    }
    farwick {
        /// Mags and Orrin in the Granary.
        MAGS = 222;
        ORRIN = 223;
        /// Wilf has opened the last door.
        DOOR_OPEN = 224;
        TIBB = 229;
        SPRAKE = 230;
        ADA = 231;
        /// Wickerlorn is calm, and Farwick is lit.
        LIT = 232;
        /// Nana's reply is delivered.
        REPLY = 233;
        /// Wickerlorn has been befriended.
        FRIEND = 240;
    }
    watch {
        /// The four masters, beaten on this climb.
        MASTER = 242, 4 of them;
        /// A climb is under way.
        CLIMB = 246;
        /// The Long Watch has been won.
        WON = 247;
    }

    /// For src/story/proving.rs, which only exists in unit tests. Take these last.
    proving {
        GUARD = 249;
        RIVAL = 250;
        OATH = 251;
        LEGEND = 252;
        DAWN = 253;
        LATE = 254;
    }
}

/// Nooks, by whose map they are on.
pub mod nooks {
    #[cfg(test)]
    use super::{check, N_NOOKS};

    registry! { NOOKS, N_NOOKS:
        /// On the maps of the first story. The first forty-eight are off the road.
        world {
            AROUND = 0, 48 of them;
            /// Brambles, dark and rock across the main road.
            ROADS = 48, 4 of them;
        }
        skills {
            /// Nana's words about the first flight home.
            NANA = 52;
            /// Each Warden's lesson.
            TAUGHT = 53, 3 of them;
        }
        trials_home {
            KILN_DARK = 56;
            KILN_BOX = 57;
            LOFT_ROCK = 58;
            LOFT_BOX = 59;
        }
        trials_isles {
            YARD_HEDGE = 60;
            YARD_BOX = 61;
            STAIR_ROCK = 62;
            STAIR_BOX = 63;
        }
        bushel {
            COOPERAGE_DARK = 64;
            COOPERAGE_BOX = 65;
            CELLAR_ROCK = 66;
            CELLAR_BOX = 67;
        }
        farwick {
            GRANARY_DARK = 68;
            FARWICK_HEDGE = 69;
            FARWICK_BOX = 70;
            FARWICK_JAR = 71;
        }
        legends_a {
            SHELF_ROCK = 72;
            SHELF_BOX = 73;
            WOOD_HEDGE = 74;
            WOOD_BOX = 75;
        }
        legends_b {
            BREATH_HEDGE = 76;
            BREATH_BOX = 77;
            TEMPER_ROCK = 78;
            TEMPER_BOX = 79;
        }
        watch {
            HEDGE = 80;
            HEDGE_BOX = 81;
            DARK = 82;
            DARK_BOX = 83;
        }
        sound {
            /// On Gull Rock, on the sandbar, and out on the crag.
            GULL = 96;
            BAR = 97;
            CRAG = 98;
            PILOT = 99;
        }
        deeps {
            KELP = 100;
            COVE = 101;
            BENCH = 102;
            STORE = 103;
        }
        quay {
            BACK_OF_HEARTH = 104;
            ROCK = 105;
            PIER = 106;
            CANAL = 107;
            LODGING = 108;
            LENS = 109;
            ROW = 110;
        }
        solmark {
            SHIP = 111;
            PLINTH = 112;
            YARD = 113;
            FLOE = 114;
            WRECK = 115;
            CLIFF_ROCK = 116;
            CLIFF_BOX = 117;
            HEDGE = 118;
            HEDGE_BOX = 119;
            ISLET = 120;
            LARDER = 121;
            SHELF = 122;
            BEACH = 123;
            BANK = 124;
        }
        river {
            REEDS = 125;
            HEDGE = 126;
            HEDGE_BOX = 127;
            HOLM = 128;
            BOAT = 129;
            ROCK = 130;
            ROCK_BOX = 131;
            CHIMNEY = 132;
            MILLPOND = 133;
            HOPPER = 134;
            TERRACE = 135;
            BASIN = 136;
            HOLD = 137;
            CELLAR = 138;
        }
        jungle {
            FERNS = 139;
            CREEPER = 140;
            CREEPER_BOX = 141;
            ISLET = 142;
            BOULDER = 143;
            BOULDER_BOX = 144;
            PANTRY = 145;
            STAIRHEAD = 146;
            BALCONY = 147;
            PETAL = 148;
            POOL = 149;
            THICKET = 150;
            THICKET_BOX = 151;
            ROPE_LOFT = 152;
            FERRULE = 153;
            DOORSTEP = 154;
        }
        desert {
            HOLLOW = 155;
            /// Flowers that only open after dark.
            SANDS_BUD = 156;
            ROCKFALL = 157;
            ROCKFALL_BOX = 158;
            RIVERBED_BUD = 159;
            THORNS = 160;
            THORNS_BOX = 161;
            LAST_POOL = 162;
            NOONING_BUD = 163;
            STAIRS_BUD = 164;
            COLD_LEDGE = 165;
            LOOKOUT = 166;
            SPARE_ROOM = 167;
            TREASURY = 168;
            WELL_SHELF = 169;
            LOST_PROPERTY = 170;
        }
    }

    #[test]
    fn no_two_nooks_clash() {
        check(NOOKS, N_NOOKS);
    }
}

/// Story flag for the `i`th treasure. The first forty sit below the story flags, the rest above.
pub const fn item_flag(i: usize) -> usize {
    if i < 40 {
        world::F_ITEM + i
    } else {
        world::F_ITEM_MORE + i - 40
    }
}

/// Every number is taken once, and fits in the save.
#[cfg(test)]
fn check(table: &[(&str, usize, usize)], limit: usize) {
    let mut taken = vec![None; limit];
    for (name, first, count) in table {
        for place in &mut taken[*first..first + count] {
            assert!(place.is_none(), "{name} and {place:?} share a number");
            *place = Some(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features;
    use crate::world::maps::{Entity, MAPS};

    fn listed(table: &[(&str, usize, usize)], number: usize) -> bool {
        table.iter().any(|(_, first, count)| (*first..first + count).contains(&number))
    }

    #[test]
    fn no_two_flags_clash() {
        check(FLAGS, N_FLAGS);
    }

    #[test]
    fn whatever_the_game_uses_is_listed() {
        for feature in features::all() {
            let duels = feature.duels.iter().map(|duel| duel.flag);
            let rooms = feature.rooms.iter().map(|room| room.flag);
            let gates = feature.gates.iter().flat_map(|gate| gate.when.on.iter().chain(gate.when.off).copied());
            for flag in duels.chain(rooms).chain(gates) {
                assert!(listed(FLAGS, flag), "flag {flag} is not listed in flags.rs");
            }
        }
        for map in MAPS.iter() {
            for (_, _, ent) in map.entities {
                if let Entity::If(when, ..) = ent {
                    assert!(when.on.iter().chain(when.off).all(|flag| listed(FLAGS, *flag)), "{}", map.name);
                }
                match ent.core() {
                    Entity::Nook(nook, _) => assert!(listed(nooks::NOOKS, *nook), "nook {nook} is not listed"),
                    Entity::Item(item, ..) => assert!(listed(FLAGS, item_flag(*item)), "treasure {item}"),
                    Entity::Guardian(_, _, flag) | Entity::Fog(flag) => assert!(listed(FLAGS, *flag), "flag {flag}"),
                    _ => {}
                }
            }
        }
    }
}
