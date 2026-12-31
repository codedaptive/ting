// codechi:test rit
use super::failed::failed;
use cli_support::{ANSI_COLORS, UNICODE_GLYPHS};

#[test]
fn zut_failure_line_has_the_uncoloured_glyph_and_exits_1() {
    let glyphs = cli_support::Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(failed(&glyphs, &mut err, "boom"), 1);
    assert_eq!(String::from_utf8(err).unwrap(), "✗ Checkpoint failed: boom\n");
}
