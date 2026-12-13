use resolve_base_text::{is_ascii_identifier, is_word_byte};

#[test]
fn identifiers_use_ascii_word_bytes() {
    for name in ["_", "_0", "Az9"] { assert!(is_ascii_identifier(name)); }
    for name in ["", "1", "x.y", "café", "$"] { assert!(!is_ascii_identifier(name)); }
    for byte in 0..=255 {
        assert_eq!(is_word_byte(byte), matches!(byte, b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b'_'));
    }
}
