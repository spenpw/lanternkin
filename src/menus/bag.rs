//! The bag, the shops at hearths, and buying from the market's carts.
use super::parts::{blank, window, FAINT};
use super::{choose, Menu, Turn};
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::hooks;
use crate::features::lessons;
use crate::features::village::{Good, Village};
use crate::features::wicks::{self, WICKS};
use crate::game::Game;
use crate::world::maps::{HKILN, HLOW, HQUAY, HSALT};

const MOST: i32 = 99;

/// One line in the bag or in a shop.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ware {
    Item(usize),
    Wick(usize),
    Lesson(usize),
}

use Ware::*;

impl Ware {
    fn name(self) -> String {
        match self {
            Item(item) => ITEMS[item].name.into(),
            Wick(wick) => WICKS[wick].name.into(),
            Lesson(lesson) => lessons::name(lesson),
        }
    }

    fn price(self) -> i32 {
        match self {
            Item(item) => ITEMS[item].price,
            Wick(wick) => WICKS[wick].price,
            Lesson(lesson) => lessons::price(lesson),
        }
    }

    fn about(self, g: &Game, shop: bool) -> String {
        match self {
            Item(item) => ITEMS[item].desc.into(),
            Wick(wick) if shop => wicks::about(wick),
            Wick(wick) => g.wick_in_hand(wick),
            Lesson(lesson) => lessons::about(lesson, &g.party),
        }
    }

    /// How many the player has. A lesson isn't something to carry about.
    fn have(self, g: &Game) -> Option<i32> {
        match self {
            Item(item) => Some(g.bag[item]),
            Wick(wick) => Some(g.wicks.have[wick]),
            Lesson(_) => None,
        }
    }
}

/// Everything there is room for in the bag, the wicks between what is used every day and the heartstones.
fn pockets() -> Vec<Ware> {
    let items = |range: std::ops::Range<usize>| range.map(Item);
    items(0..N_BATTLE).chain((0..wicks::N).map(Wick)).chain(items(N_BATTLE..N_ITEMS)).collect()
}

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let pockets = pockets();
    turn.moved = choose(cursor, pockets.len(), pad);
    if !pad.hit(Pad::A) {
        return;
    }
    let allowed = hooks::bars(g, "Bag").is_none();
    let done = match pockets[*cursor] {
        Item(LANTERN | BRIGHT) | Lesson(_) => false,
        Item(item) => {
            let useful = allowed && g.bag[item] > 0 && !g.party.is_empty();
            if useful {
                turn.open = Some(Menu::Party(0, Some(item)));
            }
            useful
        }
        Wick(wick) => allowed && g.light_wick(wick),
    };
    if !done {
        g.synth.sfx(Sfx::Bump);
    }
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    draw_goods(g, c, &pockets(), cursor, false);
}

/// What the shop here sells. Wicks and heartstones appear as the journey goes on.
fn stock(g: &Game) -> Vec<Ware> {
    let hearts: &[usize] = match g.map {
        HKILN => &[FERNHEART, COALHEART, CRAGHEART],
        HSALT => &[RILLHEART, GALEHEART, BOLTHEART],
        HLOW | HQUAY => &[6, 7, 8, 9, 10, 11, 12, 13],
        _ => &[],
    };
    (0..N_BATTLE)
        .map(Item)
        .chain(wicks::on_sale(g).map(Wick))
        .chain(lessons::on_sale(g.map, &g.lessons).map(Lesson))
        .chain(hearts.iter().copied().map(Item))
        .collect()
}

pub(super) fn shop_keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let stock = stock(g);
    turn.moved = choose(cursor, stock.len(), pad);
    if !pad.hit(Pad::A) {
        return;
    }
    let sold = match stock[*cursor] {
        Lesson(lesson) => {
            g.lesson_buy(lesson);
            *cursor = (*cursor).min(self::stock(g).len() - 1);
            return;
        }
        Wick(wick) => g.buy_wick(wick),
        Item(item) => {
            let sold = g.coins >= ITEMS[item].price && g.bag[item] < MOST;
            if sold {
                g.coins -= ITEMS[item].price;
                g.bag[item] += 1;
            }
            sold
        }
    };
    g.synth.sfx(if sold { Sfx::Coin } else { Sfx::Bump });
}

pub(super) fn draw_shop(g: &Game, c: &mut Canvas, cursor: usize) {
    draw_goods(g, c, &stock(g), cursor, true);
}

fn draw_goods(g: &Game, c: &mut Canvas, rows: &[Ware], cursor: usize, shop: bool) {
    blank(c, if shop { "Hearth shop" } else { "Bag" });
    c.text_right(308, 8, &format!("$ {}", g.coins), AMBER);
    c.panel(8, 24, 304, 136);
    let top = window(cursor, rows.len(), 8);
    if top > 0 {
        c.text(306, 27, "^", DIM);
    }
    for (i, &row) in rows.iter().enumerate().skip(top).take(8) {
        let y = 31 + (i - top) as i32 * 16;
        let (have, price) = (row.have(g), row.price());
        if i == cursor {
            c.select(12, y - 3, 296, 16);
        }
        c.text(22, y, &row.name(), if shop || have > Some(0) { CREAM } else { FAINT });
        if let Some(have) = have {
            c.text_right(if shop { 210 } else { 298 }, y, &format!("x{have}"), DIM);
        }
        if shop {
            c.text_right(298, y, &format!("$ {price}"), if g.coins >= price { AMBER } else { RED });
        }
    }
    c.panel(8, 164, 304, 50);
    let about = rows[cursor].about(g, shop);
    for (i, line) in wrap(&about, 280).iter().enumerate() {
        c.text(18, 174 + i as i32 * 15, line, CREAM);
    }
    c.text(12, 222, if shop { "A: buy one   B: done" } else { "A: use   B: back" }, DIM);
}

pub(super) fn market_keys(g: &mut Game, cart: usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let tier = Village::tier(&g.flags);
    let goods = g.village.goods(cart, tier);
    turn.moved = choose(cursor, goods.len(), pad);
    if !pad.hit(Pad::A) {
        return;
    }
    let lot = goods[*cursor];
    let (count, more, most) = match lot.good {
        Good::Item(item) => (&mut g.bag[item], 1, MOST),
        Good::Mat(mat, n) => (&mut g.mats[mat], n, 999),
        Good::Charm(charm) => (&mut g.charms[charm as usize], 1, MOST),
    };
    if lot.left > 0 && *count + more <= most && g.coins >= lot.price {
        *count += more;
        g.coins -= lot.price;
        g.village.bought(cart, tier, *cursor);
        g.synth.sfx(Sfx::Coin);
        g.autosave();
    } else {
        g.synth.sfx(Sfx::Bump);
    }
}
