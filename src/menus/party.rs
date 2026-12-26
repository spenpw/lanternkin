//! The party: the list, what can be done with one of them, and choosing its moves.
use super::parts::draw_party;
use super::{choose, Menu, Turn};
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::hooks;
use crate::features::{lessons, names::Naming};
use crate::game::{Event, Game};

pub(super) fn keys(g: &mut Game, cursor: &mut usize, item: Option<usize>, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, g.party.len(), pad);
    if pad.hit(Pad::A) {
        match item {
            Some(item) => use_item(g, item, *cursor, turn),
            None => turn.open = Some(Menu::PartyAct(*cursor, 0)),
        }
    }
}

fn use_item(g: &mut Game, item: usize, kin: usize, turn: &mut Turn) {
    let grown = g.party[kin].species().alt.iter().find(|a| a.0 == item).map(|a| a.1);
    if let (true, true, Some(form)) = (g.bag[item] > 0, g.party[kin].alive(), grown) {
        g.bag[item] -= 1;
        hooks::used(g, item);
        turn.leave = true;
        g.events.push_front(Event::Evolve(kin, 0, form, true));
    } else if g.bag[item] > 0 && g.party[kin].can_use(item) {
        g.bag[item] -= 1;
        g.party[kin].apply(item);
        hooks::used(g, item);
        g.synth.sfx(Sfx::Heal);
        turn.close |= g.bag[item] == 0 || hooks::bars(g, "Bag").is_some();
    } else {
        g.synth.sfx(Sfx::Bump);
    }
}

/// What can be done with the kin at this place in the party, and how. Gilding takes a brush, so it comes last.
type Action = (&'static str, fn(&mut Game, usize) -> Option<Menu>);
const ACTIONS: [Action; 7] = [
    ("Details", |_, kin| Some(Menu::Info(kin, 0))),
    ("Train", |_, kin| Some(Menu::Train(kin, 0))),
    ("Charm", |_, kin| Some(Menu::Charm(kin, 0))),
    ("Teach", |_, kin| Some(Menu::Lesson(lessons::Page::Book(0, Some(kin))))),
    ("Name", |g, kin| Some(name_page(g, kin))),
    ("Lead party", |g, kin| {
        let kin = g.party.remove(kin);
        g.party.insert(0, kin);
        None
    }),
    ("Gild", |g, kin| {
        g.gild(kin);
        None
    }),
];

fn actions(g: &Game) -> &'static [Action] {
    &ACTIONS[..ACTIONS.len() - !g.has_brush() as usize]
}

/// The page for painting another name on a kin's lantern.
pub(super) fn name_page(g: &Game, kin: usize) -> Menu {
    Menu::Name(Naming::new((false, kin), &g.party[kin], false, g.reads_flames()))
}

pub(super) fn action_keys(g: &mut Game, kin: usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let actions = actions(g);
    // The row below them all is "Cancel".
    turn.moved = choose(cursor, actions.len() + 1, pad);
    if pad.hit(Pad::A) {
        turn.close = true;
        turn.open = actions.get(*cursor).and_then(|action| action.1(g, kin));
    }
}

pub(super) fn teach_keys(g: &mut Game, kin: usize, slot: usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let known = g.party[kin].known();
    turn.moved = choose(cursor, known.len(), pad);
    if pad.hit(Pad::A) && !known.is_empty() {
        let wanted = known[*cursor];
        let moves = &mut g.party[kin].moves;
        // A move it already uses changes places.
        if let Some(other) = moves.iter().position(|&m| m == wanted) {
            moves.swap(slot, other);
        } else {
            moves[slot] = wanted;
        }
        turn.close = true;
    }
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize, item: Option<usize>) {
    let title = item.map_or("Your kin".to_string(), |item| format!("Use {} on whom?", ITEMS[item].name));
    draw_party(c, &g.party, cursor, &title, g.ticks);
    let Some(heartstone) = item.filter(|item| *item >= FERNHEART) else { return };
    for (i, kin) in g.party.iter().enumerate().filter(|(_, kin)| kin.alive()) {
        let (words, color) = if kin.can_use(heartstone) { ("It stirs!", AMBER) } else { ("No change", DIM) };
        c.text(136, 42 + i as i32 * 35, words, color);
    }
}

pub(super) fn draw_actions(g: &Game, c: &mut Canvas, cursor: usize) {
    let names = actions(g).iter().map(|action| action.0).chain(["Cancel"]);
    c.panel(214, 78, 98, 9 + names.clone().count() as i32 * 17);
    for (i, name) in names.enumerate() {
        let y = 85 + i as i32 * 17;
        if i == cursor {
            c.select(218, y - 2, 90, 16);
        }
        c.text(226, y + 1, name, if i == cursor { AMBER } else { CREAM });
    }
}

pub(super) fn draw_teach(g: &Game, c: &mut Canvas, kin: usize, cursor: usize) {
    let known = g.party[kin].known();
    c.panel(150, 20, 164, 200);
    c.text(160, 27, "Known moves", AMBER);
    let top = cursor.saturating_sub(9);
    for (i, &m) in known.iter().enumerate().skip(top).take(10) {
        let (m, y) = (&MOVES[m as usize], 43 + (i - top) as i32 * 15);
        if i == cursor {
            c.select(154, y - 2, 156, 15);
        }
        c.chip(160, y, m.ty.color());
        c.text(172, y, m.name, CREAM);
        c.text_right(304, y, &m.cost.to_string(), AMBER);
    }
    if let Some(&m) = known.get(cursor) {
        for (i, line) in wrap(MOVES[m as usize].desc, 144).iter().take(2).enumerate() {
            c.text(160, 190 + i as i32 * 13, line, DIM);
        }
    }
}
