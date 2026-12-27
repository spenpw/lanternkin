//! The picture of a battle: both kin, what is flying about, the plates with their names, and the box at the bottom.
use super::*;
use crate::menus::{draw_party, draw_types, types_w};
use std::f32::consts::PI;

/// Something that can't be chosen.
const FADED: u32 = 0x7a6f98;

impl Arena {
    pub fn draw(&self, c: &mut Canvas, bag: &[i32; N_ITEMS], t: u64) {
        c.px.copy_from_slice(&self.backdrop);
        // From the back to the front.
        for side in [FOE, FOE_TOO, PLAYER_TOO, PLAYER].into_iter().filter(|&place| place < self.shown.len()) {
            if self.shown[side].visible {
                self.draw_kin(c, side, t);
            }
        }
        self.draw_strike(c);
        self.draw_lamp(c);
        weather(c, self.sky, self.snow, t as i32, 360);
        if self.sky != Weather::Clear {
            let w = text_w(self.sky.name()) + 16;
            c.panel(W - w - 6, 8, w, 20);
            c.text(W - w + 2, 13, self.sky.name(), CREAM);
        }
        for side in 0..self.shown.len() {
            if self.shown[side].visible && self.battle.pair {
                self.draw_small_plate(c, side);
            } else if self.shown[side].visible {
                self.draw_plate(c, side);
            }
        }
        self.draw_pointer(c, t);
        self.draw_note(c);
        c.panel(0, 180, W, 60);
        match self.ui {
            Ui::Play => self.draw_message(c),
            Ui::Command => self.draw_commands(c),
            Ui::Fallen => self.draw_fallen(c),
            Ui::Fight => self.draw_moves(c, self.cursor),
            Ui::Aim(slot) => self.draw_moves(c, slot),
            Ui::Bag => self.draw_bag(c, bag),
            Ui::Swap(forced) => {
                let title = if forced { "Who shines next?" } else { "Swap with whom?" };
                draw_party(c, self.battle.own(), self.cursor, title, t);
            }
            Ui::Target(item) => {
                draw_party(c, self.battle.own(), self.cursor, &format!("Use {} on whom?", ITEMS[item].name), t);
            }
        }
    }

    fn draw_kin(&self, c: &mut Canvas, side: usize, t: u64) {
        let shown = &self.shown[side];
        let &Stand { middle, feet: bottom, size } = stand_of(self.battle.pair, side);
        let forward = if side % 2 == PLAYER { 1 } else { -1 };
        let lunge = if shown.lunge > 0 {
            ((shown.lunge as f32 / 14.0 * PI).sin() * 16.0) as i32
        } else {
            0
        };
        let shake = if shown.flash > 0 { (shown.flash % 4) - 2 } else { 0 };
        let bob = if shown.sink == 0 && (t / 24 + side as u64).is_multiple_of(2) { 1 } else { 0 };
        let slide = shown.enter * 6 * -forward;
        let (x, y) = (middle - size / 2 + forward * lunge + shake + slide, bottom - size + bob);
        c.ellipse(middle + slide, bottom - 4, size / 3, 5, INK, 0.3);
        if shown.sink > 0 {
            let rows = (size - shown.sink * 3).max(0);
            let dark = (shown.sink as f32 / 30.0).min(0.8);
            c.blit_fx(&shown.sprite, x, y + size - rows, side % 2 == FOE, INK, dark, rows);
        } else {
            let (tint, strength) = self.glow(side);
            c.blit_fx(&shown.sprite, x, y, side % 2 == FOE, tint, strength.min(1.0), size);
        }
    }

    /// The color a kin is lit in just now, and how strongly.
    fn glow(&self, side: usize) -> (u32, f32) {
        let shown = &self.shown[side];
        if let (Some(lamp), FOE) = (self.lamp, side) {
            let strength = if lamp.holds && lamp.age > lamp.end() {
                0.9
            } else if lamp.age < 30 {
                0.0
            } else {
                0.35 + 0.25 * (lamp.age as f32 * 0.2).sin()
            };
            return (0xffe9a0, strength);
        }
        if shown.aura.0 > 0 {
            return (shown.aura.1, 0.6 * shown.aura.0 as f32 / 24.0);
        }
        (0xffffff, if shown.flash > 0 && shown.flash / 3 % 2 == 0 { 0.75 } else { 0.0 })
    }

