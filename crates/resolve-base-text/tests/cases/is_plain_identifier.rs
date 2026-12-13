use resolve_base_text::is_plain_identifier;

/// Fork `^[A-Za-z_$][\w$]*$`: a letter, `_` or `$` first, then word characters or `$`.
#[test]
fn only_ascii_identifiers_with_a_valid_start_pass() {
    for name in ["a", "foo", "_x", "$", "$scope", "Foo_1", "a$b"] {
        assert!(is_plain_identifier(name), "{name}");
    }
    assert!(!is_plain_identifier(""));
    assert!(!is_plain_identifier("1a"));
    for name in ["a.b", "a::b", "a b", "+", "a-b", "a?"] {
        assert!(!is_plain_identifier(name), "{name}");
    }
    assert!(!is_plain_identifier("\u{e9}t\u{e9}"));
    assert!(!is_plain_identifier("caf\u{e9}"));
}
