// codechi:test rit
use super::snapshot_lock;
use ::shared::test_repo::TempDir;

#[test]
fn a_missing_lock_is_none_and_a_recreated_one_is_another_file() {
    let tmp = TempDir::new("snapshot");
    let lock = tmp.join("server.pid");
    assert_eq!(snapshot_lock(&lock).unwrap(), None);
    std::fs::write(&lock, "{}").unwrap();
    let first = snapshot_lock(&lock).unwrap().unwrap();
    assert_eq!(first.raw, "{}");
    assert_eq!(snapshot_lock(&lock).unwrap().unwrap(), first);
    // Kept alive so the new file cannot be given the old inode.
    let kept = tmp.join("kept");
    std::fs::rename(&lock, &kept).unwrap();
    std::fs::write(&lock, "{}").unwrap();
    assert_ne!(snapshot_lock(&lock).unwrap().unwrap(), first);
}

#[test]
fn an_unreadable_lock_is_an_error() {
    let tmp = TempDir::new("snapshot-dir");
    std::fs::create_dir(tmp.join("server.pid")).unwrap();
    assert!(snapshot_lock(&tmp.join("server.pid")).is_err());
}
