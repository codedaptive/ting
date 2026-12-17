// codechi:test zut
//! Tests for the `ParseEncoding` derives: a copy equals its original, and the two encodings differ.

use crate::tree_sitter::ParseEncoding;

#[test]
fn a_copied_encoding_equals_the_original_which_stays_usable() {
    let original = ParseEncoding::Utf16;
    let copy = original;
    assert_eq!(copy, original);
    assert_eq!(original, ParseEncoding::Utf16);
}

#[test]
fn utf8_and_utf16_are_not_equal() {
    assert_ne!(ParseEncoding::Utf8, ParseEncoding::Utf16);
    assert_ne!(ParseEncoding::Utf16, ParseEncoding::Utf8);
}
