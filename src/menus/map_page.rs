//! The map from the main menu. Drawing it is the business of world/worldmap; this gathers what goes on it.
use super::Turn;
use crate::data::*;
use crate::engine::pad::Pad;
use crate::features::{skills, solmark};
use crate::game::Game;
use crate::world::maps::MAPS;
use crate::world::worldmap::{self, Favour, View, PLACES};

fn view(g: &Game) -> View {
    let favour = |quest: usize| {
        let (have, need) = g.progress(quest);
        let line = format!("{} - {}", QUESTS[quest].name, g.goal_line(quest));
        Favour { quest, state: g.quests[quest].0, ready: have >= need, line }
    };
    let relit = |map: usize| g.relit_on(map).map(move |keeper| (worldmap::place_of(map), keeper));
    View {
        inside: g.place_name(g.map),
        outfit: *g.wardrobe.outfit(),
        flags: g.flags.to_vec(),
        been: g.been.clone(),
        map: solmark::moored(g),
        favours: (0..QUESTS.len()).map(favour).collect(),
        gathered: g.gathered().map(|(map, kind)| (worldmap::place_of(map), kind)),
        relit: (0..MAPS.len()).filter(|&map| g.been[map]).flat_map(relit).collect(),
    }
}

pub(super) fn keys(g: &mut Game, pad: &Pad, turn: &mut Turn) {
    let view = view(g);
    turn.moved = g.chart.steer(pad, &view);
    g.chart.tick();
    if pad.hit(Pad::A) {
        g.fly_to(PLACES[g.chart.cur].map);
    }
}

pub(super) fn draw(g: &mut Game) {
    let view = view(g);
    g.chart.draw(&mut g.canvas, &view, g.ticks as i32);
    if let Some(hint) = g.fly_hint(PLACES[g.chart.cur].map) {
        skills::art::hint(&mut g.canvas, hint);
    }
}
