//! `log_message`: one line of the fork's `info`/`warn`/`success` helpers.

use ::cli_support_terminal::Glyphs;
use std::io::{self, Write};

/// Writes `glyph` painted in `color`, a space and `message`, as the fork's `info` (blue `info`), `warn` (yellow
/// `warn`) and `success` (green `ok`) print to stdout.
pub(super) fn log_message(out: &mut dyn Write, g: &Glyphs, color: &str, glyph: &str, message: &str) -> io::Result<()> {
    writeln!(out, "{} {message}", g.colors.paint(color, glyph))
}
