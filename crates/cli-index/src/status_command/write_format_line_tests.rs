use super::write_format_line::write_format_line;
use cli_support::{Glyphs, ANSI_COLORS, ASCII_GLYPHS, PLAIN_COLORS};

#[test]
fn zut_write_format_line() {
    for (colors, recorded, expected) in [
        (PLAIN_COLORS, Some(15), "Format:  15\n"),
        (PLAIN_COLORS, Some(12), "Format:  12 (this binary 15)\n"),
        (PLAIN_COLORS, None, "Format:  unknown\n"),
        (ANSI_COLORS, Some(15), "\x1b[36mFormat:\x1b[0m  15\n"),
    ] {
        let mut out = Vec::new();
        write_format_line(recorded, &Glyphs { colors, ..ASCII_GLYPHS }, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{recorded:?}");
    }
}
