#![cfg(unix)]
use host_lock_rebuild::{control::ReleaseOutcome, with_rebuild_locks_at_database, REBUILD_LOCK_FILE};
use host_lock_writer::WRITER_LOCK_FILE;
use shared::test_support::TempDir;
use std::path::{Path, PathBuf};

/// The selected index `<root>/data/index.db`; its folder `<root>/data` holds both lock files.
fn selected(root: &Path) -> PathBuf {
    let db = root.join("data/index.db");
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, "db").unwrap();
    db
}

#[test]
fn selected_db_keeps_its_exact_paths_when_the_root_is_retargeted() {
    let tmp = TempDir::new("retarget");
    let a_root = tmp.join("a");
    let b_root = tmp.join("b");
    let link = tmp.join("linked");
    std::os::unix::fs::symlink(&a_root, &link).unwrap();
    selected(&a_root);
    let db = link.join("data/index.db");
    let b_dir = b_root.join("data");
    std::fs::create_dir_all(&b_dir).unwrap();
    let b_raw = format!(
        "{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n",
        std::process::id()
    );
    std::fs::write(b_dir.join(REBUILD_LOCK_FILE), &b_raw).unwrap();
    std::fs::write(b_dir.join(WRITER_LOCK_FILE), &b_raw).unwrap();
    let result = with_rebuild_locks_at_database(
        &link,
        &db,
        None,
        || None,
        |_| ReleaseOutcome::Released,
        || {
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(&b_root, &link).unwrap();
            Ok(())
        },
    );
    assert_eq!(result, Ok(()));
    assert!(!a_root.join("data").join(REBUILD_LOCK_FILE).exists());
    assert!(!a_root.join("data").join(WRITER_LOCK_FILE).exists());
    assert_eq!(std::fs::read_to_string(b_dir.join(REBUILD_LOCK_FILE)).unwrap(), b_raw);
    assert_eq!(std::fs::read_to_string(b_dir.join(WRITER_LOCK_FILE)).unwrap(), b_raw);
}
