//! The partial-rebuild warning, shared by navigation and prompt injection.

use cli_support_terminal::Glyphs;
use shared::PROGRAM_NAME;
use std::io::Write;

/// Warn only during a rebuild over a finished index. Paint just the glyph.
pub fn warn_rebuild_in_progress(
    rebuilding: bool,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Result<(), String> {
    if !rebuilding {
        return Ok(());
    }
    let c = &glyphs.colors;
    writeln!(err, "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.", c.paint(c.yellow, glyphs.warn))
        .map_err(|error| error.to_string())
}
