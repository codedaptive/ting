// codechi:test zit
use super::{ANSI_COLORS, PLAIN_COLORS};

#[test]
fn ansi_paint_wraps_text_in_code_and_reset() {
    assert_eq!(ANSI_COLORS.paint(ANSI_COLORS.green, "ok"), "\x1b[32mok\x1b[0m");
}

#[test]
fn plain_paint_preserves_text() {
    assert_eq!(PLAIN_COLORS.paint(PLAIN_COLORS.green, "ok"), "ok");
}

#[test]
fn paint_uses_the_supplied_code_and_receivers_reset() {
    let mut colors = PLAIN_COLORS;
    colors.reset = "</>";
    assert_eq!(colors.paint("<custom>", ""), "<custom></>");
}
