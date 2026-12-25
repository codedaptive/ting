// codechi:test rit
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::location::DATABASE_FILENAME;
use ::store::location::search_index_file_path;
use ::store::Store;
use ::index::build_project_index;
use ::index::sync_project_index;
use ::index::IndexOptions;
use ::index::IndexPhase;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_syncs_an_edit_add_and_removal_and_keeps_a_current_search_stamp() {
    let root = TempDir::new("sync-entry-sync");
    let db = database_path(&root.path);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    std::fs::write(root.join("gone.rs"), "pub fn gone() {}\n").unwrap();
    let options = IndexOptions {
        threads: 1,
        indexed_at: Some(42),
        ..IndexOptions::default()
    };
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "pub fn bravo() {}\n").unwrap();
    std::fs::remove_file(root.join("gone.rs")).unwrap();
    let mut phases = Vec::new();
    let result = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |p| phases.push(p.phase),
        None,
    )
    .unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(
        (result.added, result.modified, result.removed),
        (
            vec!["b.rs".to_string()],
            vec!["a.rs".to_string()],
            vec!["gone.rs".to_string()]
        )
    );
    assert!(phases.contains(&IndexPhase::Storing));
    let store = Store::open_reader(&db).unwrap();
    assert!(!store.nodes_by_name("alpha").unwrap().is_empty());
    assert!(store.nodes_by_name("gone").unwrap().is_empty());
    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(store.content_revision().unwrap()));
    drop(writer);
    let again = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(again.unchanged, 2);
}

#[test]
fn rit_cancellation_and_sidecar_open_warnings_reach_the_caller() {
    let root = TempDir::new("sync-entry-sync-cancel");
    let db = database_path(&root.path);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let result = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| {},
        Some(&AtomicBool::new(true)),
    )
    .unwrap();
    assert!(result.cancelled && !result.success);
    assert!(Store::open_reader(&db)
        .unwrap()
        .file_by_path("b.rs")
        .unwrap()
        .is_none());

    let blocked = TempDir::new("sync-entry-sync-warning");
    let db = database_path(&blocked.path);
    std::fs::create_dir_all(search_index_file_path(&db)).unwrap();
    std::fs::write(blocked.join("a.rs"), "pub fn a() {}\n").unwrap();
    let result = sync_project_index(
        &blocked.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success);
    // A folder at the sidecar path holds no stamp, so the startup check rebuilds it and the rebuild cannot open it;
    // the warned writer is dropped before the sync, and its discard cannot delete a folder.
    assert!(
        result.warnings.len() == 2
            && result.warnings[0].starts_with("search sidecar: rebuild failed")
            && result.warnings[1].starts_with("search sidecar: discard failed"),
        "{:?}",
        result.warnings
    );
}

#[test]
fn rit_a_sidecar_whose_check_warns_is_dropped_before_the_sync_writes() {
    let root = TempDir::new("sync-entry-check-warning");
    let db = database_path(&root.path);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();

    let sidecar = rusqlite::Connection::open(search_index_file_path(&db)).unwrap();
    assert_eq!(sidecar.execute("UPDATE search_meta SET store_revision = -1 WHERE id = 1", []).unwrap(), 1);
    drop(sidecar);
    let store = Store::open_reader(&db).unwrap();
    let (writer, warning) = ::index::project_index::open_hold_search(&store, &db);
    assert!(writer.is_some() && warning.is_some(), "warning: {warning:?}");
    drop(writer);
    drop(store);

    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let sidecar_path = search_index_file_path(&db);
    let mut sidecar_seen = Vec::new();
    let result = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| sidecar_seen.push(sidecar_path.exists()),
        None,
    )
    .unwrap();
    assert!(!sidecar_seen.is_empty(), "no progress callback fired during the sync");
    assert!(
        sidecar_seen.iter().all(|exists| !exists),
        "the sidecar file existed during the sync, so the warned writer was not dropped before it: {sidecar_seen:?}"
    );
    assert!(result.success, "{result:?}");
    assert_eq!(
        result.warnings.iter().filter(|warning| warning.starts_with("search sidecar:")).count(),
        1,
        "warnings: {:?}",
        result.warnings
    );
}

#[test]
fn rit_pinned_target_sync_reconciles_the_supplied_database_and_its_sidecar() {
    let root = TempDir::new("sync-pinned-sync");
    let home = TempDir::new("sync-pinned-sync-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let result =
        sync_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(result.added, ["b.rs"]);
    let store = Store::open_reader(&db).unwrap();
    assert!(store.file_by_path("b.rs").unwrap().is_some());
    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(store.content_revision().unwrap()));
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
}

#[test]
fn rit_pinned_target_sidecar_failure_warns_at_the_supplied_database() {
    let root = TempDir::new("sync-pinned-warning");
    let home = TempDir::new("sync-pinned-warning-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    Store::open_writer_with_busy_timeout(&db, Duration::ZERO)
        .unwrap()
        .close()
        .unwrap();
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_index_file_path(&db)).unwrap();
    let result = sync_project_index(
        &root.path,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success);
    // The folder holds no stamp, so the startup check's rebuild fails to open it, and the discard of the dropped writer
    // cannot delete a folder; the sync still finishes, with no search writer.
    assert!(
        result.warnings.len() == 2
            && result.warnings[0].starts_with("search sidecar: rebuild failed")
            && result.warnings[1].starts_with("search sidecar: discard failed"),
        "{:?}",
        result.warnings
    );
    assert!(Store::open_reader(&db)
        .unwrap()
        .file_by_path("a.rs")
        .unwrap()
        .is_some());
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
}
