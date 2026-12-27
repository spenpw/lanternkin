//! Buttons, the same for a keyboard, a touch screen and a handheld.

/// Buttons: current, newly pressed (with auto-repeat on directions).
#[derive(Default, Clone)]
pub struct Pad {
    now: u16,
    new: u16,
    rep: u32,
}

impl Pad {
    pub const UP: u16 = 1;
    pub const DOWN: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const A: u16 = 16;
    pub const B: u16 = 32;
    pub const START: u16 = 64;
    pub const SELECT: u16 = 128;
    pub fn feed(&mut self, b: u16) {
        self.new = b & !self.now;
        if b & 15 != 0 && b & 15 == self.now & 15 {
            self.rep += 1;
            if self.rep > 20 && self.rep.is_multiple_of(6) {
                self.new |= b & 15;
            }
        } else {
            self.rep = 0;
        }
        self.now = b;
    }

    pub fn hit(&self, b: u16) -> bool {
        self.new & b != 0
    }

    /// A direction held down long enough to repeat.
    pub fn repeating(&self) -> bool {
        self.rep > 0
    }

    pub fn held(&self, b: u16) -> bool {
        self.now & b != 0
    }
}
