//! Fights the core's sample battles on the calculator. Every line should end in "same".
#![no_std]
#![no_main]
extern crate alloc;
use core::fmt::Write;
use ferrisce::{os, time};
use lanternkin_core::check::{bout, BOUTS};

#[path = "../../src/archive.rs"]
mod archive;

ferrisce::entry!(run);
fn run() -> u8 {
    os::clear_home();
    if !archive::file("LKBOOK").is_some_and(lanternkin_core::book::open) { os::print("LKBOOK is missing."); os::wait_key(); return 1; }
    let mut bad = 0;
    for (i, want) in BOUTS.iter().enumerate() {
        let t = time::ticks();
        let same = bout(i as u32) == *want;
        bad += !same as u8;
        let _ = write!(os::Home, "{i}: {} ms {}", time::elapsed(t) / 33, if same { "same" } else { "DIFFERENT" });
        os::new_line();
    }
    os::wait_key();
    bad
}
