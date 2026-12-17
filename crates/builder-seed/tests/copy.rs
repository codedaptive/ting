use builder_folder::{release_writer_lock_in, try_acquire_writer_lock_in};
use builder_seed::*;
use host_lock_writer::WRITER_LOCK_FILE;
use shared::test_support::TempDir;
use std::fs;
use store_location::{database_path_in, index_dir_in};
use store_handle::Store;

#[test]
fn stamping_a_staged_copy_replaces_the_nonce_and_records_the_need_for_catch_up() {
    let source = TempDir::new("seed-source");
    let target = TempDir::new("seed-target");
    let folder = Some("alternate");
    let db = database_path_in(&source, folder);
    let store = Store::open_writer(&db).unwrap();
    store.set_metadata(SEED_NONCE_KEY, "old", 1).unwrap();
    store.close().unwrap();
    assert!(matches!(seed_from_sibling(&target, &source, None, None), Err(SeedError::NoSourceIndex(_))));
    let staged = database_path_in(&target, folder);
    fs::create_dir(staged.parent().unwrap()).unwrap();
    assert!(stamp_seed_nonce(&staged).is_err());
    assert!(!staged.exists());
    fs::copy(&db, &staged).unwrap();
    let nonce = stamp_seed_nonce(&staged).unwrap();
    assert_ne!(nonce, "old");
    assert_eq!(read_seed_nonce(&source, folder).as_deref(), Some("old"));
    assert_eq!(read_seed_nonce(&target, folder), Some(nonce));
    assert!(Store::open_reader(&staged).unwrap().copied_in().unwrap());
    assert!(!Store::open_reader(&db).unwrap().copied_in().unwrap());
}

#[test]
fn a_busy_source_keeps_its_lock_and_the_failed_seed_leaves_other_files_alone() {
    let source = TempDir::new("locked-source");
    let target = TempDir::new("locked-target");
    let db = database_path_in(&source, None);
    Store::open_writer(&db).unwrap().close().unwrap();
    try_acquire_writer_lock_in(&source, None, "builder", WRITER_LOCK_FILE).unwrap();
    let lock = db.with_file_name(WRITER_LOCK_FILE);
    let before = fs::read(&lock).unwrap();
    let dir = index_dir_in(&target, None);
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("keep"), "mine").unwrap();
    assert!(matches!(seed_from_sibling(&target, &source, None, None), Err(SeedError::SourceBusy(_))));
    assert_eq!(fs::read(&lock).unwrap(), before);
    assert_eq!(fs::read_to_string(dir.join("keep")).unwrap(), "mine");
    assert!(!database_path_in(&target, None).exists());
    #[cfg(unix)]
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    release_writer_lock_in(&source, None, WRITER_LOCK_FILE);
}

#[test]
fn a_snapshot_requires_an_empty_or_absent_wal_on_both_sides_of_the_copy() {
    for before in [None, Some(0), Some(128)] {
        for after in [None, Some(0), Some(256)] {
            let verdict = wal_verdict(before, after);
            if before.unwrap_or_default() > 0 || after.unwrap_or_default() > 0 {
                assert!(matches!(verdict, Err(SeedError::SourceBusy(_))));
            } else {
                assert!(verdict.is_ok());
            }
        }
    }
}

#[test]
fn only_a_dead_seeder_owns_discardable_staging_files() {
    for (pid, dead) in [(0, false), (11, false), (12, false), (13, true)] {
        let name = staging_name(pid, "abcd1234");
        assert_eq!(is_dead_staging(&name, 11, &|n| n == 12), dead);
        assert!(!is_dead_staging(&format!("{name}-unrelated"), 11, &|_| false));
    }
}

#[test]
fn an_interrupted_build_is_discarded_only_before_the_schema_and_after_the_rebuild_ends() {
    let root = TempDir::new("abandoned");
    fs::create_dir(root.join(".git")).unwrap();
    let db = database_path_in(&root, None);
    let dir = db.parent().unwrap();
    fs::create_dir(dir).unwrap();
    let lock = dir.join("rebuild.pid");
    let record = serde_json::json!({"pid":shared::test_pids::dead_pid(),"mode":"rebuild","startedAt":1}).to_string();
    fs::write(&lock, &record).unwrap();
    fs::write(&db, []).unwrap();
    fs::write(dir.join(".gitignore"), "keep").unwrap();
    assert!(is_abandoned_index(&root, &|_| false, None));
    assert!(!discard_abandoned_index(&root, &|_| true, None));
    assert!(db.exists());
    assert!(discard_abandoned_index(&root, &|_| false, None));
    assert!(!db.exists());
    assert_eq!(fs::read_to_string(dir.join(".gitignore")).unwrap(), "keep");
    Store::open_writer(&db).unwrap().close().unwrap();
    fs::write(lock, record).unwrap();
    assert!(!is_abandoned_index(&root, &|_| false, None));
    assert!(!discard_abandoned_index(&root, &|_| false, None));
    assert!(db.exists());
}

#[test]
fn rit_a_target_lock_a_live_other_process_holds_is_target_locked_and_installs_nothing() {
    use builder_folder::live_holder::LiveHolder;
    use host_lock_index::writer_pid_path;

    use store_location::{database_path, index_dir, DATABASE_FILENAME};

    let target = TempDir::new("install-live-other");
    let dir = index_dir(&target);
    fs::create_dir_all(&dir).unwrap();
    let staged = dir.join(format!("{DATABASE_FILENAME}.seed-1-00.tmp"));
    Store::open_writer(&staged).unwrap().close().unwrap();
    let holder = LiveHolder::start();
    let record = holder.holds(&target, WRITER_LOCK_FILE);
    assert_eq!(install_staged(&target, staged), Err(SeedError::TargetLocked(target.to_path_buf())));
    assert!(!database_path(&target).exists(), "no database is installed under another holder's lock");
    assert_eq!(fs::read(writer_pid_path(&target, WRITER_LOCK_FILE)).unwrap(), record);
}
