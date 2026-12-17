// codechi:test zut
//! A name flattened for comparison.

use super::flat_word::flat_word;

#[test]
fn letters_and_digits_lowercased_without_a_trailing_number() {
    assert_eq!(flat_word("executor1"), "executor");
    assert_eq!(flat_word("web_push_Request"), "webpushrequest");
    assert_eq!(flat_word("v2Api"), "v2api");
    assert_eq!(flat_word("123"), "");
}