    /// Sparks that fly apart where a blow lands.
    fn draw_strike(&self, c: &mut Canvas) {
        let (left, side, ty) = self.strike;
        if left <= 0 {
            return;
        }
        let at = stand_of(self.battle.pair, side);
        let (middle_x, middle_y) = (at.middle, at.feet - at.size * 12 / 25);
        let reach = (20 - left) as f32;
        for i in 0..10 {
            let angle = i as f32 * 0.628 + reach * 0.05;
            let x = middle_x + (angle.cos() * reach * 2.2) as i32;
            let y = middle_y + (angle.sin() * reach * 1.8) as i32;
            let size = 2 + left / 6;
            c.ellipse(x, y, size + 1, size + 1, ramp(ty.color(), 1), 1.0);
            c.ellipse(x, y, size, size, ramp(ty.color(), 3), 1.0);
        }
    }

    fn draw_lamp(&self, c: &mut Canvas) {
        let Some(lamp) = self.lamp else { return };
        let way = (lamp.age as f32 / 30.0).min(1.0);
        let (x, y) = (90 + (110.0 * way) as i32, 120 - ((way * PI).sin() * 40.0) as i32);
        let r = 16 + ((lamp.age as f32 * 0.2).sin() * 4.0) as i32;
        c.ellipse(x, y, r + 8, r + 8, 0xffd86a, 0.18);
        c.ellipse(x, y, r, r, 0xffe9a0, 0.3);
        let (x, y) = (x * RES, y * RES);
        c.fine(x - 6, y - 22, 14, 4, INK);
        c.rounded(x - 13, y - 18, 28, 37, 9, INK);
        c.rounded(x - 11, y - 16, 24, 33, 8, 0xe88a4a);
        c.rounded(x - 7, y - 12, 16, 25, 6, 0xffc860);
        c.rounded(x - 4, y - 7, 10, 16, 4, 0xfffbe0);
        for i in 0..3 {
            c.fine(x - 11, y - 9 + i * 9, 24, 1, 0xc0663a);
        }
    }

    /// Name, level, HP and Focus. The player's kin also has its numbers and its glow.
    fn draw_plate(&self, c: &mut Canvas, side: usize) {
        let (shown, kin) = (&self.shown[side], self.kin(side));
        let (x, y, w, h) = if side == PLAYER { (172, 132, 144, 45) } else { (6, 8, 144, 38) };
        let right = x + w - 8;
        c.panel(x, y, w, h);
        c.text(x + 8, y + 5, kin.name(), CREAM);
        c.text_right(right, y + 5, &format!("Lv{}", shown.level), AMBER);
        c.hp_bar(x + 9, y + 19, w - 18, shown.hp / kin.max_hp() as f32);
        for i in 0..6 {
            c.pip(x + 11 + i * 7, y + 29, if i < shown.focus { AMBER } else { 0x4a3f70 });
        }
        if shown.mood != Status::Fine {
            c.text_right(right, y + 25, shown.mood.tag(), shown.mood.color());
        } else if side == PLAYER {
            c.text_right(right, y + 25, &format!("{}/{}", shown.hp.round() as i32, kin.max_hp()), CREAM);
        } else {
            draw_types(c, right - types_w(kin.species()), y + 25, kin.species());
        }
        if side == PLAYER {
            c.bar(x + 9, y + 37, w - 18, shown.xp, 0x7fc8f0);
        }
    }

