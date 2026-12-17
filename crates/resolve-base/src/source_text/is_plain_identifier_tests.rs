// codechi:test zut
use super::is_plain_identifier::is_plain_identifier;

/// Fork `^[A-Za-z_$][\w$]*$`: a letter, `_` or `$` first, then word characters or `$`.
#[test]
fn plain_identifiers_pass() {
    for name in ["a", "foo", "_x", "$", "$scope", "Foo_1", "a$b"] {
        assert!(is_plain_identifier(name), "{name}");
    }
}

/// Fork `^[A-Za-z_$]`: no digit first, and no empty name.
#[test]
fn a_digit_first_or_nothing_fails() {
    assert!(!is_plain_identifier(""));
    assert!(!is_plain_identifier("1a"));
}

/// Fork `[\w$]*$`: no dot, operator, space or `::` anywhere.
#[test]
fn other_characters_fail() {
    for name in ["a.b", "a::b", "a b", "+", "a-b", "a?"] {
        assert!(!is_plain_identifier(name), "{name}");
    }
}

/// JavaScript's `\w` is ASCII-only, so a non-ASCII letter fails first or later.
#[test]
fn non_ascii_letters_fail() {
    assert!(!is_plain_identifier("\u{e9}t\u{e9}"));
    assert!(!is_plain_identifier("caf\u{e9}"));
}
