//! The menus of a battle: what each button does in them, and the turn that a choice begins.
use super::*;

impl Arena {
    pub(super) fn open(&mut self, ui: Ui, cursor: usize) {
        (self.ui, self.cursor) = (ui, cursor);
    }

    /// A new turn: the first kin that is out waits to hear what to do.
    pub(super) fn ask_for_orders(&mut self) {
        self.orders = [None; 2];
        self.whose = self.battle.commanded().first().copied().unwrap_or(PLAYER);
        self.open(Ui::Command, self.last_command);
    }

    pub(super) fn command(&mut self, pad: &Pad, bag: &mut [i32; N_ITEMS], rng: &mut Rng, synth: &mut Synth) {
        let old = self.cursor;
        self.move_cursor(pad);
        if self.cursor != old {
            synth.sfx(Sfx::Blip);
        }
        if pad.hit(Pad::B) {
            self.go_back(bag, synth);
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
                let count = self.battle.kin(self.whose).moves.len();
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
            Ui::Fallen => {
                if right || left || down || up {
                    self.cursor ^= 1;
                }
            }
            Ui::Aim(_) => {
                if right || left || down || up {
                    self.cursor ^= 1;
                }
                self.battle.aim[self.whose] = self.battle.foes_of(self.whose)[self.cursor];
            }
            Ui::Bag | Ui::Swap(_) | Ui::Target(_) => {
                let count = if self.ui == Ui::Bag { N_BATTLE } else { self.battle.own().len() };
                if down {
                    self.cursor = (self.cursor + 1) % count;
                }
                if up {
                    self.cursor = (self.cursor + count - 1) % count;
                }
            }
        }
    }

    fn go_back(&mut self, bag: &mut [i32; N_ITEMS], synth: &mut Synth) {
        match self.ui {
            // The partner's orders can still be changed, and what they were to use goes back in the bag.
            Ui::Command if self.whose == PLAYER_TOO && self.orders[0].is_some() => {
                if let Some((_, Some(item))) = self.orders[0].take() {
                    bag[item] += 1;
                }
                self.whose = PLAYER;
                self.open(Ui::Command, self.last_command);
            }
            Ui::Aim(slot) => self.open(Ui::Fight, slot),
            Ui::Fight | Ui::Bag | Ui::Swap(false) => self.open(Ui::Command, self.last_command),
            Ui::Target(item) => self.open(Ui::Bag, item),
            Ui::Fallen => self.open(Ui::Swap(true), 0),
            Ui::Swap(true) if self.battle.may_run() => self.open(Ui::Fallen, 0),
            _ => return,
        }
        synth.sfx(Sfx::Back);
    }

    /// Does what the cursor is on. Returns false if that can't be done.
    fn choose(&mut self, bag: &mut [i32; N_ITEMS], rng: &mut Rng) -> bool {
        match self.ui {
            Ui::Play => {}
            Ui::Command => {
                if self.whose == PLAYER {
                    self.last_command = self.cursor;
                }
                match self.cursor {
                    0 => {
                        let last = self.battle.kin(self.whose).moves.len() - 1;
                        self.open(Ui::Fight, self.last_move[self.whose / 2].min(last));
                    }
                    1 => self.commit(Action::Brace, None, rng),
                    2 => self.open(Ui::Bag, 0),
                    3 => self.open(Ui::Swap(false), 0),
                    _ => self.commit(Action::Flee, None, rng),
                }
            }
            Ui::Fight => {
                let (whose, slot) = (self.whose, self.cursor);
                if !self.battle.affordable(whose, slot) {
                    return false;
                }
                self.last_move[whose / 2] = slot;
                let mv = &MOVES[self.battle.kin(whose).moves[slot] as usize];
                if self.battle.needs_aim(whose, mv) {
                    let aim = self.battle.across(whose);
                    self.battle.aim[whose] = aim;
                    self.open(Ui::Aim(slot), aim / 2);
                } else {
                    self.commit(Action::Move(slot), None, rng);
                }
            }
            Ui::Fallen => {
                if self.cursor == 0 {
                    self.open(Ui::Swap(true), 0);
                } else {
                    self.battle.run_for_it(rng);
                    self.play_back();
                }
            }
            Ui::Aim(slot) => self.commit(Action::Move(slot), None, rng),
            Ui::Bag => {
                let item = self.cursor;
                if bag[item] == 0 || self.battle.ration == Some(0) {
                    return false;
                }
                if item == LANTERN || item == BRIGHT {
                    if self.battle.foe.wild() {
                        bag[item] -= 1;
                    }
                    self.commit(Action::Item(item, 0), None, rng);
                } else {
                    self.open(Ui::Target(item), self.battle.sides[self.whose].at);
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
                self.commit(Action::Item(item, self.cursor), Some(item), rng);
            }
            Ui::Swap(forced) => {
                let whom = self.cursor;
                self.last_move[self.whose / 2] = 0;
                let promised = matches!(self.orders[0], Some((Action::Swap(other), _)) if other == whom);
                if !self.battle.may_step_in(whom) || (promised && !forced) {
                    return false;
                }
                if forced {
                    self.battle.send_in(whom);
                    self.play_back();
                } else {
                    self.commit(Action::Swap(whom), None, rng);
                }
            }
        }
        true
    }

    /// Settles what one kin does. The turn begins once everybody has their orders.
    fn commit(&mut self, action: Action, item: Option<usize>, rng: &mut Rng) {
        self.orders[self.whose / 2] = Some((action, item));
        if let Some(next) = self.battle.commanded().into_iter().find(|&place| place > self.whose) {
            self.whose = next;
            return self.open(Ui::Command, 0);
        }
        let orders = std::mem::take(&mut self.orders);
        self.battle.turn_pair(orders.map(|order| order.map(|(action, _)| action)), rng);
        self.play_back();
        self.message.clear();
    }

    fn play_back(&mut self) {
        self.steps = std::mem::take(&mut self.battle.steps).into();
        self.ui = Ui::Play;
        self.wait = 0;
    }
}
