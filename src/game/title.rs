//! The title screen: going on, or beginning a new game. With a save, the hill shows how that journey is going: who
//! travels along, how much of the Hush is left and what time of the story's day it is.
use crate::data::{look, FIRST_KIN};
use crate::engine::audio::Sfx;
use crate::engine::gfx::{mix, Canvas, Rgb, AMBER, CREAM, DIM, INK, PH, PW, RES};
use crate::engine::pad::Pad;
use crate::features::wardrobe;
use crate::game::{Event, Game, Go, Mode};
use crate::kin;
use crate::world::maps::{F_BEACON, F_END};

/// The Long Watch has been won.
const WATCH_WON: usize = crate::flags::watch::WON;

/// Where the lighthouse stands, in real pixels.
const TOWER: i32 = 524;

impl Game {
    pub(super) fn title(&mut self, pad: &Pad) {
        if self.host.open {
            if pad.hit(!0) {
                self.host.open = false;
                self.synth.sfx(Sfx::Ok);
            }
            return;
        }
        let Mode::Title(cursor) = &mut self.mode else { return };
        let has_save = self.saved.is_some();
        if has_save && (pad.hit(Pad::UP) || pad.hit(Pad::DOWN)) {
            *cursor = 1 - *cursor;
            self.synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::A) || pad.hit(Pad::START) {
            let goes_on = has_save && *cursor == 0;
            self.synth.sfx(Sfx::Ok);
            self.host.notice.clear();
            if !goes_on {
                self.begin(pad);
            }
            self.fade_to(Go::Warp(self.map, self.x, self.y, self.dir));
        }
    }

    /// A new game, which keeps the player's settings.
    fn begin(&mut self, pad: &Pad) {
        let mut game = Game::new(self.rng.0 ^ self.ticks, None);
        (game.synth.music_vol, game.synth.sfx_vol) = (self.synth.music_vol, self.synth.sfx_vol);
        game.fast_text = self.fast_text;
        game.difficulty = self.difficulty;
        game.wheels.always = self.wheels.always;
        game.drawing = self.drawing;
        game.stats = self.stats;
        game.pad = pad.clone();
        game.host = std::mem::take(&mut self.host);
        *self = game;
        self.say(
            "Long ago, the island of Tarnholm kept three beacons, and the kin of light came gladly to its shores.\n\
            Then the Hush rolled in from the sea. One by one, the beacons went dark.\n\
            This morning, Nana Tallow has asked for you.",
        );
        self.events.push_back(Event::Do(wardrobe::first_look));
    }

    /// How the island looks, from how far the saved story has come.
    fn weather(&self) -> Weather {
        let lit = [0, 1, 2].map(|beacon| self.saved.is_some() && self.flags[F_BEACON + beacon]);
        if self.saved.is_none() {
            Weather { fog: 0, ..DUSK }
        } else if self.flags[WATCH_WON] {
            Weather { lit, ..DAY }
        } else if self.flags[F_END] {
            Weather { lit, ..DAWN }
        } else {
            Weather { lit, fog: 3 - lit.iter().filter(|lit| **lit).count() as i32, ..DUSK }
        }
    }

