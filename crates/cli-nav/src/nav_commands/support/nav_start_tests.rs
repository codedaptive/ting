// codechi:test zut
use super::nav_start;
use std::path::{Path, PathBuf};

#[test]
fn zut_the_start_is_the_path_against_the_working_directory_or_the_working_directory() {
    for (path, expected) in [
        (None, "/work/repo"),
        (Some(""), "/work/repo"),
        (Some("sub/../src"), "/work/repo/src"),
        (Some("/elsewhere/./x"), "/elsewhere/x"),
    ] {
        assert_eq!(nav_start(path, Path::new("/work/repo")), PathBuf::from(expected), "{path:?}");
    }
}
