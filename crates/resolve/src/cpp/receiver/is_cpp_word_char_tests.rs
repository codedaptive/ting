// codechi:test zut
//! `is_cpp_word_char`: ASCII letters, digits and `_` continue an identifier; nothing else does.

use super::is_cpp_word_char::is_cpp_word_char;

#[test]
fn zut_is_cpp_word_char() {
    let mut failures = Vec::new();
    for (c, want) in [('a', true), ('Z', true), ('7', true), ('_', true), ('$', false), (':', false), (' ', false), ('é', false)] {
        if is_cpp_word_char(c) != want {
            failures.push(format!("{c:?}: want {want}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
