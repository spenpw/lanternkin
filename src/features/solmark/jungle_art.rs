//! What stands about in Solmark's jungle: flowers taller than houses, the great tree over Overleaf, knots, bridges that
//! hang rolled up, a dune that has walked too far, and what's in the Rope Office and the Ropewalk.
use super::river_art::leaf;
use super::{art::all, jungle::roll_here};
use crate::engine::gfx::*;
use crate::flags::jungle::*;
use crate::game::{Figure, Game};
use crate::world::maps::*;
use crate::world::tiles::{hash, T};

const WOOD: Rgb = 0x9a6a48;
const DARK_WOOD: Rgb = 0x6d4633;
const PALE_WOOD: Rgb = 0xd0a070;
const BRASS: Rgb = 0xc89a48;
const ROPE_LIGHT: Rgb = 0xe0c080;
const ROPE_DARK: Rgb = 0xa87a48;
const SAND: Rgb = 0xecc888;
const PAPER: Rgb = 0xf4ecd8;
/// Lamplight has hardly any blue in it: the night has plenty.
const WARM: Rgb = 0xffa830;
/// Leaves in shade, in the open, and with the light through them.
const LEAVES: [Rgb; 3] = [0x2f7446, 0x3f8f4a, 0x5fae50];

/// The left tile of the great tree's foot in Overleaf. It is three tiles wide, and there's only a drop behind it.
const TREE: (i32, i32) = (22, 13);
/// Where the jam jar hangs, in real pixels from there.
const JAR: (i32, i32) = (92, -44);

pub(super) fn landmarks(g: &Game, figures: &mut Vec<Figure>) {
    if g.map == OVERLEAF {
        let lit = g.flags[JUNGLE_LIT];
        figures.push(Figure::own(TREE.0, TREE.1, move |g, t| great_tree(&mut g.canvas, lit, t)));
    }
}

/// The one lamp, always, and at night the hearts of the great flowers.
pub(super) fn lights(g: &Game, c: &mut Canvas, t: i32) {
    if !g.flags[JUNGLE_LIT] {
        return;
    }
    let breath = ((t as f32 * 0.05).sin() * 2.0) as i32;
    let dark = g.shade().is_some();
    if g.map == OVERLEAF {
        let (x, y) = (TREE.0 * T + JAR.0 / RES, TREE.1 * T + JAR.1 / RES + 6);
        c.glow(x, y, if dark { 150 } else { 60 } + breath, WARM, 0.9);
    }
    if dark && [TANGLE, BLOOMS].contains(&g.map) {
        for (x, y) in all(g, 'Z') {
            c.glow(x * T + 8, y * T - 26, 34 + breath, 0xffb060, 0.7);
        }
    }
}

// ---------------------------------------------------------------- out of doors

/// The lower left tile of the Swallowed House, which is six tiles wide.
const SWALLOWED_WALL: (i32, i32) = (5, 8);

/// Creepers all over the last house that stood alone. The door is left clear.
pub(super) fn overgrown(g: &Game, figures: &mut Vec<Figure>) {
    if g.map == TANGLE {
        figures.push(Figure::own(SWALLOWED_WALL.0, SWALLOWED_WALL.1, |g, _| {
            let c = &mut g.canvas;
            for i in 0..30 {
                let luck = (hash(i, 41) & 0xffff) as i32;
                let (column, row) = (i % 10, i / 10);
                let x = 4 + column * 20 + luck % 11;
                let y = -112 + row * 34 + luck / 16 % 20;
                leaf(c, (x, y), 26 + luck / 256 % 14, LEAVES[(luck / 64 % 3) as usize]);
            }
            // Down over the windows, on both sides of the door.
            for (x, y) in [(6, 8), (24, 16), (40, -8), (8, -14), (122, 10), (142, -6), (160, 14), (180, 2), (186, -20)]
            {
                leaf(c, (x, y), 30, LEAVES[(x / 8 % 3) as usize]);
            }
        }));
    }
}

