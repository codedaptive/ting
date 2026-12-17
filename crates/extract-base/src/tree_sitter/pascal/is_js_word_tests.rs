// codechi:test zut
use super::is_js_word;

// `/^\w+$/` without the `u` flag: ASCII letters, digits and `_` only, at least one.
#[test]
fn ascii_word_characters_only() {
    for (text, expected) in [("DoIt", true), ("_x1", true), ("", false), ("A.B", false), ("Größe", false), ("A B", false)] {
        assert_eq!(is_js_word(text), expected, "{text}");
    }
}
