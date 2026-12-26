//! One kin in full, and the two pages that shape it: training and its charm.
use super::parts::{blank, draw_types, types_w, window, GOLD};
use super::party::name_page;
use super::{choose, Menu, Turn};
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::{flame, friendship, skills};
use crate::game::Game;
use crate::kin::{self, Kin};

/// Most points that training can put into one stat.
const MOST_POINTS: u8 = 20;

/// What the cursor is on. Moves come first, however many the kin has, and the name at the top of the page comes last.
#[derive(Clone, Copy, PartialEq)]
enum Row {
    Move(usize),
    Trait,
    Charm,
    Temper,
    Blaze,
    Name,
}

const AFTER_MOVES: [Row; 5] = [Row::Trait, Row::Charm, Row::Temper, Row::Blaze, Row::Name];

fn row(kin: &Kin, cursor: usize) -> Row {
    match cursor.checked_sub(kin.moves.len()) {
        Some(below) => AFTER_MOVES[below],
        None => Row::Move(cursor),
    }
}

pub(super) fn keys(g: &mut Game, kin: &mut usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let rows = g.party[*kin].moves.len() + AFTER_MOVES.len();
    turn.moved = choose(cursor, rows, pad);
    let party = g.party.len();
    if pad.hit(Pad::RIGHT) {
        (*kin, *cursor, turn.moved) = ((*kin + 1) % party, 0, true);
    }
    if pad.hit(Pad::LEFT) {
        (*kin, *cursor, turn.moved) = ((*kin + party - 1) % party, 0, true);
    }
    if !pad.hit(Pad::A) {
        return;
    }
    turn.open = match row(&g.party[*kin], *cursor) {
        Row::Move(slot) => Some(Menu::Teach(*kin, slot, 0)),
        Row::Charm => Some(Menu::Charm(*kin, 0)),
        Row::Name => Some(name_page(g, *kin)),
        Row::Temper if g.party[*kin].read || g.reads_flames() => g.read_flame((false, *kin)).map(Menu::Flame),
        Row::Temper => {
            g.synth.sfx(Sfx::Bump);
            None
        }
        Row::Trait | Row::Blaze => None,
    };
}

pub(super) fn draw(g: &Game, c: &mut Canvas, kin: usize, cursor: usize) {
    let kin = &g.party[kin];
    let row = row(kin, cursor);
    blank(c, "");
    draw_heading(c, kin, row == Row::Name);
    c.panel(8, 24, 112, 104);
    let top = if kin.nick.is_some() { 26 } else { 30 };
    c.blit(&kin::art::finish(kin.kind as usize, 92, kin.gild), 18, top, false);
    for i in 0..friendship::HEARTS {
        friendship::heart(c, 25 + i as i32 * 18, 57, i < friendship::hearts(kin));
    }
    if kin.nick.is_some() {
        c.text_center(64, 115, kin.species().name, CREAM);
    }
    c.panel(124, 24, 188, 104);
    draw_stats(c, kin, g.ticks as i32);
    draw_nature(c, kin, row);
    skills::art::row(c, 105, kin.kind as usize, &g.flags);
    c.bar(134, 119, 168, kin.xp as f32 / kin.xp_need() as f32, 0x7fc8f0);
    c.panel(8, 132, 304, 104);
    draw_moves(c, kin, row);
    let (about, hint) = explain(g, kin, row);
    c.text(18, 205, &about, CREAM);
    c.text(18, 220, hint, DIM);
}

fn draw_heading(c: &mut Canvas, kin: &Kin, chosen: bool) {
    if chosen {
        c.select(8, 5, text_w(kin.name()) + 8, 15);
    }
    c.text(12, 8, kin.name(), AMBER);
    let types = types_w(kin.species());
    draw_types(c, 308 - types, 8, kin.species());
    c.text_right(300 - types, 8, &format!("Lv{}", kin.level), CREAM);
    if kin.gild {
        c.text(text_w(kin.name()) + 20, 8, "Gilded", GOLD);
    }
}

