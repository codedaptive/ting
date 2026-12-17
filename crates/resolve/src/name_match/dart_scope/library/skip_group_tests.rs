// codechi:test zut
//! Fork `dart-libraries.ts:153-168`: `skipGroup`.

use super::skip_group::skip_group;

#[test]
fn dart_skips_a_nested_group() {
    assert_eq!(skip_group("(a(b)c)d", 0, b'(', b')'), Some(7));
}

#[test]
fn dart_a_bracket_inside_a_string_does_not_count() {
    assert_eq!(skip_group("(')')x", 0, b'(', b')'), Some(5));
}

#[test]
fn dart_an_unclosed_group_is_none() {
    assert_eq!(skip_group("(a(b)", 0, b'(', b')'), None);
}
