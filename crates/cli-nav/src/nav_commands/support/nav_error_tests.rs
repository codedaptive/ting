// codechi:test rit
//! The fork's `error()`: the error glyph, a space and the message, on stderr; the command then exits 1.

use super::nav_error;
use ::cli_support::{Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn color_error_paints_only_the_glyph() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(nav_error(&g, &mut err, "Search failed: disk gone"), 1);
    assert_eq!(String::from_utf8(err).unwrap(), format!("\x1b[31m{}\x1b[0m Search failed: disk gone\n", g.err));
}

#[test]
fn the_message_follows_the_error_glyph_on_one_line_and_the_status_is_one() {
    for glyphs in [&UNICODE_GLYPHS, &ASCII_GLYPHS] {
        let mut err = Vec::new();
        assert_eq!(nav_error(glyphs, &mut err, "callers failed: disk gone"), 1);
        assert_eq!(String::from_utf8(err).unwrap(), format!("{} callers failed: disk gone\n", glyphs.err));
    }
}