    pub(super) fn draw_title(&mut self, cursor: usize) {
        let weather = self.weather();
        let hero = self.saved.is_some().then(|| self.figure(look::HERO));
        let c = &mut self.canvas;
        if self.host.open {
            return self.host.draw_controls(c);
        }
        let t = self.ticks as f32;
        draw_sky(c, &weather, self.ticks as i32);
        draw_hill(c, far_hill, weather.far.0, weather.far.1);
        draw_beacons(c, &weather, self.ticks as i32);
        draw_beam(c, t);
        draw_hill(c, |x| 194.0 + (x * 0.016 + 2.0).sin() * 9.0, weather.near.0, weather.near.1);
        draw_lighthouse(c);
        draw_hush(c, weather.fog, t);
        let friends: Vec<(usize, bool)> = if hero.is_some() && !self.party.is_empty() {
            self.party.iter().map(|kin| (kin.kind as usize, kin.gild)).collect()
        } else {
            FIRST_KIN.iter().map(|kind| (*kind as usize, false)).collect()
        };
        if let Some(hero) = hero {
            c.ellipse(18, 199, 7, 2, INK, 0.35);
            c.blit(&hero[1][0], 6, 177, false);
            c.org = (10 * RES, 186 * RES);
            wardrobe::art::lantern(c, self.wardrobe.outfit(), (-1, 6));
            c.org = (0, 0);
        }
        for (i, (kind, gild)) in friends.into_iter().enumerate() {
            let hop = ((t * 0.05 + i as f32 * 2.1).sin().max(0.0) * 5.0) as i32;
            let (x, y) = (34 + i as i32 * 32, (i as i32 % 2) * 4);
            c.ellipse(x + 12, 195 + y, 9, 2, INK, 0.35);
            c.blit(&kin::art::finish(kind, 24, gild), x, 172 + y - hop, false);
        }
        c.text_big(160, 34, "Lanternkin", 4, AMBER);
        c.text_center(160, 82, "A small light goes a long way", CREAM);
        self.host.draw_notice(c);
        let entries: &[&str] = if self.saved.is_some() { &["Continue", "New game"] } else { &["Begin"] };
        for (i, entry) in entries.iter().enumerate() {
            let y = 206 + i as i32 * 15;
            if i == cursor {
                c.text_center(160, y, &format!("> {entry} <"), AMBER);
            } else {
                c.text_center(160, y, entry, DIM);
            }
        }
    }
}

struct Weather {
    sky: (Rgb, Rgb),
    stars: i32,
    /// The hills: each with its edge.
    far: (Rgb, Rgb),
    near: (Rgb, Rgb),
    /// Which of the three beacons burn.
    lit: [bool; 3],
    /// Banks of the Hush that still lie on the island.
    fog: i32,
}

/// Until the first story is over.
const DUSK: Weather = Weather {
    sky: (0x1a1440, 0xe07a5a),
    stars: 70,
    far: (0x4a3468, 0x6a4a80),
    near: (0x2a2048, 0x43336a),
    lit: [false; 3],
    fog: 3,
};
/// Once the Tallow Light burns.
const DAWN: Weather = Weather {
    sky: (0x3a3f8a, 0xffb878),
    stars: 24,
    far: (0x6a5a90, 0x9a80a8),
    near: (0x33305e, 0x565088),
    fog: 0,
    ..DUSK
};
/// After the Long Watch.
const DAY: Weather = Weather {
    sky: (0x2f6aa8, 0xffe0a0),
    stars: 0,
    far: (0x5a9088, 0x8ac0a0),
    near: (0x2a5050, 0x4a8068),
    fog: 0,
    ..DUSK
};

/// The beacons on the far hill, those that burn.
fn draw_beacons(c: &mut Canvas, weather: &Weather, t: i32) {
    for (i, lit) in weather.lit.into_iter().enumerate() {
        let x = [176, 206, 236][i];
        let y = far_hill(x as f32) as i32 - 5;
        if lit {
            let flicker = (t / 9 + i as i32) % 2;
            c.ellipse(x, y - 4, 9 + flicker, 9 + flicker, 0xffd070, 0.28);
            c.ellipse(x, y - 4, 4, 5, 0xffb040, 0.8);
            c.ellipse(x, y - 3, 2, 3, 0xfff6c0, 1.0);
            c.rect(x - 2, y + 1, 5, 6, INK);
        }
    }
}

/// The Hush, drifting over the hills.
fn draw_hush(c: &mut Canvas, banks: i32, t: f32) {
    for bank in 0..banks {
        for puff in 0..9 {
            let phase = t * 0.006 + (bank * 5 + puff) as f32;
            let x = puff * 40 + bank * 14 + (phase.sin() * 10.0) as i32 - 10;
            let y = 158 + bank * 9 + ((phase * 1.7).cos() * 3.0) as i32;
            c.ellipse(x, y, 30, 8, [0x8f97ba, 0xb4bad4, 0xa2a9c8][(puff % 3) as usize], 0.22);
        }
    }
}

