//! Rules and data shared by every target and edition. On the calculator there is no std, `usize` has 24 bits and a whole
//! program gets about 150 KB, so nothing here may need more than `alloc`.
#![cfg_attr(target_arch = "ez80", no_std)]
// There the tables come from the book, so what builds them here goes unused.
#![cfg_attr(target_arch = "ez80", allow(dead_code, unused_imports))]
extern crate alloc;
pub mod battle;
pub mod book;
pub mod check;
pub mod data;
pub mod edition;
pub mod font;
mod lazy;
/// The calculator counts in 24 bits, and anything wider takes far more code and time. No number in the rules comes near
/// eight million, so there `i32` is as wide as the machine; `tests::fits` in battle.rs looks after that.
#[cfg(target_arch = "ez80")]
#[allow(non_camel_case_types)]
pub mod int { pub type i32 = isize; }
pub mod pad;
pub mod roster;
pub mod save;
pub mod stage;
pub mod tale;
pub mod walk;
pub use pad::Pad;
