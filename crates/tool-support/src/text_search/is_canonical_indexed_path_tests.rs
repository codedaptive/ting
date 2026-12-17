// codechi:test zut
use super::is_canonical_indexed_path::is_canonical_indexed_path;

#[test]
fn accepts_only_canonical_relative_paths() {
    for path in ["a", "src/a.ts", "a\\b"] {
        assert!(is_canonical_indexed_path(path), "{path:?}");
    }
    for path in [
        "", "/a", "C:\\a", "a//b", "./a", "a/./b", "a/../b", "a/", "a\0b",
    ] {
        assert!(!is_canonical_indexed_path(path), "{path:?}");
    }
}
