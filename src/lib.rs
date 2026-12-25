pub mod battle;
pub mod data;
pub mod engine;
pub mod features;
pub mod flags;
pub mod game;
pub mod kin;
pub mod menus;
pub mod platform;
pub mod story;
pub mod world;

// The unit tests share their helpers with the tests in tests/, which know this crate by its name.
#[cfg(test)]
extern crate self as lanternkin;
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;
