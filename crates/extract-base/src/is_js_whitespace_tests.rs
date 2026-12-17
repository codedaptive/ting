// codechi:test zut
//! JavaScript whitespace boundaries shared by the language hooks.

use super::is_js_whitespace;

#[test]
fn includes_javascript_whitespace_and_line_terminators() {
    for c in [
        '\t', '\u{000b}', '\u{000c}', ' ', '\n', '\r', '\u{00a0}', '\u{feff}', '\u{2028}', '\u{2029}',
        '\u{1680}', '\u{2000}', '\u{200a}', '\u{202f}', '\u{205f}', '\u{3000}',
    ] {
        assert!(is_js_whitespace(c), "{c:?}");
    }
}

#[test]
fn excludes_next_line_and_non_whitespace_edges() {
    for c in ['\u{0085}', '\u{180e}', '\u{200b}', '\u{2027}', '\u{202a}', '\u{2060}', 'x', '\0'] {
        assert!(!is_js_whitespace(c), "{c:?}");
    }
}
