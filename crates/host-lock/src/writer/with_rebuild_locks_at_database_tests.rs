// codechi:test rit
use super::test_project::project;
use super::{with_rebuild_locks_at_database, IndexIdentity, WriterLockInfo};
use ::store::location::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use crate::control::ReleaseOutcome;
use ::shared::PROGRAM_NAME;
use std::cell::Cell;
use std::path::{Path, PathBuf};

fn fixed() -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: "21:22".into(),
        db_id: "21:23".into(),
        db_links: 1,
    })
}

/// The selected index `<root>/data/index.db`; its folder `<root>/data` holds both lock files.
fn selected(root: &Path) -> PathBuf {
    let db = root.join("data/index.db");
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, "db").unwrap();
    db
}

fn record(path: &Path) -> Option<WriterLockInfo> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

#[test]
fn selected_db_fences_then_holds_the_writer_in_its_folder_and_cleans_both() {
    let (_tmp, root) = project("selected-rebuild-order", "repo");
    let db = selected(&root);
    let fence = root.join("data").join(REBUILD_LOCK_FILE);
    let writer = root.join("data").join(WRITER_LOCK_FILE);
    let real = std::fs::canonicalize(&root).unwrap();
    let released = Cell::new(false);
    let result = with_rebuild_locks_at_database(
        &root,
        &db,
        None,
        fixed,
        |path| {
            assert_eq!(path, real);
            assert!(!writer.exists());
            let held = record(&fence).unwrap();
            assert_eq!(held.root.as_deref(), real.to_str());
            assert_eq!(held.dir_id.as_deref(), Some("21:22"));
            released.set(true);
            ReleaseOutcome::Released
        },
        || {
            assert!(released.get());
            assert_eq!(record(&writer).unwrap().mode, "rebuild");
            assert!(fence.exists());
            Ok(42)
        },
    )
    .unwrap();
    assert_eq!(result, 42);
    assert!(!fence.exists());
    assert!(!writer.exists());
}

#[test]
fn selected_db_failed_release_refuses_before_writer_or_work_and_releases_the_fence() {
    let (_tmp, root) = project("selected-rebuild-failed", "repo");
    let db = selected(&root);
    let result = with_rebuild_locks_at_database(
        &root,
        &db,
        None,
        || None,
        |_| ReleaseOutcome::Failed,
        || -> Result<(), String> { panic!("must not rebuild"); },
    )
    .unwrap_err();
    assert!(result.contains("did not confirm that it released"));
    assert!(result.contains(&format!("`{PROGRAM_NAME} index`")));
    assert!(!root.join("data").join(REBUILD_LOCK_FILE).exists());
    assert!(!root.join("data").join(WRITER_LOCK_FILE).exists());
}

#[test]
fn selected_db_refuses_a_live_fence_or_writer_in_its_folder_without_deleting_it() {
    let (_tmp, root) = project("selected-rebuild-held", "repo");
    let db = selected(&root);
    let live = "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n";
    let fence = root.join("data").join(REBUILD_LOCK_FILE);
    let writer = root.join("data").join(WRITER_LOCK_FILE);
    let released = Cell::new(false);
    let release = |_: &Path| {
        released.set(true);
        ReleaseOutcome::NoServer
    };
    std::fs::write(&fence, live).unwrap();
    let err = with_rebuild_locks_at_database(
        &root,
        &db,
        None,
        || None,
        release,
        || -> Result<(), String> { panic!("must not rebuild"); },
    )
    .unwrap_err();
    assert_eq!(err, "Another index rebuild is already in progress.");
    assert!(!released.get());
    assert_eq!(std::fs::read_to_string(&fence).unwrap(), live);
    std::fs::remove_file(&fence).unwrap();
    std::fs::write(&writer, live).unwrap();
    let err = with_rebuild_locks_at_database(
        &root,
        &db,
        None,
        || None,
        release,
        || -> Result<(), String> { panic!("must not rebuild"); },
    )
    .unwrap_err();
    assert!(err.contains("writer lock held by PID 1"));
    assert!(released.get());
    assert!(!fence.exists());
    assert_eq!(std::fs::read_to_string(&writer).unwrap(), live);
}

#[test]
fn selected_db_cleans_both_locks_after_a_failed_rebuild() {
    let (_tmp, root) = project("selected-rebuild-error", "repo");
    let db = selected(&root);
    let result = with_rebuild_locks_at_database(
        &root,
        &db,
        None,
        || None,
        |_| ReleaseOutcome::NoServer,
        || -> Result<(), String> { Err("build failed".into()) },
    );
    assert_eq!(result.unwrap_err(), "build failed");
    assert!(!root.join("data").join(REBUILD_LOCK_FILE).exists());
    assert!(!root.join("data").join(WRITER_LOCK_FILE).exists());
}

#[test]
fn selected_db_cleans_both_locks_when_the_rebuild_unwinds() {
    let (_tmp, root) = project("selected-rebuild-unwind", "repo");
    let db = selected(&root);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        with_rebuild_locks_at_database(
            &root,
            &db,
            None,
            || None,
            |_| ReleaseOutcome::NoServer,
            || -> Result<(), String> { panic!("rebuild unwinds") },
        )
    }));
    assert!(outcome.is_err());
    assert!(!root.join("data").join(REBUILD_LOCK_FILE).exists());
    assert!(!root.join("data").join(WRITER_LOCK_FILE).exists());
}

#[cfg(unix)]
#[test]
fn selected_db_keeps_its_exact_paths_when_the_root_is_retargeted() {
    let (tmp, a_root) = project("selected-rebuild-drift-a", "repo");
    let (_tmp_b, b_root) = project("selected-rebuild-drift-b", "repo");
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

#[cfg(unix)]
#[test]
fn named_folder_keeps_a_live_alias_fence_holder() {
    let (tmp, root) = project("selected-rebuild-named", "repo");
    let alias = tmp.join("alias");
    let db = super::test_lock_records::named_folder_alias(&root, &alias);
    let fence = root.join("sel").join(REBUILD_LOCK_FILE);
    super::test_lock_records::put(&fence, &super::test_lock_records::alias_holder(&alias, 1));
    let before = std::fs::read(&fence).unwrap();
    let err = with_rebuild_locks_at_database(
        &root,
        &db,
        Some("sel"),
        || super::read_index_identity_at_database(&db),
        |_| -> ReleaseOutcome { panic!("must not release") },
        || -> Result<(), String> { panic!("must not rebuild") },
    )
    .unwrap_err();
    assert_eq!(err, "Another index rebuild is already in progress.");
    assert_eq!(std::fs::read(&fence).unwrap(), before);
    assert!(!root.join("sel").join(WRITER_LOCK_FILE).exists());
}