/// A flower half as tall again as a person can reach, on a stalk like a drainpipe. Three kinds grow about.
pub(super) fn flower(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), t: i32) {
    let luck = hash(tx, ty);
    let (petal, heart) = [(0xf0705a, 0xffd36b), (0xb878e0, 0xffe08a), (0xf8c04a, 0xa84a3a)][(luck % 3) as usize];
    let sway = (((t + tx * 31) as f32 * 0.025).sin() * 2.0).round() as i32;
    c.ellipse(8, 14, 11, 4, INK, 0.35);
    leaf(c, (-1, 10), 30, LEAVES[1]);
    leaf(c, (33, 6), 34, LEAVES[0]);
    for up in 0..44 {
        let x = 12 + sway * up / 44;
        c.fine(x - 2, 26 - up * 2, 12, 2, INK);
        c.fine(x, 26 - up * 2, 8, 2, if up % 9 == 0 { LEAVES[0] } else { LEAVES[1] });
        c.fine(x, 26 - up * 2, 2, 2, LEAVES[2]);
    }
    let (x, y) = (16 + sway, -58);
    let petals = |c: &mut Canvas, grow: i32, colour: Rgb| {
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::TAU / 8.0;
            let (dx, dy) = ((angle.cos() * 19.0) as i32, (angle.sin() * 16.0) as i32);
            let size = 9 + grow;
            c.rounded(x + dx - size, y + dy - size, size * 2, size * 2, size, colour);
        }
    };
    petals(c, 2, INK);
    petals(c, 0, petal);
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;
        let (dx, dy) = ((angle.cos() * 22.0) as i32, (angle.sin() * 19.0) as i32);
        c.rounded(x + dx - 4, y + dy - 5, 7, 6, 3, mix(petal, 0xffffff, 0.35));
    }
    c.rounded(x - 12, y - 11, 24, 23, 11, INK);
    c.rounded(x - 10, y - 9, 20, 19, 9, heart);
    if g.flags[JUNGLE_LIT] {
        c.rounded(x - 5, y - 5, 10, 10, 5, 0xfff4c8);
    }
}

/// The dune that sat down in the road, all in one piece, drawn from its left end.
pub(super) fn dune(g: &Game, c: &mut Canvas, (tx, ty): (i32, i32), _: i32) {
    if g.this_map().raw(tx - 1, ty) == 'D' {
        return;
    }
    let wide = 32 * (1..).take_while(|step| g.this_map().raw(tx + step, ty) == 'D').count() as i32 + 32;
    for (x, y, across) in [(20, 38, 26), (70, 44, 34), (104, 36, 20), (54, 62, 16)] {
        c.ellipse(x / RES, y / RES, across / RES, 5, SAND, 0.9);
    }
    // Higher towards the right, and steep where the wind doesn't reach.
    let top = |x: i32| {
        let along = x as f32 / wide as f32;
        let hump = if along < 0.62 { along / 0.62 } else { 1.0 - (along - 0.62) / 0.38 };
        26 - (hump.max(0.0).powf(0.7) * 88.0) as i32
    };
    for x in -6..wide + 6 {
        let y = top(x.clamp(0, wide));
        c.fine(x, y - 2, 1, 32 - y, INK);
    }
    for x in -4..wide + 4 {
        let y = top(x.clamp(0, wide));
        let steep = x * 100 > wide * 62 + (y + 40) * 30;
        c.fine(x, y, 1, 28 - y, if steep { ramp(SAND, 1) } else { SAND });
        for ripple in (y + 9..26).step_by(9) {
            if !steep && (x + ripple * 3).rem_euclid(26) < 17 {
                c.fine(x, ripple + (x / 9).rem_euclid(2), 1, 1, ramp(SAND, 1));
            }
        }
    }
    // What the broom has seen to so far.
    c.ellipse(wide / RES - 2, 15, 7, 3, INK, 0.3);
    c.rounded(wide - 14, 14, 22, 15, 7, INK);
    c.rounded(wide - 12, 16, 18, 11, 5, SAND);
}

