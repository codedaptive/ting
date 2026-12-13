//! Which glyph set a process picked, in a form that crosses the wire.

use serde::{Deserialize, Serialize};

/// The three choices that make up a process's `Glyphs` (`glyphs_for_terminal`): the Unicode or ASCII glyph keys,
/// the ANSI or plain palette, and clack's Unicode or ASCII symbols. A CLI command sends it with its request so the
/// server renders with the glyphs the command's terminal would show (`of`, then `glyphs` on the server).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlyphChoice {
    /// `UNICODE_GLYPHS`' keys when true, `ASCII_GLYPHS`' otherwise.
    pub unicode: bool,
    /// `ANSI_COLORS` when true, `PLAIN_COLORS` otherwise.
    pub colors: bool,
    /// `UNICODE_CLACK` when true, `ASCII_CLACK` otherwise.
    pub clack_unicode: bool,
}
