//! Sound, text speed, challenge and the way back to the title.
use super::{choose, sideways, Menu, Turn};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::game::{Game, Go};

#[derive(Clone, Copy)]
enum Row {
    Music,
    Sounds,
    TextSpeed,
    Challenge,
    AlwaysRun,
    /// Only where the shell gave a list of keys to show.
    Controls,
    ReturnToTitle,
}

fn rows(g: &Game) -> Vec<Row> {
    let mut rows = vec![Row::Music, Row::Sounds, Row::TextSpeed, Row::Challenge, Row::AlwaysRun];
    if !g.host.controls.is_empty() {
        rows.push(Row::Controls);
    }
    rows.push(Row::ReturnToTitle);
    rows
}

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let rows = rows(g);
    turn.moved = choose(cursor, rows.len(), pad);
    let (side, chosen) = (sideways(pad), pad.hit(Pad::A));
    let turned = side != 0 || chosen;
    let volume = |now: f32| ((now * 10.0).round() + side as f32).clamp(0.0, 10.0) / 10.0;
    match rows[*cursor] {
        Row::Music => g.synth.music_vol = volume(g.synth.music_vol),
        Row::Sounds => g.synth.sfx_vol = volume(g.synth.sfx_vol),
        Row::TextSpeed => g.fast_text ^= turned,
        Row::Challenge => g.difficulty = (g.difficulty as i32 + side + chosen as i32).rem_euclid(3) as u8,
        Row::AlwaysRun => g.wheels.always ^= turned,
        Row::Controls => turn.open = chosen.then_some(Menu::Controls),
        Row::ReturnToTitle => {
            if chosen {
                turn.leave = true;
                return g.fade_to(Go::Title);
            }
        }
    }
    if side != 0 {
        g.synth.sfx(Sfx::Blip);
    }
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    let volume = |now: f32| format!("< {} >", (now * 10.0).round() as i32);
    let either = |now: bool, yes: &str, no: &str| format!("< {} >", if now { yes } else { no });
    let rows = rows(g);
    c.panel(60, 50, 200, 16 + rows.len() as i32 * 18);
    for (i, row) in rows.into_iter().enumerate() {
        let (name, value) = match row {
            Row::Music => ("Music", volume(g.synth.music_vol)),
            Row::Sounds => ("Sounds", volume(g.synth.sfx_vol)),
            Row::TextSpeed => ("Text speed", either(g.fast_text, "Fast", "Normal")),
            Row::Challenge => ("Challenge", format!("< {} >", ["Gentle", "Standard", "Fierce"][g.difficulty as usize])),
            Row::AlwaysRun => ("Always run", either(g.wheels.always, "Yes", "No")),
            Row::Controls => ("Controls", String::new()),
            Row::ReturnToTitle => ("Return to title", String::new()),
        };
        let y = 60 + i as i32 * 18;
        if i == cursor {
            c.select(64, y - 3, 192, 17);
        }
        c.text(74, y, name, CREAM);
        c.text_right(246, y, &value, AMBER);
    }
}