/// The end of a short bridge: rolled up beside its post, and later only the post with the ropes made fast.
pub(super) fn bridge_post(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.35);
    c.rounded(10, -26, 13, 55, 4, INK);
    c.rounded(12, -24, 9, 51, 3, WOOD);
    c.fine(12, -20, 3, 44, PALE_WOOD);
    for y in [-14, -9] {
        c.fine(9, y, 15, 4, INK);
        c.fine(10, y + 1, 13, 2, ROPE_LIGHT);
    }
    if g.flags[roll_here(g.map)] {
        c.fine(2, -12, 9, 3, INK);
        c.fine(2, -11, 9, 1, ROPE_LIGHT);
        return;
    }
    // A roll of planks, seen from the end.
    let (x, y) = (4, 12);
    c.rounded(x - 18, y - 18, 37, 36, 18, INK);
    c.rounded(x - 16, y - 16, 33, 32, 16, PALE_WOOD);
    for step in 0..110 {
        let angle = step as f32 * 0.17;
        let far = 1.5 + step as f32 * 0.125;
        c.fine(x + (angle.cos() * far) as i32, y + (angle.sin() * far) as i32, 2, 2, DARK_WOOD);
    }
    c.fine(x + 14, y - 8, 12, 4, INK);
    c.fine(x + 15, y - 7, 10, 2, 0xe0604a);
}

/// A knot as big as a beehive round the stump of a post, a little different at every bridge.
pub(super) fn mother_knot(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 10, 4, INK, 0.35);
    c.rounded(7, -30, 19, 58, 5, INK);
    c.rounded(9, -28, 15, 54, 4, DARK_WOOD);
    c.fine(10, -27, 3, 50, WOOD);
    let own = match g.map {
        TANGLE => 0x6a9a4a,
        OVERLEAF => 0xf8f4f0,
        _ => 0xe0504a,
    };
    for (x, y, wide, tall) in [(-2, -16, 36, 14), (-5, -5, 42, 16), (-1, 8, 34, 13)] {
        c.rounded(x - 2, y - 2, wide + 4, tall + 4, 9, INK);
        c.rounded(x, y, wide, tall, 7, ROPE_DARK);
        for twist in (2..wide - 6).step_by(7) {
            for i in 0..tall - 3 {
                c.fine(x + twist + i / 2, y + tall - 3 - i, 3, 1, ROPE_LIGHT);
            }
        }
    }
    // The strand that somebody here put in, and its loose end.
    for i in 0..30 {
        c.fine(i + 1, 10 - i / 2 + (i / 8) % 2, 3, 3, own);
    }
    c.fine(30, 12, 6, 12, INK);
    c.fine(31, 12, 4, 10, own);
}

/// The tree that holds the town up. The canvas starts at the left tile of its foot.
fn great_tree(c: &mut Canvas, lit: bool, t: i32) {
    c.ellipse(24, 15, 34, 6, INK, 0.35);
    let middle = 48;
    let half = |up: i32| {
        let flare = (30 - up).max(0);
        30 + flare * flare / 40 + (up - 100).max(0) / 6
    };
    for up in 0..170 {
        let wide = half(up);
        c.fine(middle - wide - 2, 28 - up, wide * 2 + 4, 1, INK);
    }
    for up in 1..170 {
        let wide = half(up);
        c.fine(middle - wide, 28 - up, wide * 2, 1, 0x8a6048);
        c.fine(middle + wide / 3, 28 - up, wide - wide / 3, 1, 0x704a3c);
        for groove in [-4, -2, 1, 3] {
            let x = middle + wide * groove / 5 + (hash(up / 14, groove) % 3) as i32;
            c.fine(x, 28 - up, 2, 1, 0x5a3a34);
        }
        c.fine(middle - wide, 28 - up, 5, 1, 0xa87a58);
    }
    // Ropes from every bridge go round it.
    for y in [-62, -56, -50] {
        c.fine(middle - 33, y, 66, 5, INK);
        c.fine(middle - 32, y + 1, 64, 3, if y == -56 { ROPE_DARK } else { ROPE_LIGHT });
    }
    // The branch that the town's lamp hangs from, or an empty bracket.
    if lit {
        c.rounded(70, -92, 34, 9, 4, INK);
        c.rounded(70, -90, 32, 5, 2, 0x8a6048);
        jam_jar(c, (JAR.0 + ((t as f32 * 0.03).sin() * 1.6).round() as i32, JAR.1));
    } else {
        c.fine(74, -78, 22, 4, INK);
        c.fine(92, -78, 4, 12, INK);
        c.fine(88, -68, 8, 3, INK);
    }
    // The crown, from the back to the front.
    for i in 0..34 {
        let luck = (hash(i, 77) & 0xffff) as i32;
        let row = i / 7;
        let x = -26 + (i % 7) * 25 + luck % 13 - row * 2;
        let y = -206 + row * 25 + luck / 16 % 13;
        let sway = (((t + i * 23) as f32 * 0.02).sin() * 1.4).round() as i32;
        leaf(c, (x + sway, y), 40 + luck / 256 % 12, LEAVES[(i as usize + row as usize) % 3]);
    }
}

