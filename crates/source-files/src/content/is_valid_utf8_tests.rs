// codechi:test zut
use super::is_valid_utf8;

#[test]
fn accepts_utf8_text_with_or_without_a_bom() {
    assert!(is_valid_utf8(b""));
    assert!(is_valid_utf8("node_modules/\n*.log\n".as_bytes()));
    assert!(is_valid_utf8("\u{feff}dist/\nこんにちは\n".as_bytes()));
}

#[test]
fn rejects_invalid_sequences() {
    // The DLP-encrypted .gitignore of the fork's #682 test: a UTF-16 header, then ciphertext.
    assert!(!is_valid_utf8(&[0x5b, 0x99, 0xc3, 0x28, 0x5c, 0x5b, 0xff, 0xfd]));
    assert!(!is_valid_utf8(&[0xed, 0xa0, 0x80])); // a UTF-8-encoded surrogate
    assert!(!is_valid_utf8(&[0xe3, 0x81])); // truncated
}
