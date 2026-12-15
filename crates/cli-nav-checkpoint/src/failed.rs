//! `failed`: the checkpoint command's failure line.

use ::cli_support_terminal::Glyphs;
use std::io::Write;

/// `<err glyph> Checkpoint failed: <message>` on `err`, the glyph uncoloured; exit 1.
pub(crate) fn failed(glyphs: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Checkpoint failed: {message}", glyphs.err);
    1
}