/// A flame in a jam jar, on a piece of cord. Given: the middle of its lid.
fn jam_jar(c: &mut Canvas, (x, y): (i32, i32)) {
    c.fine(x - 1, y - 42, 3, 42, INK);
    c.fine(x, y - 42, 1, 42, ROPE_LIGHT);
    c.rounded(x - 11, y, 23, 28, 6, INK);
    c.rounded(x - 9, y + 4, 19, 22, 5, 0xffd36b);
    c.rounded(x - 5, y + 9, 11, 14, 5, 0xfff4c8);
    c.rounded(x - 2, y + 12, 5, 9, 2, 0xffffff);
    c.fine(x - 9, y + 6, 2, 14, 0xfff8e0);
    c.fine(x - 8, y, 17, 4, 0xe0604a);
}

// ---------------------------------------------------------------- the Swallowed House

pub(super) fn lonely_chair(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 9, 3, INK, 0.35);
    c.fine(4, -16, 24, 44, INK);
    c.fine(6, -14, 20, 24, WOOD);
    for bar in [10, 16, 22] {
        c.fine(bar, -11, 2, 18, INK);
    }
    c.rounded(2, 7, 28, 11, 3, INK);
    c.rounded(4, 9, 24, 7, 2, PALE_WOOD);
    c.fine(9, 18, 14, 10, 0x2a2438);
    for (x, y, long) in [(8, 0, 20), (24, 1, 18), (16, -6, 24)] {
        leaf(c, (x, y), long, LEAVES[(x as usize / 8) % 3]);
    }
}

/// On a shelf in the pantry: out, clean, and between two jars.
pub(super) fn small_lamp(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 11, 3, INK, 0.35);
    c.fine(-3, 6, 38, 23, INK);
    c.fine(-1, 8, 34, 19, WOOD);
    c.fine(-1, 15, 34, 3, DARK_WOOD);
    for x in [-1, 24] {
        c.rounded(x, -8, 10, 15, 4, INK);
        c.rounded(x + 1, -5, 8, 11, 3, 0x7a3a6a);
        c.fine(x + 1, -7, 8, 3, PAPER);
    }
    c.rounded(11, -16, 12, 17, 5, INK);
    c.rounded(13, -14, 8, 13, 3, 0x9ab0b8);
    c.fine(9, 0, 16, 7, INK);
    c.fine(10, 1, 14, 5, BRASS);
    c.fine(26, 10, 9, 7, INK);
    c.fine(27, 11, 7, 5, PAPER);
}

// ---------------------------------------------------------------- the Rope Office and the Ropewalk

/// The agreement, in a gilt frame on the wall. Once it's been read it hangs the other way round, and says very little.
pub(super) fn contract(g: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.rounded(-8, -34, 48, 56, 4, INK);
    c.rounded(-6, -32, 44, 52, 3, BRASS);
    c.fine(-2, -28, 36, 44, INK);
    c.fine(-1, -27, 34, 42, PAPER);
    if g.flags[JUNGLE_LIT] {
        for line in 0..3 {
            c.fine(4, -14 + line * 5, 24 - line % 2 * 7, 2, 0x5a5468);
        }
        return;
    }
    c.fine(6, -23, 20, 3, 0x5a5468);
    for line in 0..7 {
        c.fine(3, -16 + line * 3, 12 - line % 3 * 2, 1, 0x7a7488);
        c.fine(18, -16 + line * 3, 11 - line % 2 * 3, 1, 0x7a7488);
    }
    c.rounded(12, 6, 8, 7, 3, 0xc8483c);
    c.fine(23, 11, 7, 1, 0x7a7488);
}

