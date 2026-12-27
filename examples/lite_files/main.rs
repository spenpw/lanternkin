//! Writes the files that Lite's story comes in, out of the full game's own maps and words:
//! `cargo run --example lite_files FOLDER`. core/src/tale.rs reads them.
mod story;

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).expect("the folder to write to");
    std::fs::create_dir_all(&folder)?;
    let mut total = 0;
    let mut write = |name: String, bytes: Vec<u8>| {
        total += bytes.len();
        std::fs::write(format!("{folder}/{name}.bin"), bytes)
    };
    for id in story::LITE {
        write(format!("land{id}"), story::front(id, 0))?;
    }
    write("tale".into(), story::tale())?;
    println!("{total} bytes");
    Ok(())
}
