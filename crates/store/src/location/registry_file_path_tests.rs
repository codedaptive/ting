// codechi:test zut
use std::path::Path;

#[test]
fn registry_file_path() {
    for (state, expected) in [
        ("state", "state/ccting-graphs.db"),
        ("a/b", "a/b/ccting-graphs.db"),
    ] {
        assert_eq!(super::registry_file_path(Path::new(state)), Path::new(expected));
    }
}
