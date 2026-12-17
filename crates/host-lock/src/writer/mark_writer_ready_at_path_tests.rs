// codechi:test rit
use super::test_lock_records::{identity, put, record};
use ::store::location::DEFAULT_INDEX_DIR;
// Only the unix symlink-alias test reads the module's alias helpers.
#[cfg(unix)]
use super::test_lock_records;
use super::test_project::project;
use super::{mark_writer_ready_at_path, WriterLockInfo};

#[test]
fn marks_only_this_process_s_unready_record_at_the_given_path() {
    let (_tmp, root) = project("ready-at-path", "p");
    let pid_path = root.join("named/writer.pid");
    let own = WriterLockInfo {
        mode: "seed".into(),
        root: Some("/elsewhere".into()),
        ..record(std::process::id())
    };
    put(&pid_path, &own);
    mark_writer_ready_at_path(&root, &pid_path, None, || identity("11:12", "11:13")).unwrap();
    let on_disk: WriterLockInfo =
        serde_json::from_str(&std::fs::read_to_string(&pid_path).unwrap()).unwrap();
    assert_eq!(
        on_disk,
        WriterLockInfo {
            ready: Some(true),
            ..own
        }
    );

    let ready = WriterLockInfo {
        ready: Some(true),
        ..record(std::process::id())
    };
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(std::process::id())
    };
    let reused = WriterLockInfo {
        pid_start: Some("another start".into()),
        ..record(std::process::id())
    };
    for (case, unchanged) in [
        ("another pid", record(1)),
        ("already ready", ready),
        ("copied", copied),
        ("reused pid", reused),
    ] {
        put(&pid_path, &unchanged);
        let before = std::fs::read(&pid_path).unwrap();
        mark_writer_ready_at_path(&root, &pid_path, None, || identity("11:12", "11:13")).unwrap();
        assert_eq!(std::fs::read(&pid_path).unwrap(), before, "{case}");
    }
    assert!(!root.join(DEFAULT_INDEX_DIR).join("writer.pid").exists());
}

#[cfg(unix)]
#[test]
fn marks_its_own_named_folder_alias_record_with_stale_stamps() {
    let (tmp, root) = project("ready-at-path-named", "p");
    let alias = tmp.join("alias");
    let db = test_lock_records::named_folder_alias(&root, &alias);
    let own = test_lock_records::alias_holder(&alias, std::process::id());
    let pid_path = root.join("sel/writer.pid");
    put(&pid_path, &own);
    mark_writer_ready_at_path(&root, &pid_path, Some("sel"), || {
        super::read_index_identity_at_database(&db)
    })
    .unwrap();
    let on_disk: WriterLockInfo =
        serde_json::from_str(&std::fs::read_to_string(&pid_path).unwrap()).unwrap();
    assert_eq!(on_disk.ready, Some(true));
}
