// codechi:test zut
use super::is_js_space_char;

#[test]
fn zut_javascript_whitespace() {
    for c in [' ', '\t', '\n', '\u{b}', '\u{c}', '\r', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2028}', '\u{3000}', '\u{feff}'] {
        assert!(is_js_space_char(c), "{c:?}");
    }
    for c in ['A', '-', '\u{85}', '\u{200b}', '😀'] {
        assert!(!is_js_space_char(c), "{c:?}");
    }
}
