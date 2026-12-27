//! The journal: every kind of kin, then the gold leaf with its prizes, then the pages at the back.
use super::parts::{blank, draw_types, FAINT, GOLD};
use super::{choose, sideways, Menu, Turn};
use crate::data::*;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features;
use crate::features::{evening, leaf, skills};
use crate::game::Game;
use crate::kin;
use crate::world::maps::*;

/// How many kinds the list shows at once.
const ROWS: usize = 13;

/// The kinds with a row in the journal. A legend of the new story has none until the player has seen it.
pub(crate) fn kinds(g: &Game) -> Vec<usize> {
    (0..SPECIES.len()).filter(|&kind| kind < N_COMMON || g.seen[kind]).collect()
}

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let kinds = kinds(g).len();
    turn.moved = choose(cursor, kinds, pad);
    if pad.hit(Pad::RIGHT) {
        *cursor = (*cursor + ROWS).min(kinds - 1);
        turn.moved = true;
    }
    if pad.hit(Pad::LEFT) {
        *cursor = cursor.saturating_sub(ROWS);
        turn.moved = true;
    }
    if pad.hit(Pad::A) {
        turn.open = Some(Menu::Leaf(leaf::first(g)));
    }
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    let kinds = kinds(g);
    blank(c, "Kin journal");
    let prize = g.leaves_waiting() > 0;
    let hint = if prize { "A: gold leaf, a prize!" } else { "A: gold leaf" };
    c.text(96, 8, hint, if prize && (g.ticks / 16).is_multiple_of(2) { GOLD } else { DIM });
    let friends = g.friend.iter().filter(|friend| **friend).count();
    c.text_right(308, 8, &format!("Friends {friends}/{}", kinds.len()), CREAM);
    c.panel(8, 24, 122, 210);
    let top = cursor.saturating_sub(6).min(kinds.len() - ROWS);
    for (row, &kind) in kinds.iter().enumerate().skip(top).take(ROWS) {
        let y = 30 + (row - top) as i32 * 15;
        if row == cursor {
            c.select(12, y - 2, 114, 15);
        }
        c.text(16, y, &format!("{:03}", kind + 1), DIM);
        let color = match () {
            _ if g.friend[kind] => AMBER,
            _ if g.seen[kind] => CREAM,
            _ => FAINT,
        };
        c.text(42, y, if g.seen[kind] { SPECIES[kind].name } else { "- - -" }, color);
    }
    c.panel(134, 24, 178, 210);
    let chosen = kinds[cursor.min(kinds.len() - 1)];
    if g.seen[chosen] {
        draw_entry(c, chosen, g.friend[chosen]);
    } else {
        c.text_big(223, 88, "?", 4, DIM);
    }
}

fn draw_entry(c: &mut Canvas, kind: usize, friend: bool) {
    let species = &SPECIES[kind];
    c.blit(&kin::art::sprite(kind, 96), 175, 30, false);
    c.text(144, 130, species.name, AMBER);
    draw_types(c, 144, 144, species);
    let note = if friend {
        species.note
    } else {
        "You've only met in passing. Befriend one to learn more."
    };
    for (i, line) in wrap(note, 162).iter().take(4).enumerate() {
        c.text(144, 158 + i as i32 * 13, line, CREAM);
    }
    for (i, line) in wrap(&habitat(kind), 162).iter().take(2).enumerate() {
        c.text(144, 210 + i as i32 * 12, line, DIM);
    }
}

/// Where to look for a kin.
fn habitat(kind: usize) -> String {
    let lives_on = |(number, map): (usize, &Map)| {
        skills::lives_in_water(number, kind)
            || map.wild.iter().any(|wild| wild.0 as usize == kind)
            || evening::comes_out(number, kind)
            || map
                .entities
                .iter()
                .any(|ent| matches!(ent.2.core(), Entity::Guardian(sp, ..) if *sp as usize == kind))
    };
    // Cousins across the sea are for the player to find out about.
    let told = |number: usize| kind >= FIRST_OF_SOLMARK || !in_solmark(number);
    let places: Vec<&str> = MAPS
        .iter()
        .enumerate()
        .filter(|map| told(map.0) && lives_on(*map))
        .map(|(_, map)| map.name)
        .collect();
    if !places.is_empty() {
        return format!("Found: {}", places.join(", "));
    }
    for before in SPECIES.iter() {
        if let Some((level, _)) = before.evo.filter(|evo| evo.1 as usize == kind) {
            return format!("From {} at level {level}", before.name);
        }
        if let Some((heartstone, _)) = before.alt.iter().find(|alt| alt.1 as usize == kind) {
            return format!("From {} with {}", before.name, a(ITEMS[*heartstone].name));
        }
    }
    match kind as u16 {
        WICKERLORN => "Found: Farwick".into(),
        STILLWICK => "Found: Wickhollow".into(),
        first if FIRST_KIN.contains(&first) => "Found: Nana Tallow's hearth".into(),
        _ => String::new(),
    }
}

// Left and Right turn from the gold leaf through the open pages at the back and round to it again.

fn open_pages(g: &Game) -> Vec<usize> {
    features::pages()
        .iter()
        .enumerate()
        .filter(|(_, page)| (page.open)(g))
        .map(|(number, _)| number)
        .collect()
}

pub(super) fn leaf_keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let pages = open_pages(g);
    let next = match sideways(pad) {
        0 => None,
        1 => pages.first(),
        _ => pages.last(),
    };
    if let Some(page) = next {
        turn.close = true;
        turn.open = Some(Menu::Page(*page));
    } else {
        (turn.moved, turn.leave) = g.leaf_page(cursor, pad);
    }
}

pub(super) fn draw_leaf(g: &Game, c: &mut Canvas, cursor: usize) {
    let view = leaf::View { pages: g.pages(), taken: g.leaf, bag: g.bag };
    leaf::draw(c, &view, cursor, g.ticks as i32);
    if !open_pages(g).is_empty() {
        c.text_right(308, 224, "< > turn", DIM);
    }
}

pub(super) fn page_keys(g: &mut Game, page: usize, pad: &Pad, turn: &mut Turn) {
    let by = sideways(pad);
    if by == 0 {
        if !turn.close {
            (features::pages()[page].keys)(g, pad);
        }
        return;
    }
    let pages = open_pages(g);
    let here = pages.iter().position(|open| *open == page).unwrap_or(0);
    let next = here.checked_add_signed(by as isize).and_then(|next| pages.get(next));
    turn.close = true;
    turn.open = Some(next.map_or_else(|| Menu::Leaf(leaf::first(g)), |page| Menu::Page(*page)));
}

pub(super) fn draw_page(g: &Game, c: &mut Canvas, page: usize) {
    let page = features::pages()[page];
    blank(c, page.title);
    c.text_right(308, 8, "< >", AMBER);
    (page.draw)(g, c, g.ticks as i32);
}
