//! The save file on desktop and handhelds. A save that won't load is never overwritten: it is renamed first.
use lanternkin::game::Game;
use std::io::{Error, ErrorKind, Write};
use std::path::{Path, PathBuf};

pub struct SaveFile {
    path: PathBuf,
    /// The file there now can't be loaded, so it has to be moved aside before anything is written.
    keep: bool,
}

/// A reason a player can act on.
fn why(e: &Error) -> String {
    match e.kind() {
        ErrorKind::PermissionDenied => "The game isn't allowed to use its save folder.".into(),
        ErrorKind::ReadOnlyFilesystem => "The disk or card is read-only.".into(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "The disk or card is full.".into(),
        ErrorKind::NotFound => "The save folder is missing and couldn't be made.".into(),
        ErrorKind::NotADirectory | ErrorKind::AlreadyExists => {
            "Something else is where the save folder should be.".into()
        }
        _ => format!("The system says: {e}."),
    }
}

impl SaveFile {
    /// Starts the game from the save at `path`. If there is one but it won't load, the title screen says so.
    pub fn start(path: PathBuf, seed: u64) -> (SaveFile, Game) {
        let read = std::fs::read(&path);
        let none = matches!(&read, Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory));
        let text = read.as_ref().ok().and_then(|b| std::str::from_utf8(b).ok());
        let mut g = Game::new(seed, text);
        let keep = !none && !g.has_save();
        let s = SaveFile { path, keep };
        if keep {
            let what = match &read {
                Err(e) => format!("Your save could not be opened. {}", why(e)),
                Ok(_) => "Your save could not be loaded. It may be damaged, or from a newer version.".into(),
            };
            let name = s.aside().ok().and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()));
            g.host.set_notice(&format!(
                "{what} If you begin again, it is kept{}.",
                name.map_or(String::new(), |n| format!(" as {n}"))
            ));
        }
        (s, g)
    }

    /// A name beside the save that nothing uses yet.
    fn aside(&self) -> std::io::Result<PathBuf> {
        let mut n = 1;
        loop {
            let p = self.path.with_file_name(if n == 1 {
                "lanternkin-old.sav".into()
            } else {
                format!("lanternkin-old-{n}.sav")
            });
            match p.symlink_metadata() {
                Ok(_) => n += 1,
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(p),
                Err(e) => return Err(e),
            }
        }
    }

    pub fn write(&mut self, text: &str) -> Result<(), String> {
        self.put(text).map_err(|e| {
            eprintln!("could not save to {}: {e}", self.path.display());
            why(&e)
        })
    }

    fn put(&mut self, text: &str) -> std::io::Result<()> {
        if let Some(d) = self.path.parent().filter(|d| *d != Path::new("")) {
            std::fs::create_dir_all(d)?;
        }
        // Write, then rename, so losing power mid-save cannot destroy the old file.
        let tmp = self.path.with_extension("tmp");
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        if self.keep {
            match std::fs::rename(&self.path, self.aside()?) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
                _ => self.keep = false, // moved, or someone already took it away
            }
        }
        std::fs::rename(&tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanternkin::game::Pad;
    use lanternkin::world::maps::F_START;

    /// A new, empty folder, removed again afterwards.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let d = std::env::temp_dir().join(format!("lanternkin-test-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
        fn sav(&self) -> PathBuf {
            self.0.join("lanternkin.sav")
        }
        fn read(&self, n: &str) -> Vec<u8> {
            std::fs::read(self.0.join(n)).unwrap()
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const GOOD: &str = "lanternkin 1\npos 0 11 8 1\nhome 1 7 7\ncoins 1234\nparty 2,6,0,20,0,1.26\n";
    /// What the shell does each frame, with drawing off.
    fn run(s: &mut SaveFile, g: &mut Game, b: u16, n: usize) {
        for _ in 0..n {
            g.tick(b);
            if let Some(t) = g.save_out.take() {
                let r = s.write(&t);
                g.save_done(r);
            }
        }
    }

    fn tap(s: &mut SaveFile, g: &mut Game, b: u16) {
        run(s, g, b, 2);
        run(s, g, 0, 4);
    }

    /// New game from the title, as far as being able to save.
    fn begin(s: &mut SaveFile, g: &mut Game) {
        g.drawing = false;
        tap(s, g, Pad::A);
        run(s, g, 0, 40);
        for _ in 0..20 {
            tap(s, g, Pad::A);
            run(s, g, 0, 20);
        }
        assert!(g.idle(), "{}", g.debug());
        g.flags[F_START] = true;
        g.party.push(lanternkin::battle::Kin::new(0, 5));
    }

    fn menu_save(s: &mut SaveFile, g: &mut Game) {
        tap(s, g, Pad::START);
        for _ in 0..3 {
            tap(s, g, Pad::UP);
        } // Save is third from the end
        tap(s, g, Pad::A);
    }

    #[test]
    fn saves_make_a_missing_folder_and_load_again() {
        let d = Dir::new("missing");
        let p = d.0.join("a/b/lanternkin.sav");
        let (mut s, mut g) = SaveFile::start(p.clone(), 1);
        assert!(!g.has_save() && g.host.notice.is_empty(), "no save is not a problem to report");
        begin(&mut s, &mut g);
        menu_save(&mut s, &mut g);
        assert!(!g.host.failing() && g.idle());
        let (_, g) = SaveFile::start(p, 1);
        assert!(g.has_save() && g.host.notice.is_empty());
    }

    #[test]
    fn an_unloadable_save_is_kept_and_never_overwritten() {
        let mut cut = GOOD.to_string();
        cut.truncate(GOOD.len() - 9);
        let zeros = [GOOD.as_bytes(), &[0; 64]].concat();
        let alone = "lanternkin 1\npos 0 11 8 1\nhome 1 7 7\nflags ".to_string() + &"1".repeat(97) + "\n";
        for (i, bad) in [&b"nonsense"[..], b"", cut.as_bytes(), alone.as_bytes(), &zeros, &[0xff, 0xfe, 0, 200]]
            .into_iter()
            .enumerate()
        {
            let d = Dir::new(&format!("bad{i}"));
            std::fs::write(d.sav(), bad).unwrap();
            // Looking changes nothing, however often.
            for _ in 0..2 {
                let (_, g) = SaveFile::start(d.sav(), 1);
                assert!(!g.has_save() && g.host.notice.contains("lanternkin-old.sav"), "{}", g.host.notice);
                assert_eq!(d.read("lanternkin.sav"), bad);
            }
            let (mut s, mut g) = SaveFile::start(d.sav(), 1);
            begin(&mut s, &mut g);
            for _ in 0..2 {
                menu_save(&mut s, &mut g);
                assert!(!g.host.failing());
            }
            assert_eq!(d.read("lanternkin-old.sav"), bad);
            assert!(SaveFile::start(d.sav(), 1).1.has_save());
            // A second bad save gets its own name.
            std::fs::write(d.sav(), b"worse").unwrap();
            SaveFile::start(d.sav(), 1).0.write(GOOD).unwrap();
            assert_eq!(
                (d.read("lanternkin-old.sav"), d.read("lanternkin-old-2.sav")),
                (bad.to_vec(), b"worse".to_vec())
            );
        }
    }

    #[test]
    fn something_that_is_not_a_file_is_moved_aside_too() {
        let d = Dir::new("folder");
        std::fs::create_dir(d.sav()).unwrap();
        let (mut s, g) = SaveFile::start(d.sav(), 1);
        assert!(g.host.notice.starts_with("Your save could not be opened."));
        s.write(GOOD).unwrap();
        assert!(d.0.join("lanternkin-old.sav").is_dir() && d.read("lanternkin.sav") == GOOD.as_bytes());
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_folder_is_reported_once_and_recovers() {
        use std::os::unix::fs::PermissionsExt;
        let d = Dir::new("readonly");
        let mode = |m| std::fs::set_permissions(&d.0, std::fs::Permissions::from_mode(m)).unwrap();
        std::fs::write(d.sav(), GOOD).unwrap();
        mode(0o555);
        if std::fs::write(d.0.join("probe"), "").is_ok() {
            return;
        } // running as root, who may write anywhere
        let (mut s, mut g) = SaveFile::start(d.sav(), 1);
        g.drawing = false;
        g.flags[F_START] = true;
        assert!(g.has_save());
        tap(&mut s, &mut g, Pad::A);
        run(&mut s, &mut g, 0, 60); // arriving autosaves
        assert!(g.host.failing() && !g.idle(), "the first failure is explained");
        for _ in 0..10 {
            tap(&mut s, &mut g, Pad::A);
            run(&mut s, &mut g, 0, 20);
        }
        assert!(g.idle());
        assert!(g.save_now());
        run(&mut s, &mut g, 0, 3);
        assert!(g.host.failing() && g.idle(), "later autosaves stay quiet");
        menu_save(&mut s, &mut g);
        assert!(!g.idle(), "but choosing Save always gets an answer");
        for _ in 0..10 {
            tap(&mut s, &mut g, Pad::A);
            run(&mut s, &mut g, 0, 20);
        }
        assert_eq!(d.read("lanternkin.sav"), GOOD.as_bytes());
        mode(0o755);
        menu_save(&mut s, &mut g);
        assert!(!g.host.failing() && g.idle());
        assert_ne!(d.read("lanternkin.sav"), GOOD.as_bytes());
    }
}
