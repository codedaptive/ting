// codechi:test zut
//! `is_within_dir`: a directory is within itself, its ancestors and the root, never a sibling sharing a prefix.

use super::is_within_dir::is_within_dir;

#[test]
fn zut_within_itself_its_ancestors_and_the_root() {
    // import-resolver.ts:673-676
    assert!(is_within_dir("a/b", "a/b"));
    assert!(is_within_dir("a/b/c", "a"));
    assert!(is_within_dir("a/b", ""));
    assert!(is_within_dir("", ""));
}

#[test]
fn zut_not_within_a_prefix_sibling_a_child_or_another_tree() {
    // import-resolver.ts:673-676
    assert!(!is_within_dir("ab", "a"));
    assert!(!is_within_dir("a", "a/b"));
    assert!(!is_within_dir("b/a", "a"));
    assert!(!is_within_dir("", "a"));
}
