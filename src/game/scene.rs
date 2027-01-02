//! The picture of a place: ground, figures, light, weather and the small signs over it.
use super::figures::slide;
use super::{Event, Game};
use crate::battle::arena::weather;
use crate::data::Weather;
use crate::engine::gfx::{lerp, text_w, AMBER, CREAM, PH, PW, RES, W};
use crate::features::hooks;
use crate::story;
use crate::world::maps::{Biome, Entity, F_END};
use crate::world::tiles::{self, P};

/// How far the player sees in the dark with nobody's help.
const LAMP: f64 = 74.0;

impl Game {
    /// How far the step being taken has got, in 48ths. Standing still counts as having arrived.
    pub(crate) fn step_done(&self) -> i32 {
        if self.stride > 0 {
            self.stride
        } else {
            48
        }
    }

    /// Where the player's lantern hangs. A tile is 16 across.
    pub(crate) fn lantern_at(&self) -> (i32, i32) {
        let hero = slide(self.from, (self.x, self.y), self.step_done());
        (hero.0 / RES + 8, hero.1 / RES + 6)
    }

    pub(super) fn draw_world(&mut self) {
        let mut now = std::time::Instant::now();
        let (m, t) = (self.this_map(), self.ticks as i32);
        self.settle_ground();
        let hero = slide(self.from, (self.x, self.y), self.step_done());
        let (left, top) = self.camera(hero);
        self.canvas.clear(if m.biome.roofed() { 0x1a1430 } else { 0x3f7a55 });
        self.canvas.org = (-left, -top);
        self.canvas.blit_solid(&self.ground[(t / 32 % 2) as usize], 0, 0);
        self.ph[2] += now.elapsed().as_nanos();
        now = std::time::Instant::now();
        self.lend(|g, c| hooks::floor(g, c, t));
        self.ph[3] += now.elapsed().as_nanos();
        // A few tiles more than fit, for whatever is taller or wider than one.
        let columns = left / P - 2..=(left + PW) / P + 2;
        let rows = top / P - 2..=(top + PH) / P + 2;
        let on_screen = (hero.0 - left, hero.1 - top);
        now = std::time::Instant::now();
        for figure in self.figures(columns, rows) {
            self.canvas.org = (figure.x - left, figure.y - top);
            let front = figure.depth > hero.1;
            self.draw_figure(figure, (on_screen.0 + 16, on_screen.1 + 6), front);
        }
        self.ph[4] += now.elapsed().as_nanos();
        now = std::time::Instant::now();
        self.canvas.org = (-left, -top);
        self.lend(|g, c| hooks::paint(g, c, t));
        self.canvas.org = (0, 0);
        self.ph[5] += now.elapsed().as_nanos();
        now = std::time::Instant::now();
        self.draw_light(on_screen, (left, top));
        self.ph[6] += now.elapsed().as_nanos();
        now = std::time::Instant::now();
        self.draw_moment((left, top));
        self.draw_signs();
        self.ph[7] += now.elapsed().as_nanos();
    }

    /// The ground is painted once for each map, and again when something on it changes.
    fn settle_ground(&mut self) {
        let (m, key) = (self.this_map(), (self.map, self.changes()));
        if self.ground_map != key {
            self.ground = tiles::ground(m, &self.flags);
            self.ground_map = key;
            (self.props.grass, self.props.reeds) = (tiles::tuft(false, m.biome), tiles::tuft(true, m.biome));
        }
    }

    /// Which conditional things are there, for the parts of the ground that change with them.
    fn changes(&self) -> u64 {
        self.this_map().entities.iter().fold(1, |h: u64, e| {
            if let Entity::If(w, ..) = &e.2 {
                h << 1 ^ h >> 60 ^ w.holds(&self.flags) as u64
            } else {
                h
            }
        })
    }

    /// The top left corner of the view, in real pixels. It follows the player, but not past the map's edge.
    fn camera(&self, hero: (i32, i32)) -> (i32, i32) {
        let along = |at: i32, map: i32, view: i32| {
            if map <= view {
                (map - view) / 2
            } else {
                (at - view / 2 + P / 2).clamp(0, map - view)
            }
        };
        let (m, ahead) = (self.this_map(), self.wheels.lead);
        (along(hero.0 + ahead.0 as i32, m.w() * P, PW), along(hero.1 + ahead.1 as i32, m.h() * P, PH))
    }

