// codechi:test rit
//! Named-folder acquisition keeps live alias holders and replaces independent copied records.

use host_lock::writer::WriterAcquire;
use repo_state::git::temp_dir;

use super::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};

#[test]
fn try_acquire_writer_lock_in_takes_the_lock_in_the_named_folder_only() {
    for lock_file in ["writer.pid", "rebuild.pid"] {
        let root = temp_dir("acquire-in");
        let taken = try_acquire_writer_lock_in(&root, Some("cg-alt"), "test", lock_file).unwrap();
        assert!(
            matches!(taken, WriterAcquire::Acquired { .. }),
            "{lock_file}: {taken:?}"
        );
        let path = std::fs::canonicalize(&root)
            .unwrap()
            .join("cg-alt")
            .join(lock_file);
        assert!(
            path.is_file(),
            "{lock_file}: the lock is in the named folder"
        );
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

#[test]
fn try_acquire_writer_lock_in_refuses_a_gone_root_and_creates_nothing() {
    for (folder, mode) in [(None, "builder"), (Some("cg-alt"), "register"), (None, "init")] {
        let root = temp_dir("acquire-gone").join("removed");
        let error = try_acquire_writer_lock_in(&root, folder, mode, "writer.pid").unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{folder:?} {mode}");
        assert_eq!(error.to_string(), format!("{} does not exist", root.display()), "{folder:?} {mode}");
        assert!(!root.exists(), "{folder:?} {mode}: the gone root stays gone");
    }
}

#[test]
fn try_acquire_writer_lock_in_creates_only_a_missing_gitignore() {
    for (case, existing, expected) in [
        ("fresh", None, store::location::GITIGNORE_CONTENT),
        ("existing", Some("custom\n"), "custom\n"),
    ] {
        let root = temp_dir("acquire-gitignore");
        let folder = std::fs::canonicalize(&root).unwrap().join("cg-alt");
        let path = folder.join(".gitignore");
        if let Some(bytes) = existing {
            std::fs::create_dir(&folder).unwrap();
            std::fs::write(&path, bytes).unwrap();
        }
        let taken = try_acquire_writer_lock_in(&root, Some("cg-alt"), "test", "writer.pid").unwrap();
        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{case}: {taken:?}");
        assert_eq!(std::fs::read(path).unwrap(), expected.as_bytes(), "{case}");
        release_writer_lock_in(&root, Some("cg-alt"), "writer.pid");
    }
}

#[cfg(unix)]
#[test]
fn try_acquire_writer_lock_in_keeps_a_named_folder_alias_holder_but_replaces_a_copy() {
    use host_lock::writer::WriterLockInfo;
    use store::location::database_path_in;

    let root_dir = temp_dir("acquire-named-root");
    let alias_dir = temp_dir("acquire-named-alias");
    let copy_dir = temp_dir("acquire-named-copy");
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
    for (name, recorded_root, kept) in [("alias", &alias, true), ("independent copy", &copy, false)]
    {
        let holder = WriterLockInfo {
            pid,
            mode: "test".into(),
            started_at: 1,
            state_dir: None,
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
