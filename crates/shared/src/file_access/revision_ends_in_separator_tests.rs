// codechi:test zut
use std::path::Path;

#[test]
fn revision_ends_in_separator() {
    for (path, expected) in [("/repo/dir/", true), ("/repo/dir", false), ("", false), ("/", true)] {
        assert_eq!(super::revision_ends_in_separator::revision_ends_in_separator(Path::new(path)), expected, "{path:?}");
    }
}
