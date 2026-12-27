//! Lanternkin, an original little RPG. `game::Game` is all of it: give it the buttons sixty times a second, and take a
//! picture, sound and now and then a save from it. It knows no files, keys or windows. Those belong to src/main.rs.
//!
//! The rules and tables are in core/, which other editions of the game share.
//!
//! docs/ARCHITECTURE.md is a map of these modules, and CONTRIBUTING.md shows how to add things.
pub mod battle;
pub mod engine;
pub mod features;
pub mod flags;
pub mod game;
pub mod kin;
pub mod menus;
pub mod platform;
pub mod story;
pub mod world;
pub use lanternkin_core::{data, edition};

// The unit tests share their helpers with the tests in tests/, which know this crate by its name.
#[cfg(test)]
extern crate self as lanternkin;
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;
