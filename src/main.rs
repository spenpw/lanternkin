//! Desktop and handheld shell. SDL2 is opened at run time, so building needs no SDL files
//! and one binary uses whatever video/audio driver the device's own SDL2 supports.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
#[path = "platform/bindings.rs"]
mod bindings;
#[cfg(not(target_arch = "wasm32"))]
#[path = "platform/savefile.rs"]
mod savefile;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    if let Err(e) = native::run() {
        eprintln!("lanternkin: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use crate::{
        bindings::{find, rows, Pads, FULLSCREEN, JOY, KEYS, PAD, QUIT},
        savefile::SaveFile,
    };
    use lanternkin::{
        engine::audio::RATE,
        engine::gfx::{H, PH, PW, W},
        game::Pad,
    };
    use libloading::Library;
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    type P = *mut c_void;

    macro_rules! sdl { ($($name:ident: $sym:literal, fn($($a:ty),*) $(-> $r:ty)?;)*) => {
        struct Sdl { $($name: unsafe extern "C" fn($($a),*) $(-> $r)?,)* _lib: Library }
        impl Sdl {
            unsafe fn bind(lib: Library) -> Result<Self, String> {
                $(let $name = *lib.get::<unsafe extern "C" fn($($a),*) $(-> $r)?>(concat!($sym, "\0").as_bytes()).map_err(|e| e.to_string())?;)*
                Ok(Sdl { $($name,)* _lib: lib })
            }
        }
    } }
    sdl! {
        init: "SDL_Init", fn(u32) -> c_int;
        quit: "SDL_Quit", fn();
        error: "SDL_GetError", fn() -> *const c_char;
        hint: "SDL_SetHint", fn(*const c_char, *const c_char) -> c_int;
        window: "SDL_CreateWindow", fn(*const c_char, c_int, c_int, c_int, c_int, u32) -> P;
        fullscreen: "SDL_SetWindowFullscreen", fn(P, u32) -> c_int;
        cursor: "SDL_ShowCursor", fn(c_int) -> c_int;
        renderer: "SDL_CreateRenderer", fn(P, c_int, u32) -> P;
        logical: "SDL_RenderSetLogicalSize", fn(P, c_int, c_int) -> c_int;
        texture: "SDL_CreateTexture", fn(P, u32, c_int, c_int, c_int) -> P;
        output: "SDL_GetRendererOutputSize", fn(P, *mut c_int, *mut c_int) -> c_int;
        update: "SDL_UpdateTexture", fn(P, *const c_void, *const c_void, c_int) -> c_int;
        clear: "SDL_RenderClear", fn(P) -> c_int;
        copy: "SDL_RenderCopy", fn(P, P, *const c_void, *const c_void) -> c_int;
        present: "SDL_RenderPresent", fn(P);
        poll: "SDL_PollEvent", fn(*mut Event) -> c_int;
        is_pad: "SDL_IsGameController", fn(c_int) -> c_int;
        open_pad: "SDL_GameControllerOpen", fn(c_int) -> P;
        open_joy: "SDL_JoystickOpen", fn(c_int) -> P;
        open_audio: "SDL_OpenAudioDevice", fn(*const c_char, c_int, *const Spec, *mut Spec, c_int) -> u32;
        pause: "SDL_PauseAudioDevice", fn(u32, c_int);
        queue: "SDL_QueueAudio", fn(u32, *const c_void, u32) -> c_int;
        queued: "SDL_GetQueuedAudioSize", fn(u32) -> u32;
    }

    #[repr(C, align(8))]
    struct Event([u8; 128]);
    #[repr(C)]
    struct Spec {
        freq: c_int,
        format: u16,
        channels: u8,
        silence: u8,
        samples: u16,
        pad: u16,
        size: u32,
        callback: P,
        user: P,
    }

