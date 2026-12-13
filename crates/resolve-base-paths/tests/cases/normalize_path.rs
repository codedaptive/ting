//! `normalize_path` resolves dots and keeps the ways out of the root.

use resolve_base_paths::normalize_path;

#[test]
fn normalization_preserves_only_unmatched_parent_components() {
    assert_eq!(normalize_path("a/./b//c"), "a/b/c");
    assert_eq!(normalize_path("a/b/../c"), "a/c");
    assert_eq!(normalize_path("./a"), "a");
    assert_eq!(normalize_path(""), "");
    assert_eq!(normalize_path("a/.."), "");
    assert_eq!(normalize_path("../a"), "../a");
    assert_eq!(normalize_path("a/../../b"), "../b");
    assert_eq!(normalize_path("../../a"), "../../a");
    assert_eq!(normalize_path("a/../.."), "..");
    assert_eq!(normalize_path("..generated/x"), "..generated/x");
}
