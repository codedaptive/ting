//! `GlyphChoice::of`.

use super::glyph_choice::GlyphChoice;
use super::glyphs::Glyphs;
use super::ansi_colors::ANSI_COLORS;
use super::clack_symbols::UNICODE_CLACK;
use super::glyphs::UNICODE_GLYPHS;

impl GlyphChoice {
    /// The choices `glyphs` was built from: Unicode keys when its keys are `UNICODE_GLYPHS`', colours when its
    /// palette is `ANSI_COLORS`, Unicode clack when its clack symbols are `UNICODE_CLACK`.
    pub fn of(glyphs: &Glyphs) -> GlyphChoice {
        GlyphChoice {
            unicode: Glyphs { colors: glyphs.colors, clack: glyphs.clack, ..UNICODE_GLYPHS } == *glyphs,
            colors: glyphs.colors == ANSI_COLORS,
            clack_unicode: glyphs.clack == UNICODE_CLACK,
        }
    }
}
