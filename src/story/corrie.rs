//! Corrie Lantry, the rival: seven friendly bouts from Fernway to the Tallow Light (docs/STORY.md section 4).
//! Flags 190 to 196, and 248 for the letter to old saves. Markers on old maps: `a d`. How to build it: see the top of mod.rs.
use super::Chunk;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk { ..Chunk::PLAIN };
