// codechi:test zut
use super::collapsed_text;

#[test]
fn whitespace_uses_js_semantics_and_the_cap_counts_utf16_units() {
    assert_eq!(
        collapsed_text("\u{feff}one\u{a0}\n\ttwo\u{feff}", 100),
        "one two"
    );
    assert_eq!(collapsed_text("é😀abc", 4), "é😀a");
}
