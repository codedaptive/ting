// codechi:test zut
//! Port of import-type-modifier.test.ts's specifier cases: aliases, string names and the `type` modifier.

use super::parse_specifier::parse_specifier;

fn parsed(raw: &str) -> Option<(String, String)> {
    parse_specifier(raw).map(|s| (s.imported, s.local))
}

fn pair(imported: &str, local: &str) -> Option<(String, String)> {
    Some((imported.into(), local.into()))
}

#[test]
fn plain_and_aliased_names() {
    assert_eq!(parsed("foo"), pair("foo", "foo"));
    assert_eq!(parsed("  foo as bar \n"), pair("foo", "bar"));
    assert_eq!(parsed("default as Foo"), pair("default", "Foo"));
    assert_eq!(parsed("$a_1 as _b"), pair("$a_1", "_b"));
}

#[test]
fn the_type_and_typeof_modifiers_are_dropped() {
    assert_eq!(parsed("type foo"), pair("foo", "foo"));
    assert_eq!(parsed("type foo as bar"), pair("foo", "bar"));
    assert_eq!(parsed("typeof foo as bar"), pair("foo", "bar"));
}

#[test]
fn type_alone_or_type_as_t_is_a_specifier_named_type() {
    assert_eq!(parsed("type"), pair("type", "type"));
    assert_eq!(parsed("type as t"), pair("type", "t"));
    assert_eq!(parsed("type as type"), pair("type", "type"));
}

#[test]
fn string_names_are_unquoted() {
    assert_eq!(parsed(r#""my-fn" as run"#), pair("my-fn", "run"));
    assert_eq!(parsed("'a b'"), pair("a b", "a b"));
}

#[test]
fn anything_else_is_none() {
    assert_eq!(parsed(""), None);
    assert_eq!(parsed("a b"), None);
    assert_eq!(parsed("a as"), None);
    assert_eq!(parsed("1a"), None);
}
