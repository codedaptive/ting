//! Error diagnostics shared by navigation commands.

use ::cli_support_terminal::Glyphs;
use std::io::Write;

/// Paints only the error glyph (`codegraph.ts:359-360` at `4fdda779`) and returns failure.
pub fn nav_error(glyphs: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let c = &glyphs.colors;
    let _ = writeln!(err, "{} {message}", c.paint(c.red, glyphs.err));
    1
}