    /// The same with less room, when there are up to four of them. The player's show how much HP is left instead of
    /// their glow, and the others only the colors of their types.
    fn draw_small_plate(&self, c: &mut Canvas, side: usize) {
        let (shown, kin) = (&self.shown[side], self.kin(side));
        let (x, y) = [(172, 118), (6, 6), (172, 148), (6, 36)][side];
        let w = 142;
        let right = x + w - 8;
        c.panel(x, y, w, 30);
        c.text(x + 8, y + 4, kin.name(), CREAM);
        c.text_right(right, y + 4, &format!("Lv{}", shown.level), AMBER);
        for i in 0..6 {
            c.pip(x + 10 + i * 6, y + 22, if i < shown.focus { AMBER } else { 0x4a3f70 });
        }
        c.hp_bar(x + 50, y + 20, 44, shown.hp / kin.max_hp() as f32);
        if shown.mood != Status::Fine {
            c.text_right(right, y + 16, shown.mood.tag(), shown.mood.color());
        } else if side % 2 == PLAYER {
            c.text_right(right, y + 16, &format!("{}/{}", shown.hp.round() as i32, kin.max_hp()), CREAM);
        } else {
            for (i, ty) in kin.species().types().iter().rev().enumerate() {
                c.chip(right - 8 - i as i32 * 10, y + 16, ty.color());
            }
        }
    }

    /// With several about: over the kin that waits for orders, or the foe that is being aimed at.
    fn draw_pointer(&self, c: &mut Canvas, t: u64) {
        let place = match self.ui {
            Ui::Command | Ui::Fight if self.battle.pair => self.whose,
            Ui::Aim(_) => self.battle.across(self.whose),
            _ => return,
        };
        let at = stand_of(true, place);
        let y = at.feet - at.size - 6 + (t / 12 % 2) as i32;
        for row in 0..6 {
            c.rect(at.middle - 7 + row, y + row, 15 - row * 2, 1, INK);
        }
        for row in 0..4 {
            c.rect(at.middle - 4 + row, y + 1 + row, 9 - row * 2, 1, AMBER);
        }
    }

    /// Under the foe: what a trick is doing, or what a Quiet Scarf can tell.
    fn draw_note(&self, c: &mut Canvas) {
        if !self.shown[FOE].visible {
            return;
        }
        let gauge = self.battle.trick.and_then(|trick| (trick.gauge)(&self.battle));
        let scarf = || {
            let kin = self.battle.kin(FOE);
            let tells = self.battle.reveal && self.battle.foe.wild();
            tells.then(|| (format!("{}, {}", TEMPERS[kin.temper as usize].0, kin.talent().info().0), -1.0))
        };
        let Some((note, part)) = gauge.or_else(scarf) else { return };
        c.panel(6, 48, (text_w(&note) + 18).max(70), if part < 0.0 { 20 } else { 28 });
        c.text(14, 53, &note, CREAM);
        if part >= 0.0 {
            c.bar(14, 67, (text_w(&note) + 2).max(54), part.clamp(0.0, 1.0), 0xf0a040);
        }
    }

    fn draw_message(&self, c: &mut Canvas) {
        let mut left = self.typed;
        for (i, line) in self.message.iter().take(3).enumerate() {
            let letters = line.len().min(left);
            left -= letters;
            c.text(12, 190 + i as i32 * 15, &line[..letters], CREAM);
        }
    }

    fn draw_commands(&self, c: &mut Canvas) {
        c.text(12, 190, "What will", DIM);
        c.text(12, 205, &format!("{} do?", self.battle.kin(self.whose).name()), CREAM);
        for (i, name) in ["Fight", "Brace", "Bag", "Kin", "Flee"].iter().enumerate() {
            let (x, y) = (136 + (i as i32 % 3) * 60, 192 + (i as i32 / 3) * 20);
            if i == self.cursor {
                c.select(x - 4, y - 4, 56, 17);
                c.text(x, y, ">", AMBER);
            }
            c.text(x + 9, y, name, if i == self.cursor { CREAM } else { DIM });
        }
    }

