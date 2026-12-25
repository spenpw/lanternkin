//! Paints and caches every kin. The first fifty carry palettes chosen slot by slot; the rest come from the roster.
//! House rule: each kin carries a small light somewhere on its body.
use crate::engine::gfx::{mix, Painter, Rgb, Sprite, Stuff, RES, S};
use crate::{
    data::roster::ROSTER,
    kin::kit::{body_stuff, build, palette, rosy},
};

use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// Palette (main, second, pale, light, dark, cream, extra), size, kit recipe.
type Art = ([Rgb; 7], f32, &'static str);

#[rustfmt::skip]
pub const ART: &[Art] = &[
    // 0 Cobbin: hedgehog whose spines are river cobbles
    ([0xb99a78, 0x8f8ba0, 0xf3dfba, 0xffb347, 0x6f6a85, 0xf6efe0, 0xa8a49a], 0.80, "hog cobble snoot blush"),
    // 1 Cairnox: ox with a stacked cairn on its back
    ([0x9c7f68, 0x7d6554, 0xead6b4, 0xffa63d, 0x6b6683, 0xf6efe0, 0xf0f0f0], 1.00, "hulk bull pig cairn flop"),
    // 2 Crickle: cricket that fiddles sparks
    ([0xf2c53d, 0x5a4a8a, 0xfff0a8, 0x7fe3ff, 0xb07a2a, 0xf6efe0, 0xf0f0f0], 0.80, "hopper feel grin blush"),
    // 3 Boltrill: virtuoso with a lightning bow
    ([0xf4b731, 0x443a80, 0xfff0a8, 0x6fe0ff, 0xa8681f, 0xf6efe0, 0xf0f0f0], 1.00, "fiddler feel grin crest"),
    // 4 Tuffet: seabird chick in a cloud ruff
    ([0x5f86b8, 0x3f5a8c, 0xeef4fa, 0xf5a04a, 0x34497a, 0xf4efe2, 0xeef4fa], 0.80, "chick beak belly ruff pom"),
    // 5 Galemantle: storm bird cloaked in cloud
    ([0x4a6fa8, 0x2f4778, 0xeef4fa, 0xf5a43c, 0x263a66, 0xf6f0e0, 0xeef4fa], 1.00, "flyer beak belly ruff crest fan"),
    // 6 Thistlepip: mouse wearing a thistle bloom
    ([0xc7a27c, 0x6fa85a, 0xf6e3c4, 0xffd86b, 0x5d4a4a, 0xf6efe0, 0xb566c9], 0.80,
        "imp mouse muz thistle belly blush thin"),
    // 7 Brambadger: badger with a bramble mane
    ([0x7a6a78, 0x4f8a4a, 0xf4ead8, 0xffd86b, 0x3c3448, 0xf4ead8, 0xc84a9a], 0.98, "hulk bear badger snoot bramble"),
    // 8 Loamling: garden snail with a planter shell
    ([0xe0bf8e, 0xb0683f, 0xf6e6c0, 0xffd452, 0x6d3f38, 0xf6efe0, 0x5fa858], 0.80, "snail stalk planter grin blush"),
    // 9 Bowerback: tortoise with an orchard on its shell
    ([0xcdaa74, 0x8d5a3c, 0xf0e0b8, 0xffb93f, 0x5d4034, 0xf6e6c0, 0x4f9a50], 1.00, "shell muz tree spot"),
    // 10 Rillet: brook newt with a droplet lamp tail
    ([0x56b3d6, 0xff9e8a, 0xd9f2f5, 0xffe07a, 0x2f6f9d, 0xf6efe0, 0xf0f0f0], 0.82, "newt gillf grin blush droplamp"),
    // 11 Weirwyrm: river serpent coiled round a sluice light
    ([0x3f94c4, 0xf08a80, 0xd9f2f5, 0xffe07a, 0x235488, 0xf6efe0, 0xf0f0f0], 1.00, "serp gillf sail barbel pearl glow"),
    // 12 Ashlet: chick hatched from a coal
    ([0x544a5e, 0x6d4450, 0xff9a3d, 0xffc45a, 0x2f2838, 0xf6efe0, 0xf0f0f0], 0.78, "chick beak belly wick"),
    // 13 Kilnhen: broody hen whose body is a bread kiln
    ([0xb5563f, 0x7a3c3c, 0xe9c9a0, 0xffb63d, 0x40304a, 0xf3dfbe, 0xe8574a], 1.00, "bird beak comb fan oven"),
    // 14 Dimlet: moth grub swaddled in dusk
    ([0x8a78c0, 0x5a4c92, 0xd8cdf0, 0xb9f27a, 0x3e3468, 0xefe8fa, 0xe2d8f6], 0.80, "grub feel ruff blush grin"),
    // 15 Gloamoth: dusk moth with lamp-eyed wings
    ([0x7a68b4, 0x55459a, 0xd8cdf0, 0xb9f27a, 0x2f2858, 0xefe8fa, 0xe2d8f6], 1.00, "moth ruff plumes"),
    // 16 Glimble: bell jelly drifting on land
    ([0xf7c4dc, 0xe889b4, 0xfff2c4, 0xffd25e, 0xa878c8, 0xf6efe0, 0xf0f0f0], 0.82, "jelly bobble grin blush"),
    // 17 Lumedusa: chandelier jellyfish
    ([0xf0b0d4, 0xc868a8, 0xfff2c4, 0xffd25e, 0x7f5fc0, 0xf6efe0, 0xf0f0f0], 1.00, "jelly crown chandle glow grin"),
    // 18 Kytling: a living kite
    ([0x6fd0b0, 0xf47c6a, 0xfff0c0, 0xffd25e, 0x2f6470, 0xfff4d4, 0x4aa8b0], 1.00, "kite grin blush"),
    // 19 Druzel: beetle with a geode shell
    ([0x6a5f86, 0x463e60, 0xe9dcff, 0xc89cf8, 0x2f2844, 0xf6efe0, 0xf0f0f0], 0.96, "bug gems horn stern"),
    // 20 Barnabub: hermit crab in a barnacled bell buoy
    ([0xe8745a, 0xc8503f, 0xf8c8a4, 0xffd25e, 0x5a2f3e, 0xf4ecd8, 0xf0f0f0], 0.96, "hermit stalk grin"),
    // 21 Waxipede: centipede of candle stubs
    ([0xf2dfb8, 0xff9f3a, 0xd9a066, 0xf0a040, 0x8a4a4a, 0xfff6dc, 0xd9a066], 0.98, "waxy grin blush"),
    // 22 Ampibbit: storm frog with a glowing throat
    ([0x4fae8a, 0x2f7f78, 0xe4f4c8, 0xffe45c, 0x245a5c, 0xf6efe0, 0xf0f0f0], 0.94, "frog throat crest zap"),
    // 23 Hushling: scrap of living fog
    ([0xa4adcc, 0x727aa6, 0xe8ecfa, 0x8ff0e0, 0x34386a, 0xf6efe0, 0xf0f0f0], 0.92, "fog"),
    // 24 Umbrahart: the Hush, a stag of night fog with dead lamps for antlers
    ([0x4b4a7a, 0x34325e, 0x9aa3d8, 0x7ff0e0, 0x1f1c3e, 0xc8d0f0, 0x8a92c8], 1.00,
        "stag snoot ember lamptler ruff mist bush"),
    // 25 Dawnhart: the same stag, woken
    ([0xfbe3b0, 0xf4b088, 0xffffff, 0xffb83d, 0xb06a5a, 0xffffff, 0xfff6e4], 1.00,
        "stag snoot flametler ruff mist bush spot"),
    // 26 Truffin: piglet with a truffle cap
    ([0xefb49c, 0x7a5a6a, 0xf9dccc, 0xb9f27a, 0x8a4a4a, 0xf6efe0, 0xf0f0f0], 0.80, "quad pig cap flop pigtail blush"),
    // 27 Mycoboar: boar with a ridge of lantern mushrooms
    ([0x8a6258, 0x6a4a6a, 0xe0b8a0, 0xb9f27a, 0x4a3040, 0xf4e8d0, 0xf0f0f0], 1.00, "hulk pig tusk shroom flop pigtail"),
    // 28 Drizzlamb: lamb fleeced in raincloud
    ([0x7484ac, 0x5a6a94, 0xb8c8e4, 0x6fd0f2, 0x38446c, 0xf4f6fc, 0xc8d8ee], 0.82, "quad muz flop fleece drip blush"),
    // 29 Nimbram: ram carrying a whole thunderhead
    ([0x5a6898, 0x46527e, 0x98a8d0, 0xf6dc6a, 0x2f3860, 0xe8e0c8, 0xa9b9da], 1.00, "hulk muz ram fleece zap"),
    // 30 Matchit: squirrel with a struck-match tail
    ([0xc9824a, 0xf0c8a0, 0xf6e0b8, 0xff9a3d, 0x6d3c2c, 0xf6e4c0, 0xe04a3a], 0.84, "imp cat muz belly match grin"),
    // 31 Bonfurl: flying squirrel trailing a bonfire
    ([0xb0653a, 0xd8402f, 0xf6e0b8, 0xff9a3d, 0x5a2f2a, 0xf6efe0, 0xf0f0f0], 1.00, "glider cat muz pyre"),
    // 32 Tickadee: wind-up songbird
    ([0xe8b84a, 0x5a6f9a, 0xf4ecd8, 0xf0a848, 0x5a3f2a, 0xf4ecd8, 0xc08a3a], 0.82, "chick beak belly helm key"),
    // 33 Belfrey: owl with a bell-tower breast
    ([0xc4923a, 0x4a5a88, 0xf4ecd8, 0xf0b84a, 0x4a3226, 0xf4ecd8, 0xe0b04a], 1.00, "owl bell stern"),
    // 34 Pewterpup: tin puppy with a coal-lamp collar
    ([0xa8b0c0, 0x6f7a94, 0xe4eaf2, 0xffb347, 0x454c64, 0xf6efe0, 0xf0f0f0], 0.82, "quad flop snoot rivet collar orb"),
    // 35 Forgehound: iron hound with a furnace heart
    ([0x6f7890, 0x4a5068, 0xc8d0de, 0xff9f3a, 0x2c3044, 0xf6efe0, 0xf0f0f0], 1.00,
        "prowl cat snoot fang furnace burn spike"),
    // 36 Blotlet: baby octopus made of ink
    ([0x56569a, 0xf09ab0, 0xb8c4f0, 0x7fd8f0, 0x2a2854, 0xf6efe0, 0xf0f0f0], 0.80, "octo blush drip grin"),
    // 37 Quillpus: scholarly octopus in an inkwell
    ([0x4a4a8c, 0x8a3a5c, 0xb8c4f0, 0xe8b85c, 0x1f1d44, 0xf4ecd8, 0x7fc0d8], 1.00, "octo well quill scholar"),
    // 38 Wickub: lion cub with a candle tuft
    ([0xf4cf86, 0xe8a060, 0xfff2c8, 0xffa83a, 0x8a5230, 0xf6efe0, 0xf0f0f0], 0.80,
        "quad bear muz belly wick burn blush"),
    // 39 Chandelion: lion maned in branching candles
    ([0xe8b45a, 0xc07a34, 0xfff2c8, 0xff9f3a, 0x6d3f28, 0xfff2d8, 0xf0f0f0], 1.00, "prowl mane muz belly candles burn"),
    // 40 Sedgeling: heron chick in a nest of rushes
    ([0x9ac0b0, 0x5f9a5a, 0xf4f0dc, 0xf0a050, 0x3f6a68, 0xf6efe0, 0xf0f0f0], 0.82, "chick beak belly crest reed"),
    // 41 Herondell: heron whose wings are a riverbank
    ([0x8fbcaa, 0x4f8a78, 0xf4f0dc, 0xf0a050, 0x2f5458, 0xf6efe0, 0xf0f0f0], 1.00, "heron spear sweep reed"),
    // 42 Steepotter: otter forever brewing tea
    ([0x8a6248, 0x6d4a38, 0xf0dcc0, 0xffb347, 0x4a3228, 0xf0f0ea, 0x5fb0cc], 0.96, "imp bear muz belly otter teapot"),
    // 43 Dustbun: dust bunny from under a wardrobe
    ([0xb8b0c0, 0x8a8298, 0xe4dfec, 0xffe08a, 0x5a5068, 0xe8e4f0, 0xf0f0f0], 0.82, "blob hare muz dust mote"),
    // 44 Cawlico: crow stitched from scraps
    ([0x5a5478, 0xd8785a, 0xf0d8a0, 0xf0b860, 0x332e4c, 0xf4ecd8, 0x7fa88a], 0.96, "bird beak crest patches"),
    // 45 Geminnow: a little fish cut like a jewel
    ([0x5fd0c8, 0x3a8fb0, 0xc4fff4, 0xffd86a, 0x2a5a80, 0xf6efe0, 0xf0f0f0], 0.92, "gemfish grin blush"),
    // 46 Thrumbee: bumblebee with a dynamo hum
    ([0xf4c43a, 0x4a3a5a, 0xfff0b8, 0x8ff0b0, 0x3a2c48, 0xf4f0e0, 0xd8f0fa], 0.92, "bee feel grin blush"),
    // 47 Menhirk: standing stone that decided to walk
    ([0x8f98a0, 0x6f7884, 0xc4ccd0, 0xffe08a, 0x4a505e, 0xdfe4e4, 0x6fae5a], 1.00, "menhir rune"),
    // 48 Auroryx: antelope with the northern lights between its horns
    ([0xf0f0fa, 0x7fe0c8, 0xffffff, 0xffe08a, 0x6a70a0, 0xffffff, 0xb08ff0], 1.00, "stag snoot lyre aurora pelt bush"),
    // 49 Fathomaw: whale-deep angler guarding a drowned lamp
    ([0x3f6096, 0x24386a, 0xa8c8e0, 0x9ff0d8, 0x1a2448, 0xf4f0e0, 0xf0f0f0], 1.00, "whale angler glow stern"),
];

/// A kin's kit recipe, body plan first, and its size.
pub fn build_of(kind: usize) -> (&'static str, f32) {
    if kind < ART.len() {
        (ART[kind].2, ART[kind].1)
    } else {
        let r = &ROSTER[kind - ART.len()];
        (r.art, r.size)
    }
}

/// Render a kin into a square of `size` logical units.
pub fn render(kind: usize, size: i32) -> Sprite {
    paint(kind, size, false)
}

/// What each hand-drawn kin is made of.
const STUFF: &[u8; 50] = b"uussffuussscffusssssssssuuuuuuuuffmmssuuffuufsurus";
fn stuff(kind: usize) -> Stuff {
    match STUFF.get(kind) {
        Some(b'u') => Stuff::Fur,
        Some(b'f') => Stuff::Feather,
        Some(b'r') => Stuff::Rock,
        Some(b'l') => Stuff::Wool,
        Some(b'm') => Stuff::Metal,
        Some(b'c') => Stuff::Scale,
        _ => Stuff::Smooth,
    }
}

fn paint(kind: usize, size: i32, gilded: bool) -> Sprite {
    posed(kind, size, gilded, |_| {})
}

/// The same kin in another pose: `pose` may bend its shapes or change its eyes before it is painted.
pub fn posed(kind: usize, size: i32, gilded: bool, pose: impl FnOnce(&mut Vec<S>)) -> Sprite {
    let (pal, shapes): (Vec<Rgb>, Vec<S>) = if kind < ART.len() {
        (
            ART[kind].0.iter().copied().chain([rosy(ART[kind].0[0])]).collect(),
            build(ART[kind].2, ART[kind].1, stuff(kind)).unwrap_or_default(),
        )
    } else {
        let r = &ROSTER[kind - ART.len()];
        (palette(r.pal), build(r.art, r.size, body_stuff(r)).unwrap_or_default())
    };
    let mut shapes = shapes;
    pose(&mut shapes);
    Painter::fit(&mut shapes);
    // Gilded kin keep their light and dark tones but take on a rose-gold sheen.
    let pal: Vec<Rgb> = pal
        .iter()
        .map(|&c| {
            if gilded {
                let l = ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)) as f32 / 2550.0;
                mix(mix(0x8a3f5a, 0xffe9a0, l), c, 0.18)
            } else {
                c
            }
        })
        .collect();
    let mut p = Painter::new(size * RES, 80.0, &pal);
    p.whole = true;
    p.draw(&shapes);
    p.finish()
}

/// Same, but each kin, size and finish is only ever painted once.
pub fn sprite(kind: usize, size: i32) -> Rc<Sprite> {
    finish(kind, size, false)
}

pub fn finish(kind: usize, size: i32, gilded: bool) -> Rc<Sprite> {
    thread_local!(static C: RefCell<HashMap<(usize, i32, bool), Rc<Sprite>>> = RefCell::new(HashMap::new()));
    C.with(|c| {
        c.borrow_mut()
            .entry((kind, size, gilded))
            .or_insert_with(|| Rc::new(paint(kind, size, gilded)))
            .clone()
    })
}