fn draw_stats(c: &mut Canvas, kin: &Kin, ticks: i32) {
    let stats = [
        ("HP", format!("{}/{}", kin.hp, kin.max_hp())),
        ("Attack", kin.stat(0).to_string()),
        ("Guard", kin.stat(1).to_string()),
        ("Speed", kin.stat(2).to_string()),
    ];
    for (i, (name, value)) in stats.iter().enumerate() {
        let (x, y) = (134 + i as i32 % 2 * 88, 30 + i as i32 / 2 * 12);
        c.text(x, y, name, DIM);
        if kin.read {
            flame::small(c, x + text_w(name) + 3, y + 10, kin.gift[i], ticks + i as i32 * 17);
        }
        c.text_right(x + 80, y, value, CREAM);
    }
}

fn draw_nature(c: &mut Canvas, kin: &Kin, chosen: Row) {
    if chosen == Row::Blaze {
        c.select(128, 103, 180, 15);
    }
    let rows = [
        (Row::Trait, "Trait", kin.talent().info().0.to_string()),
        (Row::Charm, "Charm", CHARMS[kin.charm as usize].name.into()),
        (Row::Temper, "Temper", TEMPERS[kin.temper as usize].0.into()),
        (Row::Blaze, "Blazes up", blazes_at(kin)),
    ];
    for (i, (row, name, value)) in rows.iter().enumerate() {
        let y = 57 + i as i32 * 12;
        if chosen == *row && *row != Row::Blaze {
            c.select(128, y - 2, 180, 15);
        }
        c.text(134, y, name, DIM);
        let nothing = *row == Row::Charm && kin.charm == 0;
        c.text_right(302, y, value, if nothing { DIM } else { CREAM });
    }
}

/// When it takes its next form.
fn blazes_at(kin: &Kin) -> String {
    let species = kin.species();
    let by_level = match species.evo {
        Some((level, _)) if kin.level < level => format!("Level {level}"),
        Some(_) => "Next level".into(),
        None if !species.alt.is_empty() => "Heartstone".into(),
        None => "Fully grown".into(),
    };
    if species.evo.is_some() && !species.alt.is_empty() {
        format!("{by_level} or heart")
    } else {
        by_level
    }
}

fn draw_moves(c: &mut Canvas, kin: &Kin, chosen: Row) {
    for (i, &m) in kin.moves.iter().enumerate() {
        let (m, y) = (&MOVES[m as usize], 139 + i as i32 * 16);
        if chosen == Row::Move(i) {
            c.select(12, y - 2, 296, 16);
        }
        let power = if m.power > 0 { format!("Pow {}", m.power) } else { "-".into() };
        c.chip(18, y + 1, m.ty.color());
        c.text(30, y + 1, m.name, CREAM);
        c.text(150, y + 1, m.ty.name(), m.ty.color());
        c.text(206, y + 1, &power, DIM);
        c.text_right(300, y + 1, &format!("Focus {}", m.cost), AMBER);
    }
}

/// What the chosen row means, and what A does there.
fn explain(g: &Game, kin: &Kin, chosen: Row) -> (String, &'static str) {
    match chosen {
        Row::Move(slot) => (MOVES[kin.moves[slot] as usize].desc.into(), "A: swap move   Left/Right: next kin"),
        Row::Trait => (kin.talent().info().1.into(), "Every kin is born with one trait"),
        Row::Charm => (CHARMS[kin.charm as usize].desc.into(), "A: change charm"),
        Row::Temper => {
            let hint = if kin.read {
                "A: look into its flame again"
            } else if g.reads_flames() {
                "A: read its flame"
            } else {
                "Someone at Baker's Cottage in Wickhollow can read flames"
            };
            (flame::temper(kin), hint)
        }
        Row::Blaze => {
            let (about, hint) = skills::art::about(kin.kind as usize, &g.flags);
            (about.into(), hint)
        }
        Row::Name if kin.nick.is_some() => ("The name painted on its lantern.".into(), "A: paint a name"),
        Row::Name => ("Its lantern has no name on it yet.".into(), "A: paint a name"),
    }
}

