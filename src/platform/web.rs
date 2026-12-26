//! Plain C-style exports for the browser shell in `web/`. No JS binding crates needed.
use crate::game::Game;
use std::cell::RefCell;

#[derive(Default)]
struct Host {
    game: Option<Game>,
    rgba: Vec<u8>,
    pcm: Vec<i16>,
    text: Vec<u8>,
}

thread_local!(static H: RefCell<Host> = RefCell::new(Host::default()));
fn with<R>(f: impl FnOnce(&mut Host) -> R) -> R {
    H.with(|h| f(&mut h.borrow_mut()))
}

/// Reserve `n` bytes for the save text the page is about to pass to `init`.
#[no_mangle]
pub extern "C" fn text_buf(n: usize) -> *mut u8 {
    with(|h| {
        h.text = vec![0; n];
        h.text.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn init(seed: u32) {
    with(|h| {
        let s = String::from_utf8(std::mem::take(&mut h.text)).unwrap_or_default();
        h.game = Some(Game::new(seed as u64 * 2654435761 + 99, if s.is_empty() { None } else { Some(&s) }));
    })
}

/// Whether the text placed in `text_buf` is a save this build can load. Leaves the running game alone.
#[no_mangle]
pub extern "C" fn check_save() -> u32 {
    let s = with(|h| String::from_utf8(std::mem::take(&mut h.text)).unwrap_or_default());
    Game::new(1, None).load(&s) as u32
}

/// The page's answer to a pending save. `text_buf` holds why it failed, or nothing if it was stored.
#[no_mangle]
pub extern "C" fn save_done() {
    with(|h| {
        let why = String::from_utf8(std::mem::take(&mut h.text)).unwrap_or_default();
        if let Some(g) = &mut h.game {
            g.save_done(if why.is_empty() { Ok(()) } else { Err(why) });
        }
    })
}

/// Show the text in `text_buf` on the title screen.
#[no_mangle]
pub extern "C" fn notice() {
    with(|h| {
        let s = String::from_utf8(std::mem::take(&mut h.text)).unwrap_or_default();
        if let Some(g) = &mut h.game {
            g.host.set_notice(&s);
        }
    })
}

/// Advance one 60 Hz frame.
#[no_mangle]
pub extern "C" fn tick(buttons: u32) {
    with(|h| {
        if let Some(g) = &mut h.game {
            g.tick(buttons as u16)
        }
    })
}

#[no_mangle]
pub extern "C" fn frame() -> *const u8 {
    with(|h| {
        let Some(g) = &h.game else { return std::ptr::null() };
        h.rgba.clear();
        h.rgba.extend(g.canvas.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]));
        h.rgba.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn audio(n: usize) -> *const i16 {
    with(|h| {
        h.pcm.resize(n, 0);
        if let Some(g) = &mut h.game {
            g.synth.fill(&mut h.pcm);
        }
        h.pcm.as_ptr()
    })
}

/// Ask for a save before a reload; 0 means something would be lost.
#[no_mangle]
pub extern "C" fn save_now() -> u32 {
    with(|h| h.game.as_mut().is_none_or(|g| g.save_now()) as u32)
}

/// Length of a pending save (0 if none); the text is then at `save_ptr`.
#[no_mangle]
pub extern "C" fn save_len() -> usize {
    with(|h| match h.game.as_mut().and_then(|g| g.save_out.take()) {
        Some(s) => {
            h.text = s.into_bytes();
            h.text.len()
        }
        None => 0,
    })
}

#[no_mangle]
pub extern "C" fn save_ptr() -> *const u8 {
    with(|h| h.text.as_ptr())
}
