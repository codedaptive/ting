// codechi:test zut
use super::object_entries::object_entries;

// 4fdda779 frameworks/react.ts:1917-1931.

#[test]
fn pairs_shorthand_methods_and_spreads() {
    let entries = object_entries(" a: 1, 'b': 2, c, d() { x }, async e() {}, ...rest, f: g ");
    let prop = |key: &str| entries.props.get(key).map(String::as_str);
    assert_eq!(prop("a"), Some("1"));
    assert_eq!(prop("b"), Some("2"));
    assert_eq!(prop("c"), Some("c"));
    assert_eq!(prop("d"), Some("function () { x }"));
    assert_eq!(prop("e"), Some("async function () {}"));
    assert_eq!(prop("f"), Some("g"));
    assert_eq!(entries.props.len(), 6);
    assert_eq!(entries.spreads, vec!["rest"]);
}

#[test]
fn later_property_replaces_the_earlier() {
    let entries = object_entries("a: 1, a: 2");
    assert_eq!(entries.props.get("a").map(String::as_str), Some("2"));
}

#[test]
fn computed_key_is_no_property() {
    let entries = object_entries("[k]: 1");
    assert!(entries.props.is_empty());
    assert!(entries.spreads.is_empty());
}
