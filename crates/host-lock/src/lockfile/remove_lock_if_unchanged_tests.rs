// codechi:test rit
use super::{remove_lock_if_unchanged, snapshot_lock, LockRemoval};
use ::shared::test_repo::TempDir;

#[test]
fn removes_only_the_file_that_was_judged() {
    let tmp = TempDir::new("remove-unchanged");
    let lock = tmp.join("writer.pid");
    std::fs::write(&lock, "old").unwrap();
    let judged = snapshot_lock(&lock).unwrap().unwrap();

    // Other bytes now: someone else's lock.
    std::fs::write(&lock, "new").unwrap();
    assert_eq!(
        remove_lock_if_unchanged(&lock, &judged),
        LockRemoval::Changed
    );
    assert!(lock.exists());

    // The same bytes in a new file: a lock removed and re-created is a new lock.
    let kept = tmp.join("kept");
    std::fs::rename(&lock, &kept).unwrap();
    std::fs::write(&lock, "old").unwrap();
    assert_eq!(
        remove_lock_if_unchanged(&lock, &judged),
        LockRemoval::Changed
    );

    let judged = snapshot_lock(&lock).unwrap().unwrap();
    assert_eq!(
        remove_lock_if_unchanged(&lock, &judged),
        LockRemoval::Removed
    );
    assert!(!lock.exists());
    assert_eq!(remove_lock_if_unchanged(&lock, &judged), LockRemoval::Gone);
    // The guard is gone too.
    assert!(!tmp.join("writer.pid.takeover").exists());
}
