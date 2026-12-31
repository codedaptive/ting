// codechi:test rit
use super::test_project::project;
use super::{is_foreign_lock_record, WriterLockInfo};

fn record(root: &str, dir: &str, db: &str) -> WriterLockInfo {
    WriterLockInfo {
        pid: std::process::id(),
        mode: "builder".into(),
        started_at: 1,
        state_dir: None,
        ready: None,
        root: Some(root.into()),
        dir_id: Some(dir.into()),
        db_id: Some(db.into()),
        pid_start: None,
    }
}

#[test]
fn a_record_copied_from_another_project_is_foreign() {
    let (tmp, root) = project("foreign", "copy");
    assert!(is_foreign_lock_record(
        &record("/elsewhere", "9:9", "9:8"),
        &root
    ));
    // This project's own root, a record without identities, or one naming this index: never copied in.
    let real = std::fs::canonicalize(&root).unwrap();
    assert!(!is_foreign_lock_record(
        &record(real.to_str().unwrap(), "9:9", "9:8"),
        &root
    ));
    let mut bare = record("/elsewhere", "", "");
    bare.dir_id = None;
    assert!(!is_foreign_lock_record(&bare, &root));
    let ours = WriterLockInfo::stamped(&root, "builder", 1);
    let moved = WriterLockInfo {
        root: Some("/elsewhere".into()),
        ..ours
    };
    assert!(!is_foreign_lock_record(&moved, &root));
    // A database with a second name is shared: pid liveness decides.
    std::fs::hard_link(::store::location::database_path_in(&root, None), tmp.join("shared")).unwrap();
    assert!(!is_foreign_lock_record(
        &record("/elsewhere", "9:9", "9:8"),
        &root
    ));
}

#[test]
fn a_live_pid_that_started_at_another_time_is_foreign_anywhere() {
    let (_tmp, root) = project("reused", "p");
    let mut reused = WriterLockInfo::stamped(&root, "builder", 1);
    reused.pid_start = Some("another start".into());
    assert!(is_foreign_lock_record(&reused, &root));
    // No recorded start time: no evidence.
    reused.pid_start = None;
    assert!(!is_foreign_lock_record(&reused, &root));
}
