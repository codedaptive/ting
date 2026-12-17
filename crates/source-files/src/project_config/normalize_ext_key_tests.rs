// codechi:test zut
use super::normalize_ext_key::normalize_ext_key;

#[test]
fn normalizes_the_whole_unicode_string_and_only_adds_a_missing_dot() {
    assert_eq!(normalize_ext_key("  FOO  ").as_deref(), Some(".foo"));
    assert_eq!(normalize_ext_key("\u{feff}.ÀİΣ ").as_deref(), Some(".ài\u{307}ς"));
    assert_eq!(normalize_ext_key("\u{85}FOO").as_deref(), Some(".\u{85}foo"));
}

#[test]
fn rejects_empty_multi_part_and_path_keys() {
    for key in ["", " ", ".", "..", ".d.ts", "foo.bar", "a/b", "a\\b"] {
        assert_eq!(normalize_ext_key(key), None, "{key}");
    }
}
