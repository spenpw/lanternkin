//! Rules and data shared by every target and edition. On the calculator there is no std, `usize` has 24 bits and a whole
//! program gets about 150 KB, so nothing here may need more than `alloc`.
#![cfg_attr(target_arch = "ez80", no_std)]
extern crate alloc;
pub mod battle;
pub mod check;
pub mod data;
pub mod edition;
mod lazy;
pub mod pad;
pub mod roster;
pub mod walk;
pub use pad::Pad;
