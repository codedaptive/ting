// codechi:test zut
//! The first `<…>`'s arguments.

use super::angle_arguments::angle_arguments;

#[test]
fn top_level_arguments_with_nested_lists_kept_whole() {
    assert_eq!(angle_arguments("Base<A, Map<K, V>> {"), ["A", "Map<K, V>"]);
    assert_eq!(angle_arguments("X<T>"), ["T"]);
    assert_eq!(angle_arguments("Y<>"), [""]);
}

#[test]
fn no_list_or_an_unclosed_one() {
    assert!(angle_arguments("Plain").is_empty());
    assert_eq!(angle_arguments("Z<A, B"), ["A", "B"]);
}
