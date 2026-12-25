//! Software canvas, bitmap font, and the vector-ish pixel painter used for all art.
//! Layout uses a 320x240 grid of logical units; everything is drawn with RES real pixels
//! per unit, so shapes, sprites and text all share the same fine pixel size.
mod canvas;
mod color;
mod painter;
mod text;
use std::sync::OnceLock;
pub use {canvas::*, color::*, painter::*, text::*};

/// Logical screen size, used for layout.
pub const W: i32 = 320;
pub const H: i32 = 240;

/// Real pixels per logical unit, and the real screen size.
pub const RES: i32 = 2;
pub const PW: i32 = W * RES;
pub const PH: i32 = H * RES;
