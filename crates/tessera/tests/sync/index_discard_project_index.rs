// codechi:test rit
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::location::DATABASE_FILENAME;
use ::store::location::search_index_file_path;
use ::store::Store;
use ::index::build_project_index;
use ::index::discard_project_index;
use ::index::sync_project_index;
use ::index::IndexOptions;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_discards_database_wal_and_every_search_tier_before_a_fresh_build() {
    let root = TempDir::new("sync-entry-discard");
    let db = database_path(&root.path);
    let source = root.join("a.rs");
    std::fs::write(&source, "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    sync_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(search_index_file_path(&db).is_file());
    assert_eq!(discard_project_index(&db).unwrap(), None);
    assert_eq!(std::fs::read_dir(db.parent().unwrap()).unwrap().count(), 0);
    assert!(source.is_file());
    assert_eq!(discard_project_index(&db).unwrap(), None);
    let fresh =
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(fresh.success && fresh.warnings.is_empty());
    assert_eq!(fresh.files_indexed, 2);
}

#[test]
fn rit_discard_refuses_foreign_files_and_removes_an_empty_file() {
    let cases = [
        ("junk", b"hello".to_vec(), true),
        ("key-refused", vec![b'x'; 4096], true),
        ("empty", Vec::new(), false),
    ];
    let mut failed = Vec::new();
    for (name, bytes, foreign) in cases {
        let result = std::panic::catch_unwind(|| {
            let root = TempDir::new(&format!("sync-discard-foreign-{name}"));
            let db = database_path(&root.path);
            let sidecar = search_index_file_path(&db);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(&db, &bytes).unwrap();
            std::fs::write(&sidecar, b"unchanged-sidecar").unwrap();
            let outcome = discard_project_index(&db);
            if foreign {
                assert!(outcome.is_err(), "{name}: {outcome:?}");
                let error = outcome.unwrap_err();
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidData, "{name}");
                assert!(error.to_string().contains(&db.display().to_string()), "{name}: {error}");
                assert_eq!(std::fs::read(&db).unwrap(), bytes, "{name}: database bytes changed");
                assert_eq!(std::fs::read(&sidecar).unwrap(), b"unchanged-sidecar", "{name}: sidecar changed");
            } else {
                assert!(outcome.is_ok(), "{name}: {outcome:?}");
                assert!(!db.exists(), "{name}: database was not removed");
            }
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn rit_a_database_removal_error_does_not_touch_the_sidecar() {
    let root = TempDir::new("sync-entry-discard-store-error");
    let db = database_path(&root.path);
    std::fs::create_dir_all(&db).unwrap();
    let sidecar = search_index_file_path(&db);
    std::fs::write(&sidecar, "unchanged-sidecar").unwrap();
    assert!(discard_project_index(&db).is_err());
    assert_eq!(
        std::fs::read_to_string(sidecar).unwrap(),
        "unchanged-sidecar"
    );
}

#[test]
fn rit_an_unopenable_sidecar_warns_after_the_database_is_removed() {
    let root = TempDir::new("sync-entry-discard-warning");
    let db = database_path(&root.path);
    std::fs::create_dir_all(search_index_file_path(&db)).unwrap();
    std::fs::write(&db, "").unwrap();
    let warning = discard_project_index(&db).unwrap().unwrap();
    assert!(
        warning.starts_with("search sidecar:"),
        "{warning}"
    );
    assert!(!db.exists());
    assert!(search_index_file_path(&db).is_dir());
}

#[test]
fn rit_a_missing_index_needs_no_directory_or_lock_files() {
    let root = TempDir::new("sync-entry-discard-missing");
    let db = database_path(&root.path);
    assert_eq!(discard_project_index(&db).unwrap(), None);
    assert_eq!(std::fs::read_dir(&root.path).unwrap().count(), 0);
}

#[test]
fn rit_pinned_target_discard_removes_the_database_it_was_given() {
    let home = TempDir::new("sync-pinned-discard");
    let db = home.join(DATABASE_FILENAME);
    Store::open_writer_with_busy_timeout(&db, Duration::ZERO)
        .unwrap()
        .close()
        .unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[]).unwrap();
    drop(writer);
    assert!(search_index_file_path(&db).is_file());
    let outcome = discard_project_index(&db);
    assert!(
        !db.exists(),
        "the database at the supplied path is removed: {outcome:?}"
    );
    assert!(!search_index_file_path(&db).exists(), "and its sidecar beside it");
    assert_eq!(outcome.unwrap(), None);
}

#[test]
fn rit_pinned_target_discard_then_build_stays_at_the_same_database() {
    let root = TempDir::new("sync-pinned-rebuild");
    let home = TempDir::new("sync-pinned-rebuild-home");
    let db = home.join(DATABASE_FILENAME);
    let source = root.join("a.rs");
    std::fs::write(&source, "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(search_index_file_path(&db).is_file());
    assert_eq!(discard_project_index(&db).unwrap(), None);
    assert!(!db.exists() && !search_index_file_path(&db).exists());
    let fresh =
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(fresh.success && fresh.warnings.is_empty(), "{fresh:?}");
    assert_eq!(fresh.files_indexed, 1);
    assert!(source.is_file());
    let store = Store::open_reader(&db).unwrap();
    assert!(store.file_by_path("a.rs").unwrap().is_some());
    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(store.content_revision().unwrap()));
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
    assert!(!search_index_file_path(&database_path(&root.path)).exists());
}
