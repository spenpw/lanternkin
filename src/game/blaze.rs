//! A kin blazes up into its next form.
use crate::data::{Goal, QUESTS};
use crate::engine::audio::Sfx;
use crate::engine::gfx::{CREAM, DIM, W};
use crate::engine::pad::Pad;
use crate::game::{Event, Game};
use crate::kin;

/// The frame on which it changes, and from which on it can no longer be stopped.
const CHANGE: i32 = 150;

impl Game {
    /// One frame of it. The event puts itself back at the front of the queue until it is over.
    pub(super) fn evolve(&mut self, kin: usize, frame: i32, form: u16, heartstone: bool, pad: &Pad) {
        if kin >= self.party.len() {
            return;
        }
        if !heartstone && (30..CHANGE).contains(&frame) && pad.hit(Pad::B) {
            self.synth.sfx(Sfx::Back);
            let name = self.party[kin].name();
            return self
                .open(&format!("{name} settled back down. It can always try again after its next level."), None);
        }
        match frame {
            0 => self.synth.sfx(Sfx::Flicker),
            CHANGE => self.change_form(kin, form),
            _ => {}
        }
        if frame > 200 && (pad.hit(Pad::A) || frame > 420) {
            return self.autosave();
        }
        self.events.push_front(Event::Evolve(kin, frame + 1, form, heartstone));
    }

    fn change_form(&mut self, kin: usize, form: u16) {
        let kin = &mut self.party[kin];
        let (old, max_hp, knew) = (kin.name(), kin.max_hp(), kin.known());
        kin.kind = form;
        kin.keep(&knew);
        kin.hp += kin.max_hp() - max_hp;
        self.toast = (0, format!("{old} blazed up into {}!", kin.species().name));
        (self.seen[form as usize], self.friend[form as usize]) = (true, true);
        self.synth.sfx(Sfx::Catch);
        for (quest, (state, count)) in QUESTS.iter().zip(&mut self.quests) {
            if matches!(quest.goal, Goal::Blaze(_)) && *state == 1 {
                *count += 1;
            }
        }
    }

    pub(super) fn draw_evolve(&mut self, kin: usize, frame: i32, form: u16, heartstone: bool) {
        let Some(kin) = self.party.get(kin) else { return };
        let c = &mut self.canvas;
        let changing = frame < CHANGE;
        c.clear(0x1f1a3a);
        let pulse = ((frame as f32 * 0.12).sin() * 6.0) as i32;
        for ring in (0..5).rev() {
            c.ellipse(160, 104, 30 + ring * 22 + pulse, 30 + ring * 18 + pulse, 0xffc14d, 0.10);
        }
        // Old and new flicker by turns, faster and faster.
        let new = changing && frame > 60 && (frame / (14 - frame / 14).max(2)) % 2 == 0;
        let white = if changing {
            (frame as f32 / 60.0).min(1.0)
        } else {
            1.0 - ((frame - CHANGE) as f32 / 30.0).min(1.0)
        };
        let picture = kin::art::finish(if new { form } else { kin.kind } as usize, 112, kin.gild);
        c.blit_fx(&picture, 104, 48, false, 0xfff6d8, white, 112);
        c.panel(0, 186, W, 54);
        if changing {
            c.text_center(160, 200, &format!("{} is blazing up!", kin.name()), CREAM);
        } else {
            c.text_center(160, 200, &self.toast.1, CREAM);
        }
        if changing && !heartstone {
            c.text_center(160, 218, "B: not yet", DIM);
        }
    }
}
