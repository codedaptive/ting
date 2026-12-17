// codechi:test zit
//! Every case here needs a symlink, so the module is Unix-only.
#![cfg(unix)]

use super::canonical_with_missing_tail;
use crate::test_repo::TempDir;

#[test]
fn a_missing_tail_is_kept_under_the_realpath_of_its_existing_ancestor() {
    let tmp = TempDir::new("cwmt-tail");
    std::fs::create_dir(tmp.join("real")).unwrap();
    std::os::unix::fs::symlink(tmp.join("real"), tmp.join("link")).unwrap();
    assert_eq!(
        canonical_with_missing_tail(&tmp.join("link/not/yet")),
        tmp.join("real/not/yet")
    );
}

#[test]
fn an_existing_path_is_its_realpath() {
    let tmp = TempDir::new("cwmt-exists");
    std::fs::create_dir(tmp.join("real")).unwrap();
    std::os::unix::fs::symlink(tmp.join("real"), tmp.join("link")).unwrap();
    assert_eq!(
        canonical_with_missing_tail(&tmp.join("link")),
        tmp.join("real")
    );
}
