// codechi:test rit
use super::file_identity::file_identity;
use ::shared::test_support::TempDir;

#[test]
fn a_missing_file_or_a_folder_has_none() {
    let dir = TempDir::new("file-identity-none");
    assert_eq!(file_identity(&dir.join("missing")), None);
    assert_eq!(file_identity(&dir.path), None);
}

#[cfg(unix)]
#[test]
fn a_new_file_at_the_same_path_is_another_identity() {
    let dir = TempDir::new("file-identity");
    let path = dir.join("f");
    std::fs::write(&path, b"one").unwrap();
    let first = file_identity(&path).unwrap();
    let held = std::fs::File::open(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, b"two").unwrap();
    assert_ne!(file_identity(&path), Some(first));
    drop(held);
}