    fn load() -> Result<Sdl, String> {
        let mut names: Vec<PathBuf> = vec![];
        let file = if cfg!(windows) {
            "SDL2.dll"
        } else if cfg!(target_os = "macos") {
            "libSDL2-2.0.0.dylib"
        } else {
            "libSDL2-2.0.so.0"
        };
        if cfg!(any(windows, target_os = "macos")) {
            if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
                names.push(d.join(file));
            }
        }
        names.push(file.into());
        if cfg!(target_os = "macos") {
            for d in ["/opt/homebrew/lib", "/usr/local/lib"] {
                names.push(PathBuf::from(d).join(file));
            }
        }
        for n in &names {
            // SAFETY: SDL2's initialisers have no preconditions, and the signatures above match its C API.
            if let Ok(l) = unsafe { Library::new(n) } {
                return unsafe { Sdl::bind(l) };
            }
        }
        Err(format!(
            "could not find SDL2 ({file}). Install it with your package manager, or put it next to the game."
        ))
    }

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

    pub fn run() -> Result<(), String> {
        let s = load()?;
        let args: Vec<String> = std::env::args().collect();
        let mut full = args.iter().any(|a| a == "--fullscreen");
        // `--frames N` exits after N frames; used for smoke tests.
        let limit = args
            .iter()
            .position(|a| a == "--frames")
            .and_then(|i| args.get(i + 1))
            .and_then(|n| n.parse::<u64>().ok());
        // SAFETY: plain SDL2 calls on the main thread, with valid pointers that outlive each call.
        unsafe {
            let err = || CStr::from_ptr((s.error)()).to_string_lossy().into_owned();
            let c = |t: &str| CString::new(t).unwrap();
            (s.hint)(c("SDL_RENDER_SCALE_QUALITY").as_ptr(), c("linear").as_ptr());
            if (s.init)(0x20) != 0 {
                return Err(format!("video: {}", err()));
            }
            let sound = (s.init)(0x10) == 0;
            (s.init)(0x2000);
            let mut flags = 0x20 | if full { 0x1001 } else { 0 };
            let title = c("Lanternkin");
            let mut win = (s.window)(title.as_ptr(), 0x2FFF0000, 0x2FFF0000, W * 3, H * 3, flags);
            if win.is_null() {
                flags = 0;
                win = (s.window)(title.as_ptr(), 0, 0, W * 2, H * 2, flags);
            }
            if win.is_null() {
                return Err(format!("window: {}", err()));
            }
            if full {
                (s.cursor)(0);
            }
            let mut ren = (s.renderer)(win, -1, 0x2 | 0x4);
            if ren.is_null() {
                ren = (s.renderer)(win, -1, 0);
            }
            if ren.is_null() {
                return Err(format!("renderer: {}", err()));
            }
            (s.logical)(ren, W, H);
            // On a 640x480 handheld the picture maps 1:1. On other sizes it is doubled first and then
            // scaled smoothly, which keeps pixels crisp and evenly sized.
            let (mut ow, mut oh) = (0, 0);
            (s.output)(ren, &mut ow, &mut oh);
            let up = if (ow, oh) == (PW, PH) { 1usize } else { 2 };
            let mut big = vec![0u32; if up == 2 { (PW * PH * 4) as usize } else { 0 }];
            let tex = (s.texture)(ren, 0x16362004, 1, PW * up as c_int, PH * up as c_int);
            if tex.is_null() {
                return Err(format!("texture: {}", err()));
            }
            let dev = if sound {
                let want = Spec {
                    freq: RATE as c_int,
                    format: 0x8010,
                    channels: 1,
                    silence: 0,
                    samples: 512,
                    pad: 0,
                    size: 0,
                    callback: std::ptr::null_mut(),
                    user: std::ptr::null_mut(),
                };
                (s.open_audio)(std::ptr::null(), 0, &want, std::ptr::null_mut(), 0)
            } else {
                0
            };
            if dev != 0 {
                (s.pause)(dev, 0);
            }

            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64);
            let (mut file, mut g) = SaveFile::start(save_path(), seed);
            // A full-screen start on a small screen is a handheld: no keyboard, and the pad is built in.
            let handheld = full && ow <= 1024 && oh <= 768;
            let mut pads = Pads::None;
            g.host.controls = rows(handheld, pads);
            g.host.open = !g.has_save() && g.host.notice.is_empty();
            let (mut keys, mut btn, mut axis, mut hat) = (0u16, 0u16, 0u16, 0u16);
            let mut mapped = false;
            let mut ev = Event([0; 128]);
            let mut pcm = [0i16; 512];
            let step = Duration::from_nanos(16_666_667);
            let (mut last, mut acc, mut frames) = (Instant::now(), Duration::ZERO, 0u64);
            'main: loop {
                let had = pads;
                while (s.poll)(&mut ev) != 0 {
                    let e = &ev.0;
                    let i32_at = |i: usize| i32::from_ne_bytes([e[i], e[i + 1], e[i + 2], e[i + 3]]);
                    let put = |held: &mut u16, b: u16, on: bool| if on { *held |= b } else { *held &= !b };
                    match i32_at(0) as u32 {
                        0x100 => break 'main,
                        t @ (0x300 | 0x301) => {
                            let scan = i32_at(16);
                            if t == 0x300 && scan == FULLSCREEN.0 && e[13] == 0 {
                                full = !full;
                                (s.fullscreen)(win, if full { 0x1001 } else { 0 });
                                (s.cursor)(!full as c_int);
                            }
                            put(&mut keys, find(KEYS, scan), t == 0x300);
                        }
                        // Focus lost: drop held keys so nobody walks into the sea.
                        0x200 if e[12] == 13 => {
                            keys = 0;
                            btn = 0;
                            axis = 0;
                            hat = 0;
                        }
                        0x605 => {
                            let i = i32_at(8);
                            if (s.is_pad)(i) != 0 {
                                (s.open_pad)(i);
                                mapped = true;
                                pads = Pads::Mapped;
                            } else {
                                (s.open_joy)(i);
                            }
                        }
                        t @ (0x651 | 0x652) => put(&mut btn, find(PAD, e[12] as i32), t == 0x651),
                        t @ (0x603 | 0x604) if !mapped => {
                            pads = Pads::Raw;
                            put(&mut btn, find(JOY, e[12] as i32), t == 0x603);
                        }
                        0x602 if !mapped => {
                            let v = e[13];
                            hat = 0;
                            for (m, b) in [(1, Pad::UP), (2, Pad::RIGHT), (4, Pad::DOWN), (8, Pad::LEFT)] {
                                if v & m != 0 {
                                    hat |= b;
                                }
                            }
                        }
                        t @ (0x650 | 0x600) if (t == 0x650) == mapped && e[12] < 2 => {
                            let v = i16::from_ne_bytes([e[16], e[17]]);
                            let (neg, pos) = if e[12] == 0 { (Pad::LEFT, Pad::RIGHT) } else { (Pad::UP, Pad::DOWN) };
                            put(&mut axis, neg, v < -16000);
                            put(&mut axis, pos, v > 16000);
                        }
                        _ => {}
                    }
                }
                if btn & QUIT == QUIT {
                    break;
                }
                if pads != had {
                    g.host.controls = rows(handheld, pads);
                }
                let now = Instant::now();
                acc += (now - last).min(Duration::from_millis(100));
                last = now;
                let mut ran = false;
                while acc + Duration::from_millis(1) >= step {
                    g.tick(keys | btn | axis | hat);
                    acc = acc.saturating_sub(step);
                    frames += 1;
                    ran = true;
                }
                if let Some(t) = g.save_out.take() {
                    let r = file.write(&t);
                    g.save_done(r);
                }
                if dev != 0 {
                    while (s.queued)(dev) < RATE / 1000 * 2 * 70 {
                        g.synth.fill(&mut pcm);
                        if (s.queue)(dev, pcm.as_ptr().cast(), 1024) != 0 {
                            break;
                        }
                    }
                }
                if ran {
                    let pw = PW as usize;
                    if up == 2 {
                        for (src, dst) in g.canvas.px.chunks_exact(pw).zip(big.chunks_exact_mut(pw * 4)) {
                            let (a, b) = dst.split_at_mut(pw * 2);
                            for (p, q) in src.iter().zip(a.chunks_exact_mut(2)) {
                                q.fill(*p);
                            }
                            b.copy_from_slice(a);
                        }
                    }
                    let px = if up == 2 { &big } else { &g.canvas.px };
                    (s.update)(tex, std::ptr::null(), px.as_ptr().cast(), PW * up as c_int * 4);
                    (s.clear)(ren);
                    (s.copy)(ren, tex, std::ptr::null(), std::ptr::null());
                    (s.present)(ren);
                } else {
                    std::thread::sleep(Duration::from_millis(1));
                }
                if limit.is_some_and(|l| frames >= l) {
                    println!("ok: {frames} frames, audio {}", dev != 0);
                    break;
                }
            }
            (s.quit)();
        }
        Ok(())
    }
}
