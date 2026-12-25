//! How people look: four colours for the one figure everybody shares.

/// Overworld costume: hat/hair, coat, skin, trousers. The top byte of the first says how hair and hat are cut.
pub type Look = [u32; 4];

pub mod look {
    use super::Look;
    pub const HERO: Look = [0x3d4f8f, 0xe0a030, 0xf2c69c, 0x4a3f66];
    pub const ELDER: Look = [0xe8e4f0, 0x7a5fa0, 0xe0b08a, 0x4a3f66];
    pub const MOSS: Look = [0x7a4a30, 0x4f9a58, 0xc98f68, 0x4a4a3a];
    pub const MINER: Look = [0xf0c040, 0x9a5a48, 0xd8a078, 0x3f3f55];
    pub const SAILOR: Look = [0xf4f4f4, 0x3f7fc0, 0x9a6a4a, 0x2f3f66];
    pub const ROSE: Look = [0xb04a3a, 0xe87f9a, 0xf4cda8, 0x6a4a70];
    pub const INDIGO: Look = [0x2a2448, 0x5f6fc0, 0x7a5038, 0x3a3560];
    pub const KEEPER: Look = [0xd8b060, 0x3f8f8a, 0xe8b890, 0x5a4a40];

    // Cuts for new people: `look::wear(look::BUN, [hair, coat, skin, trousers])`. SHORT is plain short hair.
    pub const SHORT: u32 = 0;
    pub const CAP: u32 = 1;
    pub const HARD: u32 = 2;
    pub const HOOD: u32 = 3;
    pub const LONG: u32 = 4;
    pub const BUN: u32 = 5;
    pub(crate) const PINT: u32 = 6;
    const RED: u32 = 7;
    const SEA: u32 = 8;
    const MUSTARD: u32 = 9;
    pub(crate) const ADA_CUT: u32 = 10;
    pub(crate) const SATCHEL: u32 = 11;
    pub(crate) const SATCHEL_BASKET: u32 = 12;
    pub const fn wear(cut: u32, l: Look) -> Look {
        [l[0] & 0xffffff | cut << 24, l[1], l[2], l[3]]
    }

    /// A look's cut and its plain colours.
    pub(crate) fn cut(look: Look) -> (u32, Look) {
        let old = match look {
            SAILOR => CAP,
            MINER => HARD,
            INDIGO => HOOD,
            ROSE => LONG,
            ELDER => BUN,
            _ => look[0] >> 24,
        };
        (old, [look[0] & 0xffffff, look[1], look[2], look[3]])
    }

    /// The coloured band on a Peck's basket.
    pub(crate) fn band(cut: u32) -> Option<u32> {
        match cut {
            RED => Some(0xc8453c),
            SEA => Some(0x3f86b8),
            MUSTARD => Some(0xe0b030),
            _ => None,
        }
    }

    // The Bushel. A Pint's hair is hidden, so vary skin with `pint`.
    const SACKING: u32 = 0x8a7a58;
    pub const fn pint(skin: u32) -> Look {
        wear(PINT, [0x6a4a34, SACKING, skin, 0x3a3444])
    }

    pub const TIBB: Look = wear(RED, [0x5a5a66, SACKING, 0xf0c8a4, 0x3a3444]);
    pub const SKERRY: Look = wear(SEA, [0x2f2a3a, SACKING, 0x9a6a4a, 0x2f3f55]);
    pub const SPRAKE: Look = wear(MUSTARD, [0x9a4a2a, SACKING, 0xe8b890, 0x3a3444]);
    pub const ADA: Look = wear(ADA_CUT, [0xa6a4b0, 0x6f3f68, 0xe6b894, 0x4a3f56]);
    pub const CORRIE: Look = wear(SATCHEL, [0xd9b878, 0x4f8f5c, 0xf2c8a0, 0x54463c]);
    pub const CORRIE_BASKET: Look = wear(SATCHEL_BASKET, [0xd9b878, 0x4f8f5c, 0xf2c8a0, 0x54463c]);
}
