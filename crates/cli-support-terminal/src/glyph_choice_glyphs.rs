//! `GlyphChoice::glyphs`.

use super::glyph_choice::GlyphChoice;
use super::glyphs::Glyphs;
use super::ansi_colors::ANSI_COLORS;
use super::clack_symbols::ASCII_CLACK;
use super::glyphs::ASCII_GLYPHS;
use super::plain_colors::PLAIN_COLORS;
use super::clack_symbols::UNICODE_CLACK;
use super::glyphs::UNICODE_GLYPHS;

impl GlyphChoice {
    /// The glyph set these choices make, as `glyphs_for_terminal` builds it from the same choices.
    pub fn glyphs(&self) -> Glyphs {
        let base = if self.unicode { UNICODE_GLYPHS } else { ASCII_GLYPHS };
        Glyphs {
            colors: if self.colors { ANSI_COLORS } else { PLAIN_COLORS },
            clack: if self.clack_unicode { UNICODE_CLACK } else { ASCII_CLACK },
            ..base
        }
    }
}
