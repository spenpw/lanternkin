//! Fights the core's sample battles on the calculator. Every line should end in "same".
#![no_std]
#![no_main]
use core::fmt::Write;
use ferrisce::{os, time};
use lanternkin_core::check::{bout, BOUTS};

ferrisce::entry!(run);
fn run() -> u8 {
    os::clear_home();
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
