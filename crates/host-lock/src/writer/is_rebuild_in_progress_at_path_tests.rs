// codechi:test rit
use super::test_lock_records::{identity, put, record};
use ::store::location::DEFAULT_INDEX_DIR;
// Only the unix symlink-alias test reads the module's alias helpers.
#[cfg(unix)]
use super::test_lock_records;
use super::test_project::project;
use super::{is_rebuild_in_progress_at_path, WriterLockInfo};
use ::shared::test_pids::dead_pid;

#[test]
fn only_another_live_holder_at_the_given_path_is_a_rebuild() {
    let (_tmp, root) = project("rebuild-at-path", "p");
    let pid_path = root.join("named/rebuild.pid");
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(1)
    };
    let cases = [
        ("another live pid", Some(record(1)), true),
        ("own pid", Some(record(std::process::id())), false),
        ("dead pid", Some(record(dead_pid())), false),
        ("copied", Some(copied), false),
        (
            "reused pid",
            Some(WriterLockInfo {
                pid_start: Some("another start".into()),
                ..record(1)
            }),
            false,
        ),
        ("missing", None, false),
    ];
    for (case, on_disk, expected) in cases {
        let _ = std::fs::remove_file(&pid_path);
        if let Some(info) = &on_disk {
            put(&pid_path, info);
        }
        let got = is_rebuild_in_progress_at_path(&root, &pid_path, None, || identity("11:12", "11:13"));
        assert_eq!(got, expected, "{case}");
    }
    assert!(!root.join(DEFAULT_INDEX_DIR).join("rebuild.pid").exists());
}

#[cfg(unix)]
#[test]
fn another_live_pid_s_named_folder_alias_record_is_a_rebuild() {
    let (tmp, root) = project("rebuild-at-path-named", "p");
    let alias = tmp.join("alias");
    let db = test_lock_records::named_folder_alias(&root, &alias);
    let pid_path = root.join("sel/rebuild.pid");
    put(&pid_path, &test_lock_records::alias_holder(&alias, 1));
    assert!(is_rebuild_in_progress_at_path(&root, &pid_path, Some("sel"), || {
        super::read_index_identity_at_database(&db)
    }));
}
