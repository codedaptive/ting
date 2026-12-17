// codechi:test zut
//! `normalize_path` resolves dots and keeps the ways out of the root.

use super::normalize_path::normalize_path;

#[test]
fn dots_and_empty_segments_collapse() {
    assert_eq!(normalize_path("a/./b//c"), "a/b/c");
    assert_eq!(normalize_path("a/b/../c"), "a/c");
    assert_eq!(normalize_path("./a"), "a");
    assert_eq!(normalize_path(""), "");
    assert_eq!(normalize_path("a/.."), "");
}

#[test]
fn leading_parent_segments_are_kept() {
    assert_eq!(normalize_path("../a"), "../a");
    assert_eq!(normalize_path("a/../../b"), "../b");
    assert_eq!(normalize_path("../../a"), "../../a");
    assert_eq!(normalize_path("a/../.."), "..");
}

#[test]
fn a_dotted_name_is_not_a_parent_segment() {
    assert_eq!(normalize_path("..generated/x"), "..generated/x");
}
