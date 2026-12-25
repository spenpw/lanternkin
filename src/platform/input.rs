//! Turns SDL's events into the game's buttons: keyboard, mapped pads and plain joysticks.
use crate::bindings::{find, Pads, FULLSCREEN, JOY, KEYS, PAD, QUIT};
use crate::sdl::{Event, Sdl};
use lanternkin::game::Pad;

// Event types.
const QUIT_ASKED: u32 = 0x100;
const WINDOW: u32 = 0x200;
const KEY_DOWN: u32 = 0x300;
const KEY_UP: u32 = 0x301;
const JOY_AXIS: u32 = 0x600;
const JOY_HAT: u32 = 0x602;
const JOY_DOWN: u32 = 0x603;
const JOY_UP: u32 = 0x604;
const JOY_FOUND: u32 = 0x605;
const PAD_AXIS: u32 = 0x650;
const PAD_DOWN: u32 = 0x651;
const PAD_UP: u32 = 0x652;
/// The window event for losing the keyboard.
const FOCUS_LOST: u8 = 13;
/// How far a stick has to lean to count.
const LEAN: i16 = 16000;

/// What an event asks of the shell itself, rather than of the game.
#[derive(Debug, PartialEq)]
pub enum Ask {
    Nothing,
    Quit,
    Fullscreen,
    /// Call `Input::connect` with this device.
    Connect(i32),
}

/// The buttons held on each kind of control.
#[derive(Default)]
struct Held {
    keys: u16,
    buttons: u16,
    axis: u16,
    hat: u16,
}

pub struct Input {
    held: Held,
    /// Whether SDL knows the layout of a connected pad. Its raw joystick events are ignored then.
    mapped: bool,
    /// What kind of pad has been seen, for the guide to the controls.
    pub pads: Pads,
}

fn hold(held: &mut u16, button: u16, on: bool) {
    if on {
        *held |= button
    } else {
        *held &= !button
    }
}

impl Input {
    pub fn new() -> Self {
        Input { held: Held::default(), mapped: false, pads: Pads::None }
    }

    /// Everything held right now, for `Game::tick`.
    pub fn buttons(&self) -> u16 {
        self.held.keys | self.held.buttons | self.held.axis | self.held.hat
    }

    /// Whether the pad's own way of quitting is being held.
    pub fn quits(&self) -> bool {
        self.held.buttons & QUIT == QUIT
    }

    pub fn take(&mut self, event: &Event) -> Ask {
        let bytes = &event.0;
        let held = &mut self.held;
        match event.int(0) as u32 {
            QUIT_ASKED => return Ask::Quit,
            kind @ (KEY_DOWN | KEY_UP) => {
                let (scan, down) = (event.int(16), kind == KEY_DOWN);
                hold(&mut held.keys, find(KEYS, scan), down);
                let repeated = bytes[13] != 0;
                if down && scan == FULLSCREEN.0 && !repeated {
                    return Ask::Fullscreen;
                }
            }
            // Drop held keys so nobody walks into the sea.
            WINDOW if bytes[12] == FOCUS_LOST => *held = Held::default(),
            JOY_FOUND => return Ask::Connect(event.int(8)),
            kind @ (PAD_DOWN | PAD_UP) => hold(&mut held.buttons, find(PAD, bytes[12] as i32), kind == PAD_DOWN),
            kind @ (JOY_DOWN | JOY_UP) if !self.mapped => {
                self.pads = Pads::Raw;
                hold(&mut held.buttons, find(JOY, bytes[12] as i32), kind == JOY_DOWN);
            }
            JOY_HAT if !self.mapped => {
                held.hat = 0;
                for (bit, button) in [(1, Pad::UP), (2, Pad::RIGHT), (4, Pad::DOWN), (8, Pad::LEFT)] {
                    hold(&mut held.hat, button, bytes[13] & bit != 0);
                }
            }
            kind @ (PAD_AXIS | JOY_AXIS) if (kind == PAD_AXIS) == self.mapped && bytes[12] < 2 => {
                let lean = i16::from_ne_bytes([bytes[16], bytes[17]]);
                let (back, forward) = if bytes[12] == 0 { (Pad::LEFT, Pad::RIGHT) } else { (Pad::UP, Pad::DOWN) };
                hold(&mut held.axis, back, lean < -LEAN);
                hold(&mut held.axis, forward, lean > LEAN);
            }
            _ => {}
        }
        Ask::Nothing
    }

    pub fn connect(&mut self, sdl: &Sdl, index: i32) {
        // SAFETY: SDL has just said that a device with this index is there.
        unsafe {
            if (sdl.is_pad)(index) != 0 {
                (sdl.open_pad)(index);
                self.mapped = true;
                self.pads = Pads::Mapped;
            } else {
                (sdl.open_joy)(index);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(kind: u32, at: usize, bytes: &[u8]) -> Event {
        let mut event = Event([0; 128]);
        event.0[..4].copy_from_slice(&kind.to_ne_bytes());
        event.0[at..at + bytes.len()].copy_from_slice(bytes);
        event
    }

    #[test]
    fn keys_pads_and_sticks_become_buttons() {
        let mut input = Input::new();
        let up = 82i32.to_ne_bytes();
        input.take(&event(KEY_DOWN, 16, &up));
        assert_eq!(input.buttons(), Pad::UP);
        input.take(&event(JOY_HAT, 13, &[2 | 4]));
        assert_eq!(input.buttons(), Pad::UP | Pad::RIGHT | Pad::DOWN);
        input.take(&event(WINDOW, 12, &[FOCUS_LOST]));
        assert_eq!(input.buttons(), 0);

        let left = (-20000i16).to_ne_bytes();
        input.take(&event(PAD_AXIS, 16, &left));
        assert_eq!(input.buttons(), 0, "a mapped pad's stick counts only once there is one");
        input.take(&event(JOY_AXIS, 16, &left));
        assert_eq!(input.buttons(), Pad::LEFT);
        input.take(&event(JOY_AXIS, 16, &0i16.to_ne_bytes()));
        assert_eq!(input.buttons(), 0);

        input.take(&event(JOY_DOWN, 12, &[13]));
        assert!(!input.quits());
        input.take(&event(JOY_DOWN, 12, &[12]));
        assert!(input.quits() && input.pads == Pads::Raw);

        assert_eq!(input.take(&event(QUIT_ASKED, 0, &[])), Ask::Quit);
        assert_eq!(input.take(&event(KEY_DOWN, 16, &FULLSCREEN.0.to_ne_bytes())), Ask::Fullscreen);
        assert_eq!(input.take(&event(JOY_FOUND, 8, &3i32.to_ne_bytes())), Ask::Connect(3));
    }
}
