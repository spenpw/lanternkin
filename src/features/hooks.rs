//! Asks every feature in turn. The game loop calls these; what each one is for stands beside it in `Feature`.
use super::all;
use crate::battle::Battle;
use crate::engine::gfx::Canvas;
use crate::engine::pad::Pad;
use crate::game::{Figure, Game};
use crate::kin::Kin;
use crate::world::maps::Entity;

/// Hooks that every feature hears.
macro_rules! tell {
    ($($hook:ident($($name:ident: $kind:ty),*);)*) => {
        $(pub(crate) fn $hook(g: &mut Game, $($name: $kind),*) {
            for feature in all() {
                (feature.$hook)(g, $($name),*);
            }
        })*
    };
}

tell! {
    forget();
    mend();
    loaded();
    load(key: &str, numbers: &[i32]);
    enter(new: bool);
    arrive();
    news();
    time(steps: i32);
    tick();
    frame(pad: &Pad);
    chat(x: i32, y: i32);
    idle();
    ready(battle: &mut Battle);
    beaten(keeper: usize, first: bool);
    befriended();
    used(item: usize);
}

/// Yes-or-no hooks that stop at the first yes, and may do something about it.
macro_rules! offer {
    ($($hook:ident($($name:ident: $kind:ty),*);)*) => {
        $(pub(crate) fn $hook(g: &mut Game, $($name: $kind),*) -> bool {
            all().any(|feature| (feature.$hook)(g, $($name),*))
        })*
    };
}

offer! {
    step();
    strolled();
    poke(x: i32, y: i32);
    touch(x: i32, y: i32);
    greet(who: &Entity);
    ended(battle: &Battle);
}

/// Questions that change nothing.
macro_rules! ask {
    ($($hook:ident($($name:ident: $kind:ty),*);)*) => {
        $(pub(crate) fn $hook(g: &Game, $($name: $kind),*) -> bool {
            all().any(|feature| (feature.$hook)(g, $($name),*))
        })*
    };
}

ask! {
    blocks(x: i32, y: i32);
    fixed(map: usize, x: i32, y: i32);
    bump(x: i32, y: i32);
    quiet();
    shy(kin: &Kin);
    alone();
    beckons(x: i32, y: i32);
}

/// Drawing on the map, from its corner.
macro_rules! draw {
    ($($hook:ident)*) => {
        $(pub(crate) fn $hook(g: &Game, c: &mut Canvas, ticks: i32) {
            let corner = c.org;
            for feature in all() {
                (feature.$hook)(g, c, ticks);
                c.org = corner;
            }
        })*
    };
}

draw! { floor paint light }

pub(crate) fn over(g: &mut Game, ticks: i32) {
    for feature in all() {
        (feature.over)(g, ticks);
    }
}

pub(crate) fn signs(g: &Game, c: &mut Canvas) {
    for feature in all() {
        (feature.signs)(g, c);
    }
}

pub(crate) fn stand(g: &Game, figures: &mut Vec<Figure>) {
    for feature in all() {
        (feature.stand)(g, figures);
    }
}

pub(crate) fn save(g: &Game) -> String {
    all().map(|feature| (feature.save)(g)).collect()
}

pub(crate) fn steer(g: &mut Game) -> Option<Option<u8>> {
    all().find_map(|feature| (feature.steer)(g))
}

pub(crate) fn pace(g: &mut Game, pad: &Pad) -> Option<i32> {
    all().find_map(|feature| (feature.pace)(g, pad))
}

pub(crate) fn shove(g: &mut Game, x: i32, y: i32, dir: u8) -> Option<bool> {
    all().find_map(|feature| (feature.shove)(g, x, y, dir))
}

pub(crate) fn wild(g: &mut Game, kin: Kin) -> Kin {
    all().fold(kin, |kin, feature| (feature.wild)(g, kin))
}

pub(crate) fn bars(g: &Game, entry: &str) -> Option<&'static str> {
    all().find_map(|feature| (feature.bars)(g, entry))
}

pub(crate) fn spare(g: &Game) -> i32 {
    all().map(|feature| (feature.spare)(g)).sum()
}

pub(crate) fn hero(g: &Game) -> Option<fn(&mut Game, i32)> {
    all().find_map(|feature| (feature.hero)(g))
}

pub(crate) fn heed(g: &Game, x: i32, y: i32) -> Option<u8> {
    all().find_map(|feature| (feature.heed)(g, x, y))
}

pub(crate) fn lamp(g: &Game) -> f64 {
    all().map(|feature| f64::from((feature.lamp)(g))).sum()
}
