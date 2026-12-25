//! Rules shared by every target. No std, no allocation and no floats: the TI-84 Plus CE runs this too,
//! with 24-bit `usize` and about 150 KB of memory for a whole program.
#![no_std]
pub mod pad;
pub mod walk;
pub use pad::Pad;
