//! The rules and tables that every edition of Lanternkin shares: battles, kin, moves, items and keepers.
//!
//! The smallest machine it has to suit is a calculator with no operating system to speak of, so nothing here may use
//! more of the standard library than `alloc`. The compiler sees to that. Drawing, sound and maps belong to the crate
//! above, and so does every story but Lite's, which is `tale`. What differs between editions is in `edition`.
#![no_std]
extern crate alloc;
// Only for `lazy`, and for the tests.
extern crate std;

pub mod battle;
pub mod data;
pub mod edition;
pub mod kin;
mod lazy;
pub mod pad;
/// What the standard library would bring along by itself.
mod prelude {
    pub use alloc::{format, string::String, vec, vec::Vec};
}
pub mod reader;
pub mod rng;
pub mod save;
pub mod tale;
pub mod walk;