pub(super) fn price_list(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 10, 3, INK, 0.35);
    c.fine(0, -2, 32, 31, INK);
    c.fine(2, 0, 28, 27, 0x4a4a5a);
    c.fine(2, 8, 28, 2, 0x3a3a48);
    c.rounded(2, -20, 28, 24, 2, INK);
    c.fine(4, -18, 24, 20, PAPER);
    for line in 0..4 {
        c.fine(7, -15 + line * 3, 17 - line % 2 * 4, 1, 0x7a7488);
    }
    // One line of it in something darker.
    c.fine(12, -2, 13, 2, 0x05030c);
}

pub(super) fn rope_coil(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 13, 4, INK, 0.35);
    for turn in 0..4 {
        let (x, y) = (-3 + turn % 2, 18 - turn * 8);
        c.rounded(x - 2, y - 2, 40, 13, 6, INK);
        c.rounded(x, y, 36, 9, 4, ROPE_DARK);
        for twist in (2..32).step_by(6) {
            c.fine(x + twist, y + 2, 3, 5, ROPE_LIGHT);
        }
    }
    c.rounded(7, -9, 18, 6, 3, INK);
}

/// A tall wheel with a crank, that lays three strands into one.
pub(super) fn twisting_wheel(_: &Game, c: &mut Canvas, (tx, _): (i32, i32), t: i32) {
    c.ellipse(8, 14, 11, 4, INK, 0.35);
    for x in [0, 25] {
        c.fine(x, -14, 7, 43, INK);
        c.fine(x + 2, -12, 3, 39, WOOD);
    }
    let (x, y) = (16, -10);
    let turn = t as f32 * 0.02 + tx as f32;
    for step in 0..72 {
        let angle = step as f32 * std::f32::consts::TAU / 72.0;
        for (far, colour) in [(19.0, INK), (17.0, PALE_WOOD), (14.5, INK)] {
            c.fine(x + (angle.cos() * far) as i32 - 1, y + (angle.sin() * far) as i32 - 1, 3, 3, colour);
        }
    }
    for spoke in 0..3 {
        let angle = turn + spoke as f32 * std::f32::consts::TAU / 3.0;
        for far in 0..14 {
            c.fine(x + (angle.cos() * far as f32) as i32, y + (angle.sin() * far as f32) as i32, 2, 2, INK);
        }
        let (hx, hy) = (x + (angle.cos() * 9.0) as i32, y + (angle.sin() * 9.0) as i32);
        c.rounded(hx - 3, hy - 3, 7, 7, 3, INK);
        c.rounded(hx - 2, hy - 2, 5, 5, 2, ROPE_LIGHT);
    }
    c.rounded(x - 4, y - 4, 9, 9, 4, INK);
    c.rounded(x - 2, y - 2, 5, 5, 2, BRASS);
    c.fine(-6, 20, 44, 8, INK);
    c.fine(-4, 22, 40, 4, DARK_WOOD);
}

/// Eleven years of bad strands, and a grey thread in every one.
pub(super) fn grey_basket(_: &Game, c: &mut Canvas, _: (i32, i32), _: i32) {
    c.ellipse(8, 14, 13, 4, INK, 0.35);
    for i in 0..9 {
        let x = -3 + i * 4;
        let up = 6 + (hash(i, 9) % 9) as i32;
        c.rounded(x - 1, -up - 1, 7, 14, 3, INK);
        c.rounded(x, -up, 5, 13, 2, ROPE_DARK);
        c.fine(x + 2, -up + 1, 1, 11, 0xb8b8c8);
    }
    c.rounded(-6, 0, 44, 29, 7, INK);
    c.rounded(-4, 2, 40, 25, 6, WOOD);
    for row in 0..4 {
        for i in 0..7 {
            c.fine(-2 + i * 6 + row % 2 * 3, 5 + row * 6, 3, 4, PALE_WOOD);
        }
    }
}
