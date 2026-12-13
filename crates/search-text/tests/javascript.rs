//! Boundaries where Rust and JavaScript would give different search terms or lengths.
use search_text::{is_js_whitespace, js_length};

#[test]
fn whitespace_includes_bom_and_excludes_next_line() {
    for c in [
        ' ', '\t', '\n', '\u{00a0}', '\u{2028}', '\u{3000}', '\u{feff}',
    ] {
        assert!(is_js_whitespace(c));
    }
    for c in ['a', '\u{85}', '\u{200b}'] {
        assert!(!is_js_whitespace(c));
    }
}

#[test]
fn thresholds_count_utf16_units() {
    assert_eq!(js_length("aé😀"), 4);
}