pub(super) fn train_keys(g: &mut Game, kin: usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, 4, pad);
    let kin = &mut g.party[kin];
    let (points, max_hp) = (kin.train[*cursor], kin.max_hp());
    if pad.hit(Pad::RIGHT) && kin.points_left() > 0 && kin.train[*cursor] < MOST_POINTS {
        kin.train[*cursor] += 1;
    }
    if pad.hit(Pad::LEFT) && kin.train[*cursor] > 0 {
        kin.train[*cursor] -= 1;
    }
    if kin.alive() {
        kin.hp = (kin.hp + kin.max_hp() - max_hp).clamp(1, kin.max_hp());
    }
    if kin.train[*cursor] != points {
        g.synth.sfx(Sfx::Coin);
    } else if pad.hit(Pad::LEFT | Pad::RIGHT) {
        g.synth.sfx(Sfx::Bump);
    }
}

pub(super) fn draw_train(g: &Game, c: &mut Canvas, kin: usize, cursor: usize) {
    let kin = &g.party[kin];
    blank(c, &format!("Training {}", kin.name()));
    c.text_right(308, 8, &format!("Points left: {}", kin.points_left()), CREAM);
    c.panel(8, 24, 304, 136);
    let (temper, quick, slow) = TEMPERS[kin.temper as usize];
    for (i, name) in ["HP", "Attack", "Guard", "Speed"].iter().enumerate() {
        let y = 36 + i as i32 * 30;
        if i == cursor {
            c.select(12, y - 5, 296, 26);
        }
        c.text(22, y + 1, name, CREAM);
        let value = if i == 0 { kin.max_hp() } else { kin.stat(i - 1) };
        let color = match i {
            _ if quick + 1 == i => AMBER,
            _ if slow + 1 == i => 0x8fb8ff,
            _ => CREAM,
        };
        c.text_right(108, y + 1, &value.to_string(), color);
        for point in 0..MOST_POINTS {
            let color = if point < kin.train[i] { AMBER } else { 0x4a3f70 };
            c.rect(120 + point as i32 * 8, y + 1, 6, 10, color);
        }
        c.text_right(302, y + 1, &kin.train[i].to_string(), DIM);
    }
    c.panel(8, 164, 304, 50);
    c.text(18, 174, "Each level earns a point. Each point adds 1%.", CREAM);
    let about = if quick == 9 {
        "Even temper: no stat stands out.".into()
    } else {
        format!("{temper} temper: quick to {}, slow to {}.", STAT[quick], STAT[slow])
    };
    c.text(18, 190, &about, DIM);
    c.text(12, 222, "Left/Right: move points   B: done", DIM);
}

/// The charms there are to choose from. The first is no charm at all.
fn loose_charms(g: &Game) -> Vec<usize> {
    (0..CHARMS.len()).filter(|&charm| charm == 0 || g.charms[charm] > 0).collect()
}

pub(super) fn charm_keys(g: &mut Game, kin: usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let loose = loose_charms(g);
    turn.moved = choose(cursor, loose.len(), pad);
    if pad.hit(Pad::A) {
        let new = loose[*cursor];
        let old = std::mem::replace(&mut g.party[kin].charm, new as u8) as usize;
        if old > 0 {
            g.charms[old] += 1;
        }
        if new > 0 {
            g.charms[new] -= 1;
        }
        turn.close = true;
    }
}

pub(super) fn draw_charm(g: &Game, c: &mut Canvas, kin: usize, cursor: usize) {
    let kin = &g.party[kin];
    blank(c, &format!("A charm for {}", kin.name()));
    let loose = loose_charms(g);
    c.panel(8, 24, 304, 152);
    let top = window(cursor, loose.len(), 9);
    for (i, &charm) in loose.iter().enumerate().skip(top).take(9) {
        let y = 32 + (i - top) as i32 * 16;
        if i == cursor {
            c.select(12, y - 3, 296, 16);
        }
        c.text(22, y, CHARMS[charm].name, CREAM);
        if charm > 0 {
            c.text_right(298, y, &format!("x{}", g.charms[charm]), DIM);
        }
    }
    c.panel(8, 180, 304, 36);
    c.text(18, 192, CHARMS[loose[cursor.min(loose.len() - 1)]].desc, CREAM);
    c.text(12, 222, &format!("Holding now: {}", CHARMS[kin.charm as usize].name), DIM);
}
