//! SDL2, opened at run time: its functions, the window and the sound device.
use lanternkin::engine::audio::{Synth, RATE};
use lanternkin::engine::gfx::{H, PH, PW, W};
use libloading::Library;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::PathBuf;

type P = *mut c_void;

macro_rules! sdl { ($($name:ident: $sym:literal, fn($($a:ty),*) $(-> $r:ty)?;)*) => {
    pub struct Sdl { $(pub $name: unsafe extern "C" fn($($a),*) $(-> $r)?,)* _lib: Library }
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
pub struct Event(pub [u8; 128]);

impl Event {
    pub fn int(&self, at: usize) -> i32 {
        let e = &self.0;
        i32::from_ne_bytes([e[at], e[at + 1], e[at + 2], e[at + 3]])
    }
}

#[repr(C)]
pub struct Spec {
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

// `SDL_Init` parts, then window flags.
const VIDEO: u32 = 0x20;
const AUDIO: u32 = 0x10;
const CONTROLLERS: u32 = 0x2000;
const RESIZABLE: u32 = 0x20;
const FULLSCREEN: u32 = 0x1001;

pub fn load() -> Result<Sdl, String> {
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

fn text(t: &str) -> CString {
    CString::new(t).unwrap()
}

impl Sdl {
    fn failed(&self, what: &str) -> String {
        // SAFETY: SDL's error text is always a valid string, copied before the next call.
        let why = unsafe { CStr::from_ptr((self.error)()) };
        format!("{what}: {}", why.to_string_lossy())
    }
}

/// The window, and how the game's picture gets onto it.
pub struct Screen {
    window: P,
    renderer: P,
    texture: P,
    /// On a 640x480 handheld the picture maps 1:1. On other sizes it is doubled first and then
    /// scaled smoothly, which keeps pixels crisp and evenly sized.
    scale: usize,
    doubled: Vec<u32>,
    full: bool,
    /// Whether the renderer is the accelerated one, or the software fallback.
    hw: bool,
    /// The size of the screen in real pixels.
    pub size: (i32, i32),
}

impl Screen {
    /// One line describing how the picture reaches the screen, for the stats log.
    pub fn describe(&self) -> String {
        format!(
            "screen {}x{}{} scale {} renderer {}",
            self.size.0,
            self.size.1,
            if self.full { " fullscreen" } else { "" },
            self.scale,
            if self.hw { "accelerated" } else { "software" }
        )
    }
}

// SAFETY for all of the calls below: plain SDL2 calls on the main thread, with valid pointers that outlive each call.
impl Screen {
    pub fn open(sdl: &Sdl, full: bool) -> Result<Self, String> {
        unsafe {
            (sdl.hint)(text("SDL_RENDER_SCALE_QUALITY").as_ptr(), text("linear").as_ptr());
            if (sdl.init)(VIDEO) != 0 {
                return Err(sdl.failed("video"));
            }
            let title = text("Lanternkin");
            let flags = RESIZABLE | if full { FULLSCREEN } else { 0 };
            let mut window = (sdl.window)(title.as_ptr(), 0x2FFF0000, 0x2FFF0000, W * 3, H * 3, flags);
            if window.is_null() {
                window = (sdl.window)(title.as_ptr(), 0, 0, W * 2, H * 2, 0);
            }
            if window.is_null() {
                return Err(sdl.failed("window"));
            }
            if full {
                (sdl.cursor)(0);
            }
            // LANTERNKIN_RENDERER=software forces the CPU path, for comparing on a device
            // whose "accelerated" driver turns out to be slower than the fallback.
            let force_software = std::env::var_os("LANTERNKIN_RENDERER")
                .is_some_and(|v| v == "software" || v == "0");
            let mut renderer = if force_software {
                std::ptr::null_mut()
            } else {
                (sdl.renderer)(window, -1, 0x2 | 0x4)
            };
            let hw = !renderer.is_null();
            if renderer.is_null() {
                renderer = (sdl.renderer)(window, -1, 0);
            }
            if renderer.is_null() {
                return Err(sdl.failed("renderer"));
            }
            (sdl.logical)(renderer, W, H);
            let mut size = (0, 0);
            (sdl.output)(renderer, &mut size.0, &mut size.1);
            let scale = if size == (PW, PH) { 1usize } else { 2 };
            let doubled = vec![0u32; if scale == 2 { (PW * PH * 4) as usize } else { 0 }];
            let texture = (sdl.texture)(renderer, 0x16362004, 1, PW * scale as c_int, PH * scale as c_int);
            if texture.is_null() {
                return Err(sdl.failed("texture"));
            }
            Ok(Screen { window, renderer, texture, scale, doubled, full, hw, size })
        }
    }

    pub fn toggle_fullscreen(&mut self, sdl: &Sdl) {
        self.full = !self.full;
        unsafe {
            (sdl.fullscreen)(self.window, if self.full { FULLSCREEN } else { 0 });
            (sdl.cursor)(!self.full as c_int);
        }
    }

    pub fn show(&mut self, sdl: &Sdl, picture: &[u32]) {
        let width = PW as usize;
        if self.scale == 2 {
            for (src, dst) in picture.chunks_exact(width).zip(self.doubled.chunks_exact_mut(width * 4)) {
                let (upper, lower) = dst.split_at_mut(width * 2);
                for (pixel, pair) in src.iter().zip(upper.chunks_exact_mut(2)) {
                    pair.fill(*pixel);
                }
                lower.copy_from_slice(upper);
            }
        }
        let pixels = if self.scale == 2 { &self.doubled } else { picture };
        unsafe {
            (sdl.update)(self.texture, std::ptr::null(), pixels.as_ptr().cast(), PW * self.scale as c_int * 4);
            (sdl.clear)(self.renderer);
            (sdl.copy)(self.renderer, self.texture, std::ptr::null(), std::ptr::null());
            (sdl.present)(self.renderer);
        }
    }
}

/// The sound device; 0 if there is none, and then the game simply stays silent.
pub struct Speaker(u32);

impl Speaker {
    pub fn open(sdl: &Sdl) -> Self {
        unsafe {
            if (sdl.init)(AUDIO) != 0 {
                return Speaker(0);
            }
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
            let device = (sdl.open_audio)(std::ptr::null(), 0, &want, std::ptr::null_mut(), 0);
            if device != 0 {
                (sdl.pause)(device, 0);
            }
            Speaker(device)
        }
    }

    pub fn works(&self) -> bool {
        self.0 != 0
    }

    /// Keeps about 140 ms of sound waiting to be played, enough to carry the music through a
    /// slow frame or a map change without a gap.
    pub fn feed(&self, sdl: &Sdl, synth: &mut Synth) {
        if !self.works() {
            return;
        }
        let mut samples = [0i16; 512];
        unsafe {
            while (sdl.queued)(self.0) < RATE / 1000 * 2 * 140 {
                synth.fill(&mut samples);
                if (sdl.queue)(self.0, samples.as_ptr().cast(), 1024) != 0 {
                    break;
                }
            }
        }
    }
}

/// Starts looking for controllers. The game works without any.
pub fn open_controllers(sdl: &Sdl) {
    unsafe { (sdl.init)(CONTROLLERS) };
}
