// codechi:test zut
//! The fork's `(?!static\b)` (`name-matcher.ts:8065`, `8130`) on captured names.

use super::is_static_word::is_static_word;

#[test]
fn csharp_static_word_is_static_alone_or_before_a_dot() {
    assert!(is_static_word("static"));
    assert!(is_static_word("static.Tools"));
    assert!(!is_static_word("staticky"));
    assert!(!is_static_word("static_x"));
    assert!(!is_static_word("System.static"));
}
