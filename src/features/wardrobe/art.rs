//! How each piece looks on the hero: shapes for the painter, shared by the figure on foot and the one on the bicycle, and
//! the lantern in their hand. Colours are numbers in `palette`.
use super::pieces::*;
use crate::engine::gfx::{mix, Canvas, Rgb, INK, RES, S};
use S::*;

const HAIR_INK: u8 = 8;
const TRIM: u8 = 5;
const CLOTH: u8 = 17;
const ACCENT: u8 = 18;
pub const FAR_LEG: u8 = 19;
const BAG_INK: u8 = 20;
const BUCKLE: u8 = 21;

/// The colours people have, `people`, with the hero's own among and after them.
pub fn palette(people: [Rgb; 17], outfit: &Outfit) -> Vec<Rgb> {
    let mut colours = people.to_vec();
    colours[HAIR_INK as usize] = outfit.colour(HAIR_COLOUR);
    colours.extend([
        outfit.colour(SCARF),
        outfit.piece(HAT).colours[1],
        mix(people[3], INK, 0.3),
        outfit.piece(BAG).colours[0],
        outfit.piece(BAG).colours[1],
    ]);
    colours
}

/// Which way the hero is seen from.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Back,
    Front,
    Right,
}
use Side::*;

/// Hair that hangs behind the body, for a head with its middle at (x, y).
pub fn hair_behind(outfit: &Outfit, side: Side, x: f32, y: f32) -> Vec<S> {
    match (outfit.0[HAIR], side) {
        (LONG, Front) => vec![E(x, y + 3.5, 5.8, 5., 0., HAIR_INK)],
        (LONG, Right) => vec![E(x - 2., y + 4., 4.4, 5., 0., HAIR_INK)],
        (CURLY, Front) => {
            vec![E(x - 4.8, y + 1.4, 2.1, 2.5, 0., HAIR_INK), E(x + 4.8, y + 1.4, 2.1, 2.5, 0., HAIR_INK)]
        }
        _ => vec![],
    }
}

/// Hair that hangs over the coat.
pub fn hair_before(outfit: &Outfit, side: Side, x: f32, y: f32) -> Vec<S> {
    let plait = |x: f32, out: f32| {
        [L(x, y + 2.4, 1.25, x + out, y + 7.4, 0.95, HAIR_INK), M(x + out * 0.8, y + 6.4, 1.3, 0.5, 0., TRIM)]
    };
    match (outfit.0[HAIR], side) {
        (LONG, Back) => vec![E(x, y + 3., 5., 4.8, 0., HAIR_INK)],
        (CURLY, Back) => vec![
            E(x - 4.2, y + 1.6, 2.2, 2.4, 0., HAIR_INK),
            E(x, y + 3., 2.6, 2.2, 0., HAIR_INK),
            E(x + 4.2, y + 1.6, 2.2, 2.4, 0., HAIR_INK),
        ],
        (CURLY, Right) => vec![E(x - 3.8, y + 2., 2.4, 2.5, 0., HAIR_INK)],
        (PLAITS, Right) => plait(x - 3.6, -0.6).to_vec(),
        (PLAITS, _) => [plait(x - 4.7, -0.5), plait(x + 4.7, 0.5)].concat(),
        _ => vec![],
    }
}

/// A scarf round the neck, and its loose end. The neck is at (x, y).
pub fn scarf(outfit: &Outfit, side: Side, x: f32, y: f32) -> Vec<S> {
    if outfit.0[SCARF] == 0 {
        return vec![];
    }
    let round = E(x, y, if side == Right { 3.2 } else { 3.7 }, 1.35, 0., CLOTH);
    let end = match side {
        Back => L(x - 1.6, y + 0.6, 0.9, x - 2., y + 4., 0.8, CLOTH),
        Front => L(x + 1.6, y + 0.6, 0.9, x + 2., y + 3.6, 0.8, CLOTH),
        Right => L(x - 2.6, y + 0.2, 0.9, x - 5.4, y + 2., 0.75, CLOTH),
    };
    vec![end, round]
}

