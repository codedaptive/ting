// codechi:test zut
use crate::orphans::contains_word;

#[test]
fn whole_word_respects_unicode_identifier_boundaries() {
    for (text, name, expected) in [
        ("a foo b", "foo", true),
        ("foobar", "foo", false),
        ("éfoo", "foo", false),
        ("foo中", "foo", false),
        ("$foo", "foo", false),
        ("foo_", "foo", false),
        ("foo1", "foo", false),
        ("", "", false),
    ] {
        assert_eq!(contains_word(text, name), expected, "{text:?} {name:?}");
    }
}

#[test]
fn punctuation_names_are_literal_and_still_require_boundaries() {
    for (text, name, expected) in [
        ("a x-y b", "x-y", true),
        ("ax-yb", "x-y", false),
        ("a operator- b", "operator-", true),
        ("a - b", "-", true),
        ("a-b", "-", false),
        ("a == b", "==", true),
        ("a==b", "==", false),
        ("a $foo b", "$foo", true),
        ("a .$ b", ".$", true),
    ] {
        assert_eq!(contains_word(text, name), expected, "{text:?} {name:?}");
    }
}
