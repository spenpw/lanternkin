//! The battle rules live in the core, for every edition. What is tested here needs the font or the story.
pub use lanternkin_core::battle::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::*;
    /// Level with their foes and far from the next level, so xp is exactly what was earned.
    fn trio() -> Battle { Battle::new(&crate::story::DELUXE, Foe::Keeper(8), vec![Kin::new(0, 40), Kin::new(2, 40), Kin::new(4, 40)], vec![Kin::new(6, 40), Kin::new(8, 40)]) }
    fn beat(b: &mut Battle) -> Vec<i32> {
        let old: Vec<i32> = b.mine.iter().map(|k| k.xp).collect();
        b.steps.clear();
        b.kin_mut(1).hp = 0;
        b.settle();
        b.mine.iter().zip(old).map(|(k, x)| k.xp - x).collect()
    }
    fn said(b: &Battle) -> Vec<String> { b.steps.iter().filter_map(|s| if let Step::Say(t) = s { t.contains("glow").then(|| t.clone()) } else { None }).collect() }

    #[test]
    fn glow_goes_to_those_who_faced_each_foe() {
        // Alone: full for the one out, half for reserves, and everyone is told.
        let mut b = trio();
        assert_eq!(beat(&mut b), [375, 187, 187]);
        assert_eq!(said(&b), ["Cobbin gained 375 glow.", "Crickle and Tuffet gained 187 glow each."]);
        // The one still out faces the next foe too; a switch adds the newcomer.
        b.enter(0, 1);
        assert_eq!(beat(&mut b), [375, 375, 187]);

        // The keeper swaps before and after my switch, so each foe was faced by different kin.
        let mut b = trio();
        b.enter(1, 1); // Cobbin has faced both
        b.enter(0, 1); // Crickle only the second
        b.enter(0, 2); // Tuffet only the second
        b.mine[2].hp = 0;
        b.enter(0, 1);
        assert_eq!(beat(&mut b), [375, 375, 0]); // Tuffet guttered out; the first foe returns to face Crickle
        assert_eq!(b.side[1].at, 0);
        assert_eq!(beat(&mut b), [375, 375, 0]);

        // Someone who only faced the foe that is still standing gets a reserve's share for the other.
        let mut b = trio();
        b.enter(0, 1);
        b.enter(1, 1);
        b.enter(0, 2);
        assert_eq!(beat(&mut b), [187, 375, 375]);
        assert_eq!(beat(&mut b), [375, 375, 375]);
    }

    #[test]
    fn glow_respects_lockets_the_level_cap_and_fallen_kin() {
        let mut b = trio();
        b.mine[1].charm = LOCKET;
        b.mine[2].lvl = MAX_LVL;
        assert_eq!(beat(&mut b), [375, 280, 0]);
        assert_eq!(said(&b), ["Cobbin gained 375 glow.", "Crickle gained 280 glow."]);
        // Both fall at once: no glow for the fallen, and it hasn't faced whoever comes next.
        let mut b = trio();
        b.mine[0].hp = 0;
        assert_eq!(beat(&mut b), [0, 187, 187]);
        assert!(b.need_swap && !b.fought[1][0]);
    }

    #[test]
    fn glow_slows_down_when_ahead_and_speeds_up_when_behind() {
        assert_eq!([(20, 20), (21, 20), (22, 20), (30, 20), (19, 20), (16, 20), (14, 20), (5, 20), (2, 50)].map(|(f, m)| glow_pct(f, m, false)), [100, 115, 130, 130, 85, 40, 10, 10, 10]);
        assert_eq!([(20, 20), (22, 20), (19, 20), (18, 20), (5, 20)].map(|(f, m)| glow_pct(f, m, true)), [100, 130, 85, 70, 70]);
        // The same foe: a kin ten levels above it, one level with it, and one far below.
        let mut b = Battle::new(&crate::story::DELUXE, Foe::Keeper(8), vec![Kin::new(0, 30), Kin::new(2, 20), Kin::new(4, 19)], vec![Kin::new(6, 20), Kin::new(8, 20)]);
        for k in &mut b.mine { k.xp = -9999; }
        assert_eq!(beat(&mut b), [19, 97, 111]);
        // Wild kin are worth meeting at any level.
        let mut b = Battle::new(&crate::story::DELUXE, Foe::Wild, vec![Kin::new(0, 49)], vec![Kin::new(6, 2)]);
        assert_eq!(beat(&mut b), [15]);
    }

    /// The message box shows three lines.
    #[test]
    fn a_full_party_of_long_names_fits_the_message_box() {
        let widest = (0..SPECIES.len()).max_by_key(|&i| crate::gfx::text_w(SPECIES[i].name)).unwrap() as u16;
        let mut b = Battle::new(&crate::story::DELUXE, Foe::Trial(9), vec![Kin::new(widest, 49); 6], vec![Kin::new(6, 50)]);
        beat(&mut b);
        for t in said(&b) { assert!(crate::gfx::wrap(&t, 296).len() <= 3, "{t}"); }
    }
}
