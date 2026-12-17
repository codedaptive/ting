// codechi:test zut
use crate::freshness::is_inside_root;

#[test]
fn relative_paths_with_no_parent_segment_are_inside() {
    for path in ["a.rs", "src/a.rs", "./a", "a..b", "a\\b"] {
        assert!(is_inside_root(path), "{path:?}");
    }
}

#[test]
fn empty_absolute_parent_and_nul_paths_are_outside() {
    for path in ["", "/tmp/a", "..", "../a", "a/../b", "a\\..\\b", "a\0b"] {
        assert!(!is_inside_root(path), "{path:?}");
    }
}