/// The bag at the hero's side, for a figure on foot.
pub fn bag(outfit: &Outfit, side: Side, bob: f32) -> Vec<S> {
    let kind = outfit.0[BAG];
    if kind == 0 {
        return vec![];
    }
    let x = if side == Right { 10.4 } else { 7. };
    let strap = L(x + 0.6, 16.6 + bob, 0.45, if side == Right { 13. } else { 15.4 }, 12.8 + bob, 0.45, BAG_INK);
    let mut shapes = vec![strap, E(x, 17.8 + bob, 2.4, 2., 0., BAG_INK)];
    if kind == CREEL {
        shapes.extend([17.2f32, 18.6].map(|y| M(x, y + bob, 2.4, 0.25, 0., BUCKLE)));
        shapes.push(M(x, 17.8 + bob, 0.25, 2., 0., BUCKLE));
    } else {
        shapes.push(M(x + 0.3, 18.2 + bob, 0.6, 0.7, 0., BUCKLE));
    }
    shapes
}

/// Any hat but the lamplighter's, which each figure draws for itself. The middle of the head is at (x, y).
pub fn hat(outfit: &Outfit, side: Side, x: f32, y: f32) -> Vec<S> {
    let front = if side == Right { x + 0.4 } else { x };
    match outfit.0[HAT] {
        STRAW => vec![
            E(front, y - 2.3, 8.3, 1.8, 0., 0),
            E(x, y - 4.2, 4.5, 2.7, 0., 0),
            M(x, y - 3., 4.6, 0.8, 0., ACCENT),
        ],
        FLOWERS => (0..5)
            .flat_map(|i| {
                let d = i as f32 * 2.2 - 4.4;
                let flower = if i % 2 == 0 { 0 } else { ACCENT };
                let up = y - 3.9 + d * d * 0.06;
                [E(x + d, up, 1.5, 1.4, 0., flower), D(x + d, up, 0.5, 0.5, TRIM, 3)]
            })
            .collect(),
        KILN_CAP => {
            let peak = if side == Right { 3.4 } else { 0. };
            let mut shapes = vec![E(x, y - 3.7, 5.3, 2.7, 0., 0), M(x, y - 2.2, 5.3, 0.6, 0., ACCENT)];
            if side != Back {
                shapes.push(E(x + peak, y - 1.9, 4., 0.9, 0., ACCENT));
            }
            shapes
        }
        BOBBLE => vec![
            E(x, y - 6.6, 1.7, 1.3, 0., ACCENT),
            E(x, y - 3.4, 5.5, 3.1, 0., 0),
            L(x - 4.6, y - 1.9, 0.9, x + 4.6, y - 1.9, 0.9, ACCENT),
        ],
        SOUWESTER => vec![
            E(if side == Right { x - 1.4 } else { x }, y - 1.9, 7., 1.7, if side == Right { -10. } else { 0. }, 0),
            E(x, y - 4., 5., 3., 0., 0),
            M(x, y - 2.8, 5., 0.4, 0., ACCENT),
        ],
        BERET => vec![
            E(x - 0.3, y - 6.5, 0.7, 0.9, 0., ACCENT),
            E(x - 1., y - 4.1, 6.1, 2.4, -7., 0),
            M(x, y - 2.4, 5., 0.5, 0., ACCENT),
        ],
        STARGAZER => vec![
            L(x, y - 3.4, 4.2, x + 0.8, y - 6.8, 1., 0),
            E(front, y - 2.2, 7.6, 1.6, 0., 0),
            M(x, y - 3.2, 4.4, 0.6, 0., ACCENT),
            D(x - 1.4, y - 4.8, 0.6, 0.6, ACCENT, 3),
            D(x + 1.6, y - 5.6, 0.5, 0.5, ACCENT, 3),
        ],
        ANGLER => vec![
            E(front, y - 2.1, 6.6, 1.5, 0., 0),
            E(x, y - 3.9, 4.6, 2.7, 0., 0),
            M(x, y - 2.8, 4.7, 0.5, 0., TRIM),
            L(x + 3.2, y - 3.4, 0.6, x + 4.6, y - 6.6, 0.4, ACCENT),
        ],
        CROWN => {
            let mut shapes: Vec<S> =
                [-3.6f32, 0., 3.6].map(|d| L(x + d, y - 3.4, 1.2, x + d * 1.1, y - 6.6, 0.4, 0)).to_vec();
            shapes.push(L(x - 4.2, y - 3.1, 1., x + 4.2, y - 3.1, 1., 0));
            shapes.extend([-3.6f32, 0., 3.6].map(|d| D(x + d, y - 3.2, 0.6, 0.6, ACCENT, 3)));
            shapes
        }
        _ => vec![],
    }
}

