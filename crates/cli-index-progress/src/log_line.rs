//! One summary line in either drawing.

use super::log_style::LogStyle;
use ::cli_support_terminal::{clack_log, ClackLevel, Glyphs};
use std::io::{self, Write};

/// Writes `message` at `level`. `Plain`: the level's unpainted glyph (`ok`, `info`, `warn`, `err`), a space and
/// the message, or the message alone at `Message` level. `Clack`: `clack_log` at that level.
pub fn log_line(
    style: LogStyle, level: ClackLevel, message: &str, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    if style == LogStyle::Clack {
        return clack_log(level, message, g, out);
    }
    let glyph = match level {
        ClackLevel::Success => g.ok,
        ClackLevel::Info => g.info,
        ClackLevel::Warn => g.warn,
        ClackLevel::Error => g.err,
        ClackLevel::Message => return writeln!(out, "{message}"),
    };
    writeln!(out, "{glyph} {message}")
}
