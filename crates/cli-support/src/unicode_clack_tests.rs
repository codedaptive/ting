// codechi:test zit
// clack 1.3.0 output, piped
use super::{ClackSymbols, UNICODE_CLACK, UNICODE_GLYPHS};

#[test]
fn clack_unicode_symbols_match_capture() {
    assert_eq!(UNICODE_CLACK, ClackSymbols {
        bar_start: "┌", bar: "│", bar_end: "└", step_submit: "◇",
        info: "●", success: "◆", warn: "▲", error: "■", bar_h: "─",
        corner_top_right: "╮", connect_left: "├", corner_bottom_right: "╯",
    });
}

#[test]
fn clack_unicode_glyphs_carry_unicode_symbols() {
    assert_eq!(UNICODE_GLYPHS.clack, UNICODE_CLACK);
}
