//! Where the game meets the program around it: messages between the two (`host`) and the browser's side of it (`web`).
//! What only the program itself needs, src/main.rs takes from `bindings.rs` and `savefile.rs` beside this.
pub mod host;
pub mod web;
