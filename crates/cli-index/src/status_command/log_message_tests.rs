// codechi:test rit
use super::log_message::log_message;
use cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS};

#[test]
fn paints_only_the_glyph_then_writes_the_message_and_newline() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    let mut out = Vec::new();
    log_message(&mut out, &g, ANSI_COLORS.yellow, g.warn, "Not initialized").unwrap();
    let expected = format!("{}⚠{} Not initialized\n", ANSI_COLORS.yellow, ANSI_COLORS.reset);
    assert_eq!(String::from_utf8(out).unwrap(), expected);
}
