//! The desktop and handheld buttons. Input and the controls screen both read these tables, so they always agree.
use lanternkin::game::Pad;

/// Code, what it does, and its name on screen.
pub type Table = &'static [(i32, u16, &'static str)];

/// SDL scancodes.
pub const KEYS: Table = &[
    (82, Pad::UP, "Arrow keys"),
    (81, Pad::DOWN, "Arrow keys"),
    (80, Pad::LEFT, "Arrow keys"),
    (79, Pad::RIGHT, "Arrow keys"),
    (26, Pad::UP, "WASD"),
    (22, Pad::DOWN, "WASD"),
    (4, Pad::LEFT, "WASD"),
    (7, Pad::RIGHT, "WASD"),
    (44, Pad::A, "Space"),
    (29, Pad::A, "Z"),
    (13, Pad::A, "J"),
    (27, Pad::B, "X"),
    (14, Pad::B, "K"),
    (225, Pad::B, "Left Shift"),
    (42, Pad::B, "Backspace"),
    (40, Pad::START, "Enter"),
    (41, Pad::START, "Esc"),
];

/// F11.
pub const FULLSCREEN: (i32, &str) = (68, "F11");
/// SDL game controller buttons.
pub const PAD: Table = &[
    (11, Pad::UP, "D-pad"),
    (12, Pad::DOWN, "D-pad"),
    (13, Pad::LEFT, "D-pad"),
    (14, Pad::RIGHT, "D-pad"),
    (0, Pad::A, "A"),
    (1, Pad::B, "B"),
    (6, Pad::START, "Start"),
    (4, Pad::SELECT, "Select"),
];

/// Raw layout of the built-in pad on RK3326 handhelds (R36S and friends), used only without an SDL mapping.
pub const JOY: Table = &[
    (8, Pad::UP, "D-pad"),
    (9, Pad::DOWN, "D-pad"),
    (10, Pad::LEFT, "D-pad"),
    (11, Pad::RIGHT, "D-pad"),
    (1, Pad::A, "A"),
    (0, Pad::B, "B"),
    (13, Pad::START, "Start"),
    (12, Pad::SELECT, "Select"),
];

/// Held together, these quit: the usual chord on handhelds.
pub const QUIT: u16 = Pad::SELECT | Pad::START;

pub fn find(t: Table, code: i32) -> u16 {
    t.iter().find(|r| r.0 == code).map_or(0, |r| r.1)
}

/// Which kind of buttons the player has besides a keyboard.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pads {
    None,
    Mapped,
    Raw,
}

const MOVE: u16 = Pad::UP | Pad::DOWN | Pad::LEFT | Pad::RIGHT;
const USES: [(u16, &str); 4] = [
    (MOVE, "Move"),
    (Pad::A, "A: talk, choose"),
    (Pad::B, "B: back, hold to run"),
    (Pad::START | Pad::SELECT, "Menu"),
];

/// "X, Y or Z": the names of everything in `t` that does one of `bits`, plus `extra`.
fn names(t: Table, bits: u16, extra: Option<&str>, numbers: bool) -> String {
    let mut v: Vec<String> = vec![];
    for (code, b, name) in t {
        let n = if numbers && bits & MOVE == 0 {
            format!("Button {}", code + 1)
        } else {
            name.to_string()
        };
        if b & bits != 0 && !v.contains(&n) {
            v.push(n);
        }
    }
    v.extend(extra.map(String::from));
    let last = v.pop().unwrap_or_default();
    if v.is_empty() {
        last
    } else {
        format!("{} or {last}", v.join(", "))
    }
}

/// The rows for the controls screen. A handheld has only its own buttons; elsewhere the keyboard comes first.
pub fn rows(handheld: bool, pads: Pads) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    let mut list = |head: &str, t: Table, stick: Option<&str>, numbers: bool| {
        if !head.is_empty() {
            out.push((head.into(), String::new()));
        }
        for (bits, what) in USES {
            out.push((what.into(), names(t, bits, stick.filter(|_| bits == MOVE), numbers)));
        }
        if stick.is_some() {
            let both = [Pad::SELECT, Pad::START].map(|b| names(t, QUIT & b, None, numbers)).join(" + ");
            out.push(("Quit".into(), both));
        } else {
            out.push(("Full screen".into(), FULLSCREEN.1.into()));
        }
    };
    let stick = Some("left stick");
    let t = if pads == Pads::Raw { JOY } else { PAD };
    if handheld {
        list("", t, stick, false);
        return out;
    }
    list(if pads == Pads::None { "" } else { "Keyboard" }, KEYS, None, false);
    // An unknown pad's buttons could be labelled anything, so those go by number.
    if pads != Pads::None {
        list("Gamepad", t, stick, pads == Pads::Raw);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanternkin::engine::gfx::{has_glyph, text_w};

    #[test]
    fn every_list_names_every_action_and_fits() {
        for handheld in [false, true] {
            for pads in [Pads::None, Pads::Mapped, Pads::Raw] {
                let r = rows(handheld, pads);
                assert!(r.len() <= 12, "{handheld} {pads:?}: {} rows", r.len());
                for (what, _) in USES.iter().map(|u| (u.1, 0)) {
                    assert!(r.iter().any(|x| x.0 == what && !x.1.is_empty()));
                }
                for (a, b) in &r {
                    assert!(text_w(a) + text_w(b) <= 272, "{a} / {b} is too wide");
                    assert!(a.chars().chain(b.chars()).all(has_glyph));
                }
                assert!(!handheld || r.iter().all(|x| !x.1.contains("Space") && !x.1.contains("Button")), "{r:?}");
            }
        }
    }

    #[test]
    fn tables_have_no_repeats_and_reach_every_button() {
        for t in [KEYS, PAD, JOY] {
            for (i, r) in t.iter().enumerate() {
                assert!(t[..i].iter().all(|q| q.0 != r.0), "{r:?}");
            }
            let all = t.iter().fold(0, |m, r| m | r.1);
            assert_eq!(all & (MOVE | Pad::A | Pad::B | Pad::START), MOVE | Pad::A | Pad::B | Pad::START);
        }
        assert_eq!(find(KEYS, 44), Pad::A);
        assert_eq!(find(KEYS, 999), 0);
    }
}
