//! Desktop and handheld shell. SDL2 is opened at run time, so building needs no SDL files
//! and one binary uses whatever video/audio driver the device's own SDL2 supports.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
#[path = "platform/bindings.rs"]
mod bindings;
#[cfg(not(target_arch = "wasm32"))]
#[path = "platform/input.rs"]
mod input;
#[cfg(not(target_arch = "wasm32"))]
#[path = "platform/savefile.rs"]
mod savefile;
#[cfg(not(target_arch = "wasm32"))]
#[path = "platform/sdl.rs"]
mod sdl;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    if let Err(e) = native::run() {
        eprintln!("lanternkin: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use crate::bindings::rows;
    use crate::input::{Ask, Input};
    use crate::savefile::SaveFile;
    use crate::sdl::{self, Event, Screen, Speaker};
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    /// One tick of the game, 60 to the second.
    const TICK: Duration = Duration::from_nanos(16_666_667);

    fn save_path() -> PathBuf {
        let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let dir = env("LANTERNKIN_HOME").or_else(|| {
            if cfg!(windows) {
                env("APPDATA").map(|d| d.join("Lanternkin"))
            } else if cfg!(target_os = "macos") {
                env("HOME").map(|d| d.join("Library/Application Support/Lanternkin"))
            } else {
                env("XDG_DATA_HOME")
                    .or_else(|| env("HOME").map(|d| d.join(".local/share")))
                    .map(|d| d.join("lanternkin"))
            }
        });
        dir.unwrap_or_else(|| PathBuf::from(".")).join("lanternkin.sav")
    }

    /// `--frames N` exits after N frames; used for smoke tests.
    fn frame_limit(args: &[String]) -> Option<u64> {
        let at = args.iter().position(|a| a == "--frames")?;
        args.get(at + 1)?.parse().ok()
    }

    pub fn run() -> Result<(), String> {
        let sdl = sdl::load()?;
        let args: Vec<String> = std::env::args().collect();
        let full = args.iter().any(|a| a == "--fullscreen");
        let limit = frame_limit(&args);
        let mut screen = Screen::open(&sdl, full)?;
        let speaker = Speaker::open(&sdl);
        sdl::open_controllers(&sdl);

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        let (mut file, mut game) = SaveFile::start(save_path(), seed);
        // A full-screen start on a small screen is a handheld: no keyboard, and the pad is built in.
        let handheld = full && screen.size.0 <= 1024 && screen.size.1 <= 768;
        let mut input = Input::new();
        game.host.controls = rows(handheld, input.pads);
        game.host.open = !game.has_save() && game.host.notice.is_empty();

        let mut event = Event([0; 128]);
        let (mut last, mut due, mut frames) = (Instant::now(), Duration::ZERO, 0u64);
        'main: loop {
            let pads_before = input.pads;
            // SAFETY: the event is large enough for any that SDL writes.
            while unsafe { (sdl.poll)(&mut event) } != 0 {
                match input.take(&event) {
                    Ask::Quit => break 'main,
                    Ask::Fullscreen => screen.toggle_fullscreen(&sdl),
                    Ask::Connect(device) => input.connect(&sdl, device),
                    Ask::Nothing => {}
                }
            }
            if input.quits() {
                break;
            }
            if input.pads != pads_before {
                game.host.controls = rows(handheld, input.pads);
            }
            let now = Instant::now();
            due += (now - last).min(Duration::from_millis(100));
            last = now;
            let mut ticked = false;
            while due + Duration::from_millis(1) >= TICK {
                game.tick(input.buttons());
                due = due.saturating_sub(TICK);
                frames += 1;
                ticked = true;
            }
            if let Some(text) = game.save_out.take() {
                let written = file.write(&text);
                game.save_done(written);
            }
            speaker.feed(&sdl, &mut game.synth);
            if ticked {
                screen.show(&sdl, &game.canvas.px);
            } else {
                std::thread::sleep(Duration::from_millis(1));
            }
            if limit.is_some_and(|limit| frames >= limit) {
                println!("ok: {frames} frames, audio {}", speaker.works());
                break;
            }
        }
        // SAFETY: nothing of SDL's is used after this.
        unsafe { (sdl.quit)() };
        Ok(())
    }
}
