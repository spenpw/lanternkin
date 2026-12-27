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
use crate::game::Game;
use crate::world::maps::{HKILN, HLOW, HQUAY, HSALT};

const MOST: i32 = 99;

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, ITEMS.len(), pad);
    if pad.hit(Pad::A) {
        let useful = g.bag[*cursor] > 0 && *cursor != LANTERN && *cursor != BRIGHT;
        if useful && hooks::bars(g, "Bag").is_none() && !g.party.is_empty() {
            turn.open = Some(Menu::Party(0, Some(*cursor)));
        } else {
            g.synth.sfx(Sfx::Bump);
        }
    }
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    let rows: Vec<usize> = (0..N_ITEMS).collect();
    draw_goods(g, c, &rows, cursor, false);
}

/// What the shop here sells: items, then lessons, numbered from N_ITEMS. Heartstones appear as the journey goes on.
pub(crate) fn stock(g: &Game) -> Vec<usize> {
    let hearts: &[usize] = match g.map {
        HKILN => &[FERNHEART, COALHEART, CRAGHEART],
        HSALT => &[RILLHEART, GALEHEART, BOLTHEART],
        HLOW | HQUAY => &[6, 7, 8, 9, 10, 11, 12, 13],
        _ => &[],
    };
    (0..N_BATTLE)
        .chain(lessons::on_sale(g.map, &g.lessons).map(|lesson| N_ITEMS + lesson))
        .chain(hearts.iter().copied())
        .collect()
}

pub(super) fn shop_keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let stock = stock(g);
    turn.moved = choose(cursor, stock.len(), pad);
    if !pad.hit(Pad::A) {
        return;
    }
    let item = stock[*cursor];
    if item >= N_ITEMS {
        g.lesson_buy(item - N_ITEMS);
        *cursor = (*cursor).min(self::stock(g).len() - 1);
    } else if g.coins >= ITEMS[item].price && g.bag[item] < MOST {
        g.coins -= ITEMS[item].price;
        g.bag[item] += 1;
        g.synth.sfx(Sfx::Coin);
    } else {
        g.synth.sfx(Sfx::Bump);
    }
}

pub(super) fn draw_shop(g: &Game, c: &mut Canvas, cursor: usize) {
    draw_goods(g, c, &stock(g), cursor, true);
}

fn draw_goods(g: &Game, c: &mut Canvas, rows: &[usize], cursor: usize, shop: bool) {
    blank(c, if shop { "Hearth shop" } else { "Bag" });
    c.text_right(308, 8, &format!("$ {}", g.coins), AMBER);
    c.panel(8, 24, 304, 136);
    let top = window(cursor, rows.len(), 8);
    if top > 0 {
        c.text(306, 27, "^", DIM);
    }
    for (i, &row) in rows.iter().enumerate().skip(top).take(8) {
        let y = 31 + (i - top) as i32 * 16;
        let (name, price) = match row.checked_sub(N_ITEMS) {
            Some(lesson) => (lessons::name(lesson), lessons::price(lesson)),
            None => (ITEMS[row].name.to_string(), ITEMS[row].price),
        };
        let have = g.bag.get(row);
        if i == cursor {
            c.select(12, y - 3, 296, 16);
        }
        c.text(22, y, &name, if shop || have > Some(&0) { CREAM } else { FAINT });
        if let Some(have) = have {
            c.text_right(if shop { 210 } else { 298 }, y, &format!("x{have}"), DIM);
        }
        if shop {
            c.text_right(298, y, &format!("$ {price}"), if g.coins >= price { AMBER } else { RED });
        }
    }
    c.panel(8, 164, 304, 50);
    let about = match rows[cursor].checked_sub(N_ITEMS) {
        Some(lesson) => lessons::about(lesson, &g.party),
        None => ITEMS[rows[cursor]].desc.to_string(),
    };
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
