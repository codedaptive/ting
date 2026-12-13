use host_lock_index::IndexIdentity;
use host_lock_rebuild::{is_rebuild_in_progress_at_path, REBUILD_LOCK_FILE};
use shared::{test_pids::dead_pid, test_support::TempDir};
use std::fs;
use store::location::DEFAULT_INDEX_DIR;

#[test]
fn only_another_live_holder_at_the_given_path_is_a_rebuild() {
    let tmp = TempDir::new("rebuild-at-path");
    let root = &tmp.path;
    fs::create_dir(tmp.join("named")).unwrap();
    let pid_path = tmp.join("named").join(REBUILD_LOCK_FILE);
    let identity = || {
        Some(IndexIdentity {
            dir_id: "11:12".into(),
            db_id: "11:13".into(),
            db_links: 1,
        })
    };
    let copied = r#","root":"/elsewhere","dirId":"9:9","dbId":"9:8""#;
    let reused = r#","pidStart":"another start""#;
    // Without a readable start time a stale stamp cannot disprove the live PID.
    let start_unknown = ccsrv_lock::lockfile::process_start_time(1).is_none();
    for (case, pid, stamp, expected) in [
        ("another live pid", 1, "", true),
        ("own pid", std::process::id(), "", false),
        ("dead pid", dead_pid(), "", false),
        ("copied", 1, copied, false),
        ("reused pid", 1, reused, start_unknown),
    ] {
        let record = format!(r#"{{"pid":{pid},"mode":"builder","startedAt":1{stamp}}}"#);
        fs::write(&pid_path, record).unwrap();
        assert_eq!(
            is_rebuild_in_progress_at_path(root, &pid_path, None, identity),
            expected,
            "{case}"
        );
    }
    fs::remove_file(&pid_path).unwrap();
    assert!(!is_rebuild_in_progress_at_path(root, &pid_path, None, identity));
    assert!(!root.join(DEFAULT_INDEX_DIR).join(REBUILD_LOCK_FILE).exists());
}

#[cfg(unix)]
#[test]
fn named_folder_keeps_a_live_alias_fence_holder() {
    use host_lock_index::read_index_identity_at_database;
    use host_lock_rebuild::with_rebuild_locks_at_database;
    use host_lock_writer::WRITER_LOCK_FILE;

    let tmp = TempDir::new("selected-rebuild-named");
    let root = tmp.join("repo");
    let alias = tmp.join("alias");
    let db = store::location::database_path_in(&root, Some("sel"));
    fs::create_dir_all(root.join("sel")).unwrap();
    fs::write(&db, "selected db").unwrap();
    fs::create_dir(&alias).unwrap();
    std::os::unix::fs::symlink(root.join("sel"), alias.join("sel")).unwrap();
    let fence = root.join("sel").join(REBUILD_LOCK_FILE);
    let before = format!(
        r#"{{"pid":1,"mode":"builder","startedAt":1,"root":{:?},"dirId":"9:9","dbId":"9:8"}}"#,
        fs::canonicalize(&alias).unwrap()
    );
    fs::write(&fence, &before).unwrap();
    let err = with_rebuild_locks_at_database(
        &root,
        &db,
        Some("sel"),
        || read_index_identity_at_database(&db),
        |_| panic!("must not release"),
        || -> Result<(), String> { panic!("must not rebuild") },
    )
    .unwrap_err();
    assert_eq!(err, "Another index rebuild is already in progress.");
    assert_eq!(fs::read_to_string(&fence).unwrap(), before);
    assert!(!root.join("sel").join(WRITER_LOCK_FILE).exists());
}
