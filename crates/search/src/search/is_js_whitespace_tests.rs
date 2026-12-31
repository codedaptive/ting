// codechi:test zut
//! `is_js_whitespace`.

use crate::search::is_js_whitespace;

#[test]
fn matches_javascript_backslash_s() {
    for c in [
        ' ', '\t', '\n', '\u{0B}', '\u{0C}', '\r', '\u{A0}', '\u{1680}', '\u{2000}', '\u{200A}',
    ] {
        assert!(is_js_whitespace(c), "{:?}", c);
    }
    for c in [
        '\u{2028}', '\u{2029}', '\u{202F}', '\u{205F}', '\u{3000}', '\u{FEFF}',
    ] {
        assert!(is_js_whitespace(c), "{:?}", c);
    }
}

#[test]
fn differs_from_rust_where_javascript_differs() {
    // NEL is Unicode White_Space (Rust says yes) but not in JavaScript's `\s`; BOM is the other way round.
    assert!('\u{85}'.is_whitespace());
    assert!(!is_js_whitespace('\u{85}'));
    assert!(!'\u{FEFF}'.is_whitespace());
    assert!(is_js_whitespace('\u{FEFF}'));
    assert!(!is_js_whitespace('a'));
    assert!(!is_js_whitespace('_'));
}