    fn draw_fallen(&self, c: &mut Canvas) {
        c.text(12, 190, &format!("{} guttered out.", self.battle.kin(PLAYER).name()), DIM);
        c.text(12, 205, "What now?", CREAM);
        for (i, name) in ["Send in another", "Flee"].iter().enumerate() {
            let y = 192 + i as i32 * 20;
            if i == self.cursor {
                c.select(178, y - 4, 124, 17);
                c.text(182, y, ">", AMBER);
            }
            c.text(192, y, name, if i == self.cursor { CREAM } else { DIM });
        }
    }

    fn draw_moves(&self, c: &mut Canvas, chosen: usize) {
        let whose = self.whose;
        let kin = self.battle.kin(whose);
        for (i, &id) in kin.moves.iter().enumerate() {
            let mv = &MOVES[id as usize];
            let (x, y) = (8 + (i as i32 % 2) * 153, 185 + (i as i32 / 2) * 17);
            if i == chosen {
                c.select(x, y - 1, 150, 16);
            }
            c.chip(x + 4, y + 2, mv.ty.color());
            c.text(x + 14, y + 2, mv.name, if self.battle.affordable(whose, i) { CREAM } else { FADED });
            for pip in 0..self.battle.cost(whose, mv) {
                let color = if pip < self.battle.sides[whose].focus { AMBER } else { RED };
                c.pip(x + 143 - pip * 7, y + 6, color);
            }
        }
        let mv = &MOVES[kin.moves[chosen] as usize];
        c.text(12, 222, mv.desc, DIM);
        if mv.power > 0 {
            c.text_right(310, 222, &format!("Pow {}", mv.power), AMBER);
        }
        if self.battle.needs_aim(whose, mv) && self.ui == Ui::Fight {
            return;
        }
        if self.battle.pair && mv.sweeps() {
            draw_tag(c, "Hits both foes", true);
        } else if self.battle.pair && mv.shares() {
            draw_tag(c, "Helps both of yours", true);
        } else if mv.power > 0 {
            self.draw_forecast(c, mv);
        }
    }

    /// How a move will land: the match-up, a status reaction, and the weather.
    fn draw_forecast(&self, c: &mut Canvas, mv: &Move) {
        let foe = self.battle.kin(self.battle.across(self.whose));
        let (match_up, sky) = (self.battle.match_up(foe, mv.ty), self.battle.sky.boost(mv.ty));
        let mut tags: Vec<&str> = vec![];
        if match_up > 1.0 {
            tags.push("Strong match-up");
        } else if match_up < 1.0 {
            tags.push("Weak match-up");
        }
        if reaction(foe.status, mv.ty).is_some() {
            tags.push("Reaction!");
        }
        if sky > 1.0 {
            tags.push("Weather helps");
        } else if sky < 1.0 {
            tags.push("Weather hurts");
        }
        if tags.is_empty() {
            return;
        }
        let good = match_up > 1.0 || (match_up == 1.0 && tags[0] != "Weather hurts");
        draw_tag(c, &tags.join(", "), good);
    }

    fn draw_bag(&self, c: &mut Canvas, bag: &[i32; N_ITEMS]) {
        c.panel(150, 66, 166, 112);
        if let Some(left) = self.battle.ration {
            let text = format!("{left} left");
            let w = text_w(&text) + 16;
            c.panel(316 - w, 45, w, 20);
            c.text(324 - w, 50, &text, if left > 0 { AMBER } else { RED });
        }
        for (i, item) in ITEMS.iter().enumerate().take(N_BATTLE) {
            let y = 74 + i as i32 * 16;
            if i == self.cursor {
                c.select(155, y - 2, 156, 15);
            }
            c.text(162, y, item.name, if bag[i] > 0 { CREAM } else { FADED });
            c.text_right(306, y, &format!("x{}", bag[i]), AMBER);
        }
        for (i, line) in wrap(ITEMS[self.cursor].desc, 296).iter().enumerate() {
            c.text(12, 190 + i as i32 * 15, line, CREAM);
        }
    }
}

/// A few words above the box at the bottom.
fn draw_tag(c: &mut Canvas, words: &str, good: bool) {
    c.panel(2, 161, text_w(words) + 16, 19);
    c.text(10, 165, words, if good { AMBER } else { DIM });
}
