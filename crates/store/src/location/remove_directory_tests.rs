// codechi:test zit
//! Removal operates only on fresh fixtures and never follows the data-directory symlink.

use super::{index_dir, remove_directory};
use crate::test_dir::TestDir;

#[test]
fn removes_nested_contents_and_is_idempotent_when_missing() {
    let root = TestDir::new("remove-directory");
    let path = index_dir(root.path());
    remove_directory(root.path()).unwrap();
    std::fs::create_dir_all(path.join("nested")).unwrap();
    std::fs::write(path.join("nested/item"), b"fixture").unwrap();
    remove_directory(root.path()).unwrap();
    assert!(!path.exists());
    remove_directory(root.path()).unwrap();
}

#[test]
fn removes_a_single_file_instead_of_requiring_a_directory() {
    let root = TestDir::new("remove-directory-file");
    let path = index_dir(root.path());
    std::fs::write(&path, b"fixture").unwrap();
    remove_directory(root.path()).unwrap();
    assert!(!path.exists());
}

#[cfg(unix)]
#[test]
fn removes_only_the_symlink_and_also_unlinks_a_dangling_symlink() {
    let root = TestDir::new("remove-directory-link");
    let target = TestDir::new("remove-directory-target");
    let path = index_dir(root.path());
    std::fs::write(target.join("keep"), b"untouched").unwrap();
    std::os::unix::fs::symlink(target.path(), &path).unwrap();
    remove_directory(root.path()).unwrap();
    assert!(std::fs::symlink_metadata(&path).is_err());
    assert_eq!(std::fs::read(target.join("keep")).unwrap(), b"untouched");
    std::os::unix::fs::symlink(root.join("absent"), &path).unwrap();
    remove_directory(root.path()).unwrap();
    assert!(std::fs::symlink_metadata(path).is_err());
}
