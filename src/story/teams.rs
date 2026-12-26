//! Teams that follow the player: who started with whom, and levels for those who arrive late.
use super::Duel;
use crate::data::SPECIES;
use crate::game::Game;

// ---------------------------------------------------------------- teams
/// The kin the player set out with: 0, 2 or 4.
pub fn first_kin(g: &Game) -> u16 {
    g.story.first.unwrap_or(0)
}

/// The one of Nana's three with the edge over yours.
pub fn edge_kin(first: u16) -> u16 {
    match first {
        0 => 4,
        2 => 0,
        _ => 2,
    }
}

/// The one that stayed by the hearth.
pub fn third_kin(first: u16) -> u16 {
    match first {
        0 => 2,
        2 => 4,
        _ => 0,
    }
}

/// The form a kin has grown into by this level.
pub fn grown(mut kind: u16, level: u8) -> u16 {
    while let Some((l, to)) = SPECIES[kind as usize].evo {
        if level < l {
            break;
        }
        kind = to;
    }
    kind
}

/// Levels for someone who arrives late: two below the player's second-strongest kin if that is more than written, but
/// no higher than 46.
pub fn late(team: &mut [(u16, u8)], party: impl Iterator<Item = u8>) {
    let mut l: Vec<u8> = party.collect();
    l.sort_unstable_by(|a, b| b.cmp(a));
    let Some(&second) = l.get(1).or(l.first()) else { return };
    let least = second.saturating_sub(2).min(46);
    for k in team {
        if k.1 < least {
            *k = (grown(k.0, least), least);
        }
    }
}

impl Duel {
    /// Their team for this player, before the difficulty setting.
    pub fn line_up(&self, g: &Game) -> Vec<(u16, u8)> {
        let mut t = self.team.map_or_else(|| self.who.team.to_vec(), |f| f(g));
        if self.late {
            late(&mut t, g.party.iter().map(|k| k.level));
        }
        t
    }
}

/// The first kin of a save from before the game remembered it. The three can also be met in the wild late in the game,
/// so if several have been befriended, the furthest along is the likeliest.
pub(crate) fn guess_first(g: &Game) -> Option<u16> {
    let best = |f: u16| {
        g.party
            .iter()
            .chain(&g.lodge)
            .filter(|k| k.kind == f || k.kind == f + 1)
            .map(|k| k.level as i32 + 1)
            .max()
            .unwrap_or(0)
    };
    [0u16, 2, 4].into_iter().filter(|f| g.friend[*f as usize]).max_by_key(|f| (best(*f), -(*f as i32)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latecomers_meet_stronger_teams() {
        let raise = |party: &[u8], mut team: Vec<(u16, u8)>| {
            late(&mut team, party.iter().copied());
            team
        };
        // on time: hardly a difference
        assert_eq!(raise(&[14, 13, 9], vec![(4, 12), (6, 10)]), [(4, 12), (6, 11)]);
        // the second-strongest counts, and Tuffet has grown
        assert_eq!(raise(&[40, 30, 9], vec![(4, 12), (6, 29)]), [(5, 28), (6, 29)]);
        // never above 46, never below what is written
        assert_eq!(raise(&[50, 50], vec![(4, 12), (5, 48)]), [(5, 46), (5, 48)]);
        assert_eq!(raise(&[20], vec![(4, 12)]), [(5, 18)]);
        assert_eq!([0, 2, 4].map(|f| (edge_kin(f), third_kin(f))), [(4, 2), (0, 4), (2, 0)]);
        // The edge is a real one: Corrie's pick is strong against yours, and yours isn't against it.
        for f in [0u16, 2, 4] {
            let (you, me) = (&SPECIES[f as usize], &SPECIES[edge_kin(f) as usize]);
            assert!(you.takes(me.ty) > 1.0 && me.takes(you.ty) <= 1.0, "{} against {}", me.name, you.name);
        }
    }
}
