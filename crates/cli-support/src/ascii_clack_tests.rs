// codechi:test zit
// clack 1.3.0 output, piped
use super::{ClackSymbols, ASCII_CLACK, ASCII_GLYPHS};

#[test]
fn clack_ascii_symbols_match_capture() {
    assert_eq!(ASCII_CLACK, ClackSymbols {
        bar_start: "T", bar: "|", bar_end: "—", step_submit: "o",
        info: "•", success: "*", warn: "!", error: "x", bar_h: "-",
        corner_top_right: "+", connect_left: "+", corner_bottom_right: "+",
    });
}

#[test]
fn clack_ascii_glyphs_carry_ascii_symbols() {
    assert_eq!(ASCII_GLYPHS.clack, ASCII_CLACK);
}