/// The sky, and its stars, which twinkle.
fn draw_sky(c: &mut Canvas, weather: &Weather, t: i32) {
    for y in 0..PH {
        c.fine(0, y, PW, 1, mix(weather.sky.0, weather.sky.1, ((y / 8 * 8) as f32 / 400.0).powf(1.6).min(1.0)));
    }
    for i in 0..weather.stars {
        if (t / 20 + i) % 9 == 0 {
            continue;
        }
        let (x, y) = ((i * 147 + 23) % PW, (i * 83 + 11) % 230);
        c.dot(x, y, 0xfff2d0);
        if i % 5 == 0 {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                c.dot(x + dx, y + dy, 0xc9b0c8);
            }
        }
    }
}

/// The top of the ridge behind the lighthouse.
fn far_hill(x: f32) -> f32 {
    168.0 + (x * 0.02).sin() * 12.0 + (x * 0.05).sin() * 5.0
}

/// `height` gives the top of the hill for each place across the screen.
fn draw_hill(c: &mut Canvas, height: impl Fn(f32) -> f32, color: u32, edge: u32) {
    for x in 0..PW {
        let top = (RES as f32 * height(x as f32 / RES as f32)) as i32;
        c.fine(x, top, 1, PH, color);
        c.fine(x, top, 1, 3, edge);
    }
}

/// A soft wedge of light swinging around the lamp.
fn draw_beam(c: &mut Canvas, t: f32) {
    let (lamp_x, lamp_y) = (TOWER as f32, 236.0);
    let lean = (t * 0.012).sin() * 0.24;
    for y in 40..PH {
        for x in 0..505 {
            let (dx, dy) = (lamp_x - x as f32, y as f32 - lamp_y);
            let off = (dy / dx - lean).abs();
            if off < 0.13 {
                let strength = (1.0 - off / 0.13).min(0.55) * (1.0 - dx / 560.0);
                if strength > 0.0 {
                    c.blend_dot(x, y, 0xffe9a0, (strength * 250.0) as u32);
                }
            }
        }
    }
}

fn draw_lighthouse(c: &mut Canvas) {
    // The tower, in red and white bands that widen towards the ground.
    for y in 248..376 {
        let half = 14 + (y - 248) / 9;
        let red = ((y - 248) / 26) % 2 == 1;
        let (color, shade, shine) = if red {
            (0xb85a5a, 0x7f3f55, 0xd8807a)
        } else {
            (0xe8dcd0, 0xb0a0b0, 0xfff8ec)
        };
        c.fine(TOWER - half - 2, y, half * 2 + 4, 1, INK);
        c.fine(TOWER - half, y, half * 2, 1, color);
        c.fine(TOWER - half, y, half / 3, 1, shine);
        c.fine(TOWER + half / 3, y, half * 2 / 3, 1, shade);
    }
    // Its door, the gallery and the lamp room.
    c.rounded(515, 340, 18, 36, 8, INK);
    c.rounded(518, 344, 12, 32, 6, 0x5a3a48);
    c.fine(500, 246, 48, 6, INK);
    c.fine(502, 246, 44, 3, 0xd8807a);
    c.fine(506, 220, 36, 26, INK);
    c.fine(509, 223, 30, 22, 0xffe27a);
    c.fine(514, 226, 20, 16, 0xfffbe0);
    for x in [514, 524, 533] {
        c.fine(x, 221, 1, 25, 0x7a5a40);
    }
    // The roof, and the glow round it all.
    for y in 0..14 {
        let half = 4 + y * 3 / 2;
        c.fine(TOWER - half - 1, 207 + y, half * 2 + 2, 1, INK);
        if y > 1 {
            c.fine(TOWER - half + 1, 207 + y, half * 2 - 2, 1, if y < 5 { 0xd8807a } else { 0xb85a5a });
        }
    }
    for r in [28, 19, 11] {
        c.ellipse(262, 117, r, r, 0xffe9a0, 0.15);
    }
}