    /// Unlit regions stay cold and muted, dark places show only what the lamp reaches, and weather passes over it all.
    fn draw_light(&mut self, hero: (i32, i32), (left, top): (i32, i32)) {
        let (m, t) = (self.this_map(), self.ticks as i32);
        let lit = self.flags[m.lit_by];
        if self.hushed() {
            let gloomy = matches!(m.biome, Biome::Marsh | Biome::Tower);
            self.canvas.fade(0x5a6490, if gloomy { 0.42 } else { 0.30 });
        }
        self.canvas.org = (-left, -top);
        self.lend(|g, c| hooks::light(g, c, t));
        self.canvas.org = (0, 0);
        if m.dark {
            let bright = self.flags[F_END] && m.biome == Biome::Tower;
            let reach = if bright { 400.0 } else { (LAMP + hooks::lamp(self)) as f32 };
            self.lamplight(hero.0 + 16, hero.1 + 12, reach);
        }
        let sky = if m.biome == Biome::Marsh && lit {
            Weather::Clear
        } else {
            story::sky(self.map)
        };
        weather(&mut self.canvas, sky, m.biome == Biome::Snow, t, PH);
    }

    /// Whatever the event at the front of the queue shows.
    fn draw_moment(&mut self, (left, top): (i32, i32)) {
        match self.events.front() {
            // A freshly lit beacon washes the place with colour.
            Some(Event::Light(_, frame)) => {
                let glow = 1.0 - ((frame - 60).abs() as f32 / 60.0).min(1.0);
                self.canvas.fade(0xfff0c0, glow);
            }
            Some(Event::Emote(x, y, _)) => {
                let (x, y) = ((x * P - left) / RES, (y * P - top) / RES - 24);
                self.canvas.panel(x + 1, y, 14, 15);
                self.canvas.text(x + 7, y + 3, "!", AMBER);
            }
            Some(&Event::Evolve(kin, frame, form, heartstone)) => self.draw_evolve(kin, frame, form, heartstone),
            _ => {}
        }
        self.canvas.org = (-left, -top);
        hooks::over(self, self.ticks as i32);
        self.canvas.org = (0, 0);
    }

    fn draw_signs(&mut self) {
        let undisturbed = self.dialog.is_none() && self.menu.is_empty();
        if self.banner > 0 && undisturbed {
            let name = self.place_name(self.map);
            let y = -26 + (self.banner.min(130 - self.banner) * 3).min(32);
            self.canvas.panel(6, y, text_w(name) + 28, 22);
            self.canvas.text(20, y + 6, name, CREAM);
        }
        if undisturbed {
            self.host.draw_failing(&mut self.canvas);
            self.lend(hooks::signs);
        }
        if self.toast.0 > 0 {
            let words = &self.toast.1;
            let width = text_w(words) + 24;
            self.canvas.panel(W - width - 6, 6, width, 22);
            self.canvas.text(W - width + 6, 12, words, CREAM);
        }
    }

    fn lamplight(&mut self, lx: i32, ly: i32, r: f32) {
        const B: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
        let fl = (self.ticks as f32 * 0.09).sin() * 2.0;
        // Squared distances at which each dither cell steps down a shade, so the inner loop
        // needs only integer compares. This covers the whole screen every frame on handhelds.
        let r = r * RES as f32;
        let edge: [[i32; 4]; 16] = std::array::from_fn(|b| {
            std::array::from_fn(|q| {
                let d = ((q as f32 + 1.0 - B[b] / 16.0) / 5.5 + 0.5) * r - fl;
                (d * d) as i32
            })
        });
        let far = edge.iter().map(|e| e[3]).max().unwrap_or(0);
        for y in 0..PH {
            let dy2 = (y - ly) * (y - ly);
            let row = &mut self.canvas.px[(y * PW) as usize..((y + 1) * PW) as usize];
            let cells = &edge[((y & 3) * 4) as usize..((y & 3) * 4 + 4) as usize];
            for (x, p) in row.iter_mut().enumerate() {
                let d2 = (x as i32 - lx) * (x as i32 - lx) + dy2;
                let (c, k) = if d2 >= far {
                    (0x140f2c, 220)
                } else {
                    let e = &cells[x & 3];
                    let q =
                        (d2 >= e[0]) as usize + (d2 >= e[1]) as usize + (d2 >= e[2]) as usize + (d2 >= e[3]) as usize;
                    [(0xffd070, 18), (0x140f2c, 60), (0x140f2c, 118), (0x140f2c, 172), (0x140f2c, 220)][q]
                };
                *p = 0xff000000 | lerp(*p & 0xffffff, c, k);
            }
        }
    }
}