/// The lantern in the hero's hand, with its light. The place is in units from the corner of their tile.
pub fn lantern(c: &mut Canvas, outfit: &Outfit, (x, y): (i32, i32)) {
    let [glass, heart] = outfit.piece(LANTERN).colours;
    let kind = outfit.0[LANTERN];
    let light = if kind == 0 { 0xffe08a } else { mix(glass, 0xffffff, 0.2) };
    c.ellipse(x + 1, y + 2, 6, 6, light, 0.25);
    let (x, y) = (x * RES - 1, y * RES);
    match kind {
        JAR => {
            c.rounded(x - 2, y - 1, 12, 12, 4, INK);
            c.fine(x, y - 4, 8, 4, INK);
            c.fine(x + 1, y - 3, 6, 2, 0xb8bccb);
            c.fine(x, y + 1, 8, 8, glass);
            c.fine(x + 1, y + 5, 3, 3, heart);
            c.fine(x + 5, y + 3, 2, 2, heart);
        }
        GLOBE | FLOAT => {
            c.fine(x + 1, y - 4, 6, 3, INK);
            c.rounded(x - 2, y - 2, 12, 13, 6, INK);
            c.rounded(x - 1, y - 1, 10, 11, 5, glass);
            c.fine(x + 2, y + 2, 4, 5, heart);
            if kind == FLOAT {
                c.fine(x, y + 2, 8, 1, 0x5a4a40);
                c.fine(x, y + 7, 8, 1, 0x5a4a40);
                c.fine(x + 4, y - 1, 1, 11, 0x5a4a40);
            }
        }
        STAR => {
            for (edge, colour) in [(1, INK), (0, glass)] {
                for row in 0..13i32 {
                    // Two triangles, one up and one down.
                    let up = if row < 10 { row * 6 / 9 } else { -1 };
                    let down = if row >= 3 { (12 - row) * 6 / 9 } else { -1 };
                    let half = up.max(down) + edge;
                    c.fine(x + 4 - half, y - 2 + row, half * 2 + 1, 1 + edge, colour);
                }
            }
            c.fine(x + 2, y + 2, 5, 5, heart);
        }
        _ => {
            c.rounded(x - 1, y - 1, 10, 12, 3, INK);
            c.fine(x + 1, y - 4, 6, 3, INK);
            c.fine(x + 1, y + 1, 6, 8, glass);
            c.fine(x + 2, y + 2, 4, 6, heart);
        }
    }
}

/// A looking-glass on the lodge wall.
pub fn mirror(c: &mut Canvas, t: i32) {
    c.ellipse(8, 14, 6, 2, INK, 0.25);
    c.rounded(5, -17, 23, 45, 9, INK);
    c.rounded(7, -15, 19, 41, 8, 0xb0825a);
    c.rounded(10, -12, 13, 35, 6, 0x9ac8e0);
    c.rounded(11, -11, 6, 30, 3, 0xc4e4f0);
    let shine = t / 6 % 60;
    if shine < 20 {
        c.fine(12, -8 + shine, 9, 2, 0xffffff);
    }
}
