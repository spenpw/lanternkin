//! The menus of a battle: what each button does in them, and the turn that a choice begins.
use super::*;

impl Arena {
    pub(super) fn open(&mut self, ui: Ui, cursor: usize) {
        (self.ui, self.cursor) = (ui, cursor);
    }

    pub(super) fn command(&mut self, pad: &Pad, bag: &mut [i32; N_ITEMS], rng: &mut Rng, synth: &mut Synth) {
        let old = self.cursor;
        self.move_cursor(pad);
        if self.cursor != old {
            synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::B) {
            self.go_back(synth);
        } else if pad.hit(Pad::A) {
            synth.sfx(Sfx::Ok);
            if !self.choose(bag, rng) {
                synth.sfx(Sfx::Bump);
            }
        }
    }

    fn move_cursor(&mut self, pad: &Pad) {
        let (right, left, down, up) = (pad.hit(Pad::RIGHT), pad.hit(Pad::LEFT), pad.hit(Pad::DOWN), pad.hit(Pad::UP));
        match self.ui {
            Ui::Play => {}
            // Three commands above two.
            Ui::Command => {
                if right && self.cursor % 3 < 2 && self.cursor < 4 {
                    self.cursor += 1;
                }
                if left && !self.cursor.is_multiple_of(3) {
                    self.cursor -= 1;
                }
                if down && self.cursor < 3 {
                    self.cursor = (self.cursor + 3).min(4);
                }
                if up && self.cursor > 2 {
                    self.cursor -= 3;
                }
            }
            // Up to four moves, two by two.
            Ui::Fight => {
                let count = self.battle.kin(PLAYER).moves.len();
                if right && self.cursor.is_multiple_of(2) && self.cursor + 1 < count {
                    self.cursor += 1;
                }
                if left && self.cursor % 2 == 1 {
                    self.cursor -= 1;
                }
                if down && self.cursor + 2 < count {
                    self.cursor += 2;
                }
                if up && self.cursor > 1 {
                    self.cursor -= 2;
                }
            }
            Ui::Bag | Ui::Swap(_) | Ui::Target(_) => {
                let count = if self.ui == Ui::Bag { N_BATTLE } else { self.battle.mine.len() };
                if down {
                    self.cursor = (self.cursor + 1) % count;
                }
                if up {
                    self.cursor = (self.cursor + count - 1) % count;
                }
            }
        }
    }

    fn go_back(&mut self, synth: &mut Synth) {
        match self.ui {
            Ui::Fight | Ui::Bag | Ui::Swap(false) => self.open(Ui::Command, self.last_command),
            Ui::Target(item) => self.open(Ui::Bag, item),
            _ => return,
        }
        synth.sfx(Sfx::Back);
    }

    /// Does what the cursor is on. Returns false if that can't be done.
    fn choose(&mut self, bag: &mut [i32; N_ITEMS], rng: &mut Rng) -> bool {
        match self.ui {
            Ui::Play => {}
            Ui::Command => {
                self.last_command = self.cursor;
                match self.cursor {
                    0 => {
                        let last = self.battle.kin(PLAYER).moves.len() - 1;
                        self.open(Ui::Fight, self.last_move.min(last));
                    }
                    1 => self.commit(Action::Brace, rng),
                    2 => self.open(Ui::Bag, 0),
                    3 => self.open(Ui::Swap(false), 0),
                    _ => self.commit(Action::Flee, rng),
                }
            }
            Ui::Fight => {
                if !self.battle.affordable(PLAYER, self.cursor) {
                    return false;
                }
                self.last_move = self.cursor;
                self.commit(Action::Move(self.cursor), rng);
            }
            Ui::Bag => {
                let item = self.cursor;
                if bag[item] == 0 || self.battle.ration == Some(0) {
                    return false;
                }
                if item == LANTERN || item == BRIGHT {
                    if self.battle.foe.wild() {
                        bag[item] -= 1;
                    }
                    self.commit(Action::Item(item, 0), rng);
                } else {
                    self.open(Ui::Target(item), self.battle.sides[PLAYER].at);
                }
            }
            Ui::Target(item) => {
                if !self.battle.mine[self.cursor].can_use(item) {
                    return false;
                }
                bag[item] -= 1;
                if let Some(left) = &mut self.battle.ration {
                    *left -= 1;
                }
                self.commit(Action::Item(item, self.cursor), rng);
            }
            Ui::Swap(forced) => {
                let whom = self.cursor;
                self.last_move = 0;
                if !self.battle.mine[whom].alive() || whom == self.battle.sides[PLAYER].at {
                    return false;
                }
                if forced {
                    self.battle.send_in(whom);
                    self.play_back();
                } else {
                    self.commit(Action::Swap(whom), rng);
                }
            }
        }
        true
    }

    fn commit(&mut self, action: Action, rng: &mut Rng) {
        self.battle.turn(action, rng);
        self.play_back();
        self.message.clear();
    }

    fn play_back(&mut self) {
        self.steps = std::mem::take(&mut self.battle.steps).into();
        self.ui = Ui::Play;
        self.wait = 0;
    }
}
