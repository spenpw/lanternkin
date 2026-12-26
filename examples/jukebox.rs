//! Writes every tune to a WAV file, twice through: `cargo run --release --example jukebox -- FOLDER`.
//! Tunes for places that start out under the Hush also get a `-hushed` file.
use lanternkin::{
    engine::audio::{Synth, Tune, RATE},
    world::maps::{F_ALWAYS, MAPS},
};

use std::{fs, path::Path};

fn wav(path: &Path, pcm: &[i16]) -> std::io::Result<()> {
    let n = pcm.len() as u32 * 2;
    let mut b = Vec::with_capacity(n as usize + 44);
    b.extend(b"RIFF");
    b.extend((n + 36).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    for v in [1u16, 1] {
        b.extend(v.to_le_bytes());
    }
    for v in [RATE, RATE * 2] {
        b.extend(v.to_le_bytes());
    }
    for v in [2u16, 16] {
        b.extend(v.to_le_bytes());
    }
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for s in pcm {
        b.extend(s.to_le_bytes());
    }
    fs::write(path, b)
}

fn main() -> std::io::Result<()> {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: jukebox FOLDER");
        std::process::exit(2)
    };
    fs::create_dir_all(&dir)?;
    for (i, t) in Tune::ALL.into_iter().enumerate() {
        let places: Vec<_> = MAPS.iter().filter(|m| m.tune == t).collect();
        // The first eleven tunes are the originals, which the Hush leaves alone.
        let hushed = i >= 11 && places.iter().any(|m| m.lit_by != F_ALWAYS);
        for veil in [false, true] {
            if veil && !hushed {
                continue;
            }
            let mut s = Synth::new();
            s.play(t);
            s.veil(veil);
            let mut pcm = vec![0; t.samples() * 2];
            s.fill(&mut pcm);
            let name =
                format!("{:02}-{}{}.wav", i + 1, format!("{t:?}").to_lowercase(), if veil { "-hushed" } else { "" });
            wav(&Path::new(&dir).join(&name), &pcm)?;
            println!(
                "{name:<26} {:>5.1} s  {}",
                pcm.len() as f32 / RATE as f32,
                places.iter().map(|m| m.name).collect::<Vec<_>>().join(", ")
            );
        }
    }
    Ok(())
}
