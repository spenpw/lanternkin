//! The berries: how long each takes, what it does for a kin, and what it looks like in the ground.
use crate::data::{Status, TEMPERS};
use crate::engine::gfx::*;
use crate::features::friendship;
use crate::kin::Kin;
use crate::world::maps::{F_BEACON, F_END};

pub(super) const N: usize = 5;

pub(super) struct Berry {
    pub name: &'static str,
    pub many: &'static str,
    pub about: &'static str,
    /// Steps from planting to ripe, by day. At night they grow twice as fast.
    pub takes: i32,
    /// Linnet has it once this has happened.
    pub from: usize,
    pub tint: Rgb,
    /// What it does. None if it would do nothing just now, and then it isn't eaten.
    pub feed: fn(&mut Kin) -> Option<&'static str>,
}

/// Saves know them by their place here, so new ones go at the end.
pub(super) static BERRIES: [Berry; N] = [
    Berry {
        name: "Dewberry",
        many: "Dewberries",
        about: "Restores all of a kin's HP.",
        takes: 500,
        from: F_BEACON,
        tint: 0x78c8f0,
        feed: |kin| {
            (kin.alive() && kin.hp < kin.max_hp()).then(|| {
                kin.hp = kin.max_hp();
                "is as good as new, and rather blue around the mouth."
            })
        },
    },
    Berry {
        name: "Mintberry",
        many: "Mintberries",
        about: "Cures scorch, chill, snooze and daze, and restores half of a kin's HP.",
        takes: 450,
        from: F_BEACON,
        tint: 0x80e0a0,
        feed: |kin| {
            (kin.alive() && kin.status != Status::Fine).then(|| {
                kin.status = Status::Fine;
                kin.hp = (kin.hp + kin.max_hp() / 2).min(kin.max_hp());
                "sneezes twice, and feels much better."
            })
        },
    },
    Berry {
        name: "Emberberry",
        many: "Emberberries",
        about: "Rekindles a guttered kin, with all its HP.",
        takes: 800,
        from: F_BEACON + 1,
        tint: 0xff8a4a,
        feed: |kin| {
            (!kin.alive()).then(|| {
                kin.heal_full();
                "jumps up as if nothing had happened!"
            })
        },
    },
    Berry {
        name: "Heartberry",
        many: "Heartberries",
        about: "So sweet that a kin grows a good deal fonder of whoever brought it.",
        takes: 900,
        from: F_BEACON + 2,
        tint: 0xf87898,
        feed: |kin| {
            (kin.bond < friendship::MOST).then(|| {
                friendship::warm(kin, 20);
                "eats it slowly, with its eyes shut, and then looks at you for quite a while."
            })
        },
    },
    Berry {
        name: "Moodberry",
        many: "Moodberries",
        about: "Gives a kin the next temper in the book. Nobody knows why.",
        takes: 1200,
        from: F_END,
        tint: 0xb890f8,
        feed: |kin| {
            kin.temper = (kin.temper + 1) % TEMPERS.len() as u8;
            kin.hp = kin.hp.min(kin.max_hp());
            Some("blinks, as if it had just thought of something.")
        },
    },
];

/// What can be seen of a plant.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stage {
    Sprout,
    Leaves,
    Flower,
    Ripe,
}

pub(super) fn stage(kind: usize, grown: i32) -> Stage {
    match grown * 4 / BERRIES[kind].takes {
        ..=0 => Stage::Sprout,
        1..=2 => Stage::Leaves,
        3 => Stage::Flower,
        _ => Stage::Ripe,
    }
}

const SOIL: Rgb = 0x6a4636;
const GREEN: Rgb = 0x4f9a58;

/// A bed of soil with a stone edge.
pub(super) fn draw_bed(c: &mut Canvas) {
    c.ellipse(8, 14, 9, 3, INK, 0.25);
    c.rounded(-2, 6, 36, 26, 8, INK);
    c.rounded(0, 8, 32, 22, 6, 0xa89ea6);
    c.rounded(4, 10, 24, 17, 5, mix(SOIL, INK, 0.45));
    c.rounded(4, 12, 24, 15, 5, SOIL);
    for (x, y) in [(5, 8), (9, 7), (11, 11), (6, 12), (8, 10)] {
        c.rect(x, y, 1, 1, ramp(SOIL, 3));
    }
}

pub(super) fn draw_berry(c: &mut Canvas, x: i32, y: i32, r: i32, tint: Rgb) {
    c.ellipse(x, y, r + 1, r + 1, mix(tint, INK, 0.65), 1.0);
    c.ellipse(x, y, r, r, tint, 1.0);
    c.ellipse(x - r / 3, y - r / 3, (r / 3).max(1), (r / 3).max(1), 0xffffff, 0.75);
}

pub(super) fn draw_plant(c: &mut Canvas, kind: usize, stage: Stage, t: i32) {
    let tint = BERRIES[kind].tint;
    let sway = ((t as f32 * 0.03 + kind as f32).sin() * 0.9).round() as i32;
    let leaf = |c: &mut Canvas, x: i32, y: i32, rx: i32, ry: i32| {
        c.ellipse(x, y, rx + 1, ry + 1, mix(GREEN, INK, 0.65), 1.0);
        c.ellipse(x, y, rx, ry, GREEN, 1.0);
        c.ellipse(x - 1, y - 1, (rx - 1).max(1), (ry - 1).max(1), ramp(GREEN, 3), 0.8);
    };
    if stage == Stage::Sprout {
        c.rect(8, 6, 1, 4, GREEN);
        leaf(c, 6, 6, 2, 1);
        leaf(c, 10, 5, 2, 1);
        return;
    }
    c.rect(7, 4, 2, 6, mix(GREEN, INK, 0.4));
    leaf(c, 3 + sway / 2, 5, 4, 3);
    leaf(c, 13 + sway / 2, 5, 4, 3);
    leaf(c, 8 + sway, 1, 5, 4);
    for (i, (x, y)) in [(3, 4), (13, 5), (8 + sway, -1), (8, 7)].into_iter().enumerate() {
        match stage {
            Stage::Flower => {
                c.ellipse(x, y, 2, 2, mix(tint, 0xffffff, 0.6), 1.0);
                c.rect(x, y, 1, 1, 0xffd060);
            }
            Stage::Ripe => draw_berry(c, x, y + ((t / 24 + i as i32) % 2), 2, tint),
            _ => {}
        }
    }
}
