//! Named-folder acquisition keeps live alias holders and replaces independent copied records.

use host_lock::writer::{WriterAcquire, WriterLockInfo};
use shared::test_repo::TempDir;

use builder_folder::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};

#[test]
fn try_acquire_writer_lock_in_takes_the_lock_in_the_named_folder_only() {
    for lock_file in ["writer.pid", "rebuild.pid"] {
        let root = TempDir::new("acquire-in");
        let taken = try_acquire_writer_lock_in(&root, Some("cg-alt"), "test", lock_file).unwrap();
        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{lock_file}: {taken:?}");
        let path = std::fs::canonicalize(&root).unwrap().join("cg-alt").join(lock_file);
        assert!(path.is_file(), "{lock_file}: the lock is in the named folder");
        assert_eq!(
            read_writer_lock_in(&root, Some("cg-alt"), lock_file).map(|holder| holder.pid),
            Some(std::process::id())
        );
        assert!(
            !root.join(::store::location::DEFAULT_INDEX_DIR).exists(),
            "{lock_file}: the default folder is never touched"
        );
        release_writer_lock_in(&root, Some("cg-alt"), lock_file);
    }
}

#[cfg(unix)]
#[test]
fn try_acquire_writer_lock_in_keeps_a_named_folder_alias_holder_but_replaces_a_copy() {
    use store::location::database_path_in;

    let root_dir = TempDir::new("acquire-named-root");
    let alias_dir = TempDir::new("acquire-named-alias");
    let copy_dir = TempDir::new("acquire-named-copy");
    let root = std::fs::canonicalize(&root_dir).unwrap();
    let alias = std::fs::canonicalize(&alias_dir).unwrap();
    let copy = std::fs::canonicalize(&copy_dir).unwrap();
    std::fs::create_dir(root.join("cg-alt")).unwrap();
    let db = database_path_in(&root, Some("cg-alt"));
    std::fs::write(&db, "selected db").unwrap();
    std::os::unix::fs::symlink(root.join("cg-alt"), alias.join("cg-alt")).unwrap();
    std::fs::create_dir(copy.join("cg-alt")).unwrap();
    std::fs::copy(&db, database_path_in(&copy, Some("cg-alt"))).unwrap();
    let path = root.join("cg-alt/writer.pid");
    let pid = std::os::unix::process::parent_id();
    for (name, recorded_root, kept) in [("alias", &alias, true), ("independent copy", &copy, false)] {
        let holder = WriterLockInfo {
            pid,
            mode: "test".into(),
            started_at: 1,
            ready: None,
            root: Some(recorded_root.to_str().unwrap().into()),
            dir_id: Some("9:9".into()),
            db_id: Some("9:8".into()),
            pid_start: None,
        };
        std::fs::write(&path, serde_json::to_vec(&holder).unwrap()).unwrap();
        let before = std::fs::read(&path).unwrap();
        let got = try_acquire_writer_lock_in(&root, Some("cg-alt"), "test", "writer.pid").unwrap();
        let after = std::fs::read(&path).unwrap();
        if kept {
            assert!(
                matches!(got, WriterAcquire::Taken { existing: Some(ref info), .. } if info.pid == pid),
                "{name}: {got:?}"
            );
            assert_eq!(after, before, "{name}");
        } else {
            assert!(
                matches!(got, WriterAcquire::Acquired { ref info, .. } if info.pid == std::process::id()),
                "{name}: {got:?}"
            );
        }
        std::fs::remove_file(&path).unwrap();
    }
}

use builder_folder::mark_writer_ready_in;

#[test]
fn mark_writer_ready_in_marks_only_this_process_record() {
    let root = TempDir::new("ready-in");
    let folder = Some("cg-alt");
    let path = root.join("cg-alt/writer.pid");
    let WriterAcquire::Acquired { info, .. } = try_acquire_writer_lock_in(&root, folder, "test", "writer.pid").unwrap()
    else {
        panic!("fresh index was busy")
    };
    let check = |mut record: WriterLockInfo, expected| {
        std::fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
        mark_writer_ready_in(&root, folder).unwrap();
        record.ready = Some(expected);
        let after: WriterLockInfo = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(after, record);
    };
    check(info.clone(), true);
    check(WriterLockInfo { pid: 1, ..info.clone() }, false);
    // The OS must supply a start time before the writer can distinguish a reused PID.
    if info.pid_start.is_some() {
        check(WriterLockInfo { pid_start: Some("another start".into()), ..info }, false);
    }
}
