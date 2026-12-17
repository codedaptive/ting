// codechi:test zut
use super::record_path;
use std::path::{Path, PathBuf};

#[test]
fn record_path_uses_first_sixteen_lowercase_sha256_digits() {
    assert_eq!(
        record_path(Path::new("/state"), "/x/r"),
        PathBuf::from("/state/projects/883b700e7bc1944d.json")
    );
}
