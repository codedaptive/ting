// codechi:test rit
use super::test_project::project;
use super::WriterLockInfo;
#[cfg(unix)]
use super::IndexIdentity;
#[cfg(unix)]
use crate::lockfile::process_start_time;

#[cfg(unix)]
#[test]
fn selected_db_stamps_the_canonical_root_the_given_identity_and_this_process() {
    let (tmp, root) = project("selected-stamp-id", "p");
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(&root, &alias).unwrap();
    let supplied = IndexIdentity {
        dir_id: "31:32".into(),
        db_id: "31:33".into(),
        db_links: 1,
    };
    let info = WriterLockInfo::stamped_with_identity(&alias, "rebuild", 77, Some(supplied));
    assert_eq!(info.pid, std::process::id());
    assert_eq!(info.mode, "rebuild");
    assert_eq!(info.started_at, 77);
    assert_eq!(info.ready, Some(false));
    assert_eq!(
        info.root.as_deref(),
        std::fs::canonicalize(&root).unwrap().to_str()
    );
    assert_eq!(info.dir_id.as_deref(), Some("31:32"));
    assert_eq!(info.db_id.as_deref(), Some("31:33"));
    assert_eq!(info.pid_start, process_start_time(std::process::id()));
}

#[test]
fn selected_db_without_an_identity_leaves_the_identity_fields_absent() {
    let (_tmp, root) = project("selected-stamp-none", "p");
    let info = WriterLockInfo::stamped_with_identity(&root, "builder", 1, None);
    assert_eq!(info.dir_id, None);
    assert_eq!(info.db_id, None);
    assert!(info.root.is_some());
}
