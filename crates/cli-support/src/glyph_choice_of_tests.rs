// codechi:test zit
use super::{GlyphChoice, Glyphs, ANSI_COLORS, ASCII_CLACK, ASCII_GLYPHS, UNICODE_CLACK, UNICODE_GLYPHS};

#[test]
fn zut_of_reads_each_choice_from_a_built_glyph_set() {
    let rows = [
        (UNICODE_GLYPHS, GlyphChoice { unicode: true, colors: false, clack_unicode: true }),
        (ASCII_GLYPHS, GlyphChoice { unicode: false, colors: false, clack_unicode: false }),
        (Glyphs { colors: ANSI_COLORS, clack: UNICODE_CLACK, ..ASCII_GLYPHS },
            GlyphChoice { unicode: false, colors: true, clack_unicode: true }),
        (Glyphs { colors: ANSI_COLORS, clack: ASCII_CLACK, ..UNICODE_GLYPHS },
            GlyphChoice { unicode: true, colors: true, clack_unicode: false }),
    ];
    for (glyphs, expected) in rows {
        assert_eq!(GlyphChoice::of(&glyphs), expected, "{glyphs:?}");
    }
}
