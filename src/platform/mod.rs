//! Where the game meets the program around it: messages between the two (`host`) and the browser's side of it (`web`).
//! What only the program itself needs, src/main.rs takes from the files beside this: `sdl.rs` (window and
//! sound), `input.rs` and `bindings.rs` (buttons) and `savefile.rs`.
pub mod host;
pub mod web;
