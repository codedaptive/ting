// codechi:test rit
use std::time::Duration;

use ::index::project_index::{open_hold_search, sync_project_with_store};
use ::shared::test_support::TempDir;
use ::source_files::PROJECT_CONFIG_FILENAME;
use ::store::location::database_path;
use ::store::location::DATABASE_FILENAME;
use ::store::location::search_index_file_path;
use ::store::Store;
use ::store::StoreError;
use ::index::build_project_index;
use ::watcher::ChangeSet;
use ::index::IndexOptions;

#[test]
fn rit_a_partial_sync_keeps_the_writer_and_the_unmentioned_files_for_a_full_sync() {
    let root = TempDir::new("sync-entry-held");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    let db = database_path(&root.path);
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let store = Store::open_writer(&db).unwrap();
    let mut search = None;
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "pub fn bravo() {}\n").unwrap();
    let changes = ChangeSet {
        changed: vec!["a.rs".into()],
        ..ChangeSet::default()
    };
    let partial = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &changes,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(
        (partial.modified, partial.added),
        (vec!["a.rs".to_string()], Vec::<String>::new())
    );
    assert!(store.file_by_path("b.rs").unwrap().is_none());
    assert!(search.is_some());
    // A mismatched revision paired with an empty corpus distinguishes reuse from reopening/checking.
    let writer = search.as_mut().unwrap();
    writer.rebuild(&[]).unwrap();
    writer.stamp(store.content_revision().unwrap() + 1).unwrap();
    let empty = ChangeSet::default();
    let unchanged = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &empty,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(unchanged.files_checked, 0);
    assert_eq!(
        search.as_mut().unwrap().stamped().unwrap(),
        Some(store.content_revision().unwrap() + 1),
        "writer reused without startup check"
    );
    let full = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let result = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &full,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(result.added, ["b.rs"]);
    assert_eq!(
        search.as_mut().unwrap().stamped().unwrap(),
        Some(store.content_revision().unwrap())
    );
    assert!(
        store.file_by_path("a.rs").unwrap().is_some(),
        "borrowed store remains open"
    );
}

#[test]
fn rit_scan_config_borrowed_sync_reloads_each_operation_and_preserves_explicit_authority() {
    use std::fs::{self, FileTimes};

    let root = TempDir::new("scan-config-borrowed");
    let home = TempDir::new("scan-config-borrowed-db");
    let db = home.join(DATABASE_FILENAME);
    let config = root.join(PROJECT_CONFIG_FILENAME);
    fs::write(&config, r#"{"exclude":["a.rs"],"extensions":{".tmpl":"typescript"}}"#).unwrap();
    fs::write(home.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["page.tmpl"]}"#).unwrap();
    fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    fs::write(root.join("page.tmpl"), "export function page(): void {}\n").unwrap();
    let store = Store::open_writer(&db).unwrap();
    let mut search = None;
    let options = IndexOptions { indexed_at: Some(77), resolve: false, ..IndexOptions::default() };
    let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let first = sync_project_with_store(&root.path, &store, &mut search, &full, &options, &mut |_| {}, None).unwrap();
    assert_eq!(first.added, ["page.tmpl"]);
    assert_eq!(store.file_by_path("page.tmpl").unwrap().unwrap().language, ::shared::Language::Typescript);
    assert!(store.file_by_path("a.rs").unwrap().is_none());
    let previous = fs::metadata(&config).unwrap().modified().unwrap();
    fs::write(&config, r#"{"extensions":{".tmpl":"typescript"}}"#).unwrap();
    // Advance by an hour so the next sync invalidates the mtime cache without waiting.
    fs::File::options().write(true).open(&config).unwrap()
        .set_times(FileTimes::new().set_modified(previous + Duration::from_secs(3600))).unwrap();
    fs::write(root.join("page.tmpl"), "export function edited(): void {}\n").unwrap();
    let named = ChangeSet { changed: vec!["a.rs".into(), "page.tmpl".into()], ..ChangeSet::default() };
    let next = sync_project_with_store(&root.path, &store, &mut search, &named, &options, &mut |_| {}, None).unwrap();
    assert_eq!(next.added, ["a.rs"]);
    assert_eq!(next.modified, ["page.tmpl"]);
    assert!(!store.nodes_by_name("edited").unwrap().is_empty());
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 77);
    assert!(matches!(next.extraction.resolution, ::index::ResolutionOutcome::NotRun { .. }));
    let empty = IndexOptions { scan: Some(::source_files::ScanConfig::default()), ..options.clone() };
    let explicit = sync_project_with_store(&root.path, &store, &mut search, &full, &empty, &mut |_| {}, None).unwrap();
    assert_eq!(explicit.removed, ["page.tmpl"], "an empty override discards the root's extension map");
    let excluding = IndexOptions {
        scan: Some(::source_files::ScanConfig { exclude: vec!["a.rs".into()], ..Default::default() }),
        ..options.clone()
    };
    let explicit = sync_project_with_store(&root.path, &store, &mut search, &full, &excluding, &mut |_| {}, None).unwrap();
    assert_eq!(explicit.removed, ["a.rs"], "explicit exclusions replace the root's settings");
    assert!(options.scan.is_none(), "the caller's default intent remains reusable");
    assert!(search.is_some());
    assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
}

#[test]
fn rit_a_store_error_discards_the_writer_and_preserves_the_typed_cause() {
    let root = TempDir::new("sync-entry-held-error");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    let db = database_path(&root.path);
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let reader = Store::open_reader(&db).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let mut search = open_hold_search(&reader, &db).0;
    let full = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let error = sync_project_with_store(
        &root.path,
        &reader,
        &mut search,
        &full,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap_err();
    assert!(matches!(error.error, StoreError::ReadOnly));
    assert!(error.warnings.is_empty());
    assert!(search.is_none());
    assert!(!search_index_file_path(&db).exists());
    assert!(reader.file_by_path("a.rs").unwrap().is_some());
}

#[test]
fn zit_named_index_folder_excludes_embedded_repo_from_scope_rules() {
    let tree = crate::support::temp_tree("named-index-folder-scope");
    let root = &tree.root;
    let nested = root.join("container/cg-alt/nested");
    crate::support::write(&nested, "source.rs", "pub fn source() {}\n");
    crate::support::write(&nested, ".gitignore", "source.rs\n");
    crate::support::git(root, &["init", "-q"]);
    crate::support::git(&nested, &["init", "-q"]);
    let paths = vec!["container/cg-alt/nested/source.rs".to_string()];
    assert_eq!(::index::project_index::path_scope_in(root, &paths, None), [::index::ScopeVerdict::Ignored]);
    assert_eq!(::index::project_index::path_scope_in(root, &paths, Some("cg-alt")), [::index::ScopeVerdict::InScope]);
}

#[test]
fn zit_warned_search_open_is_reported_when_sync_fails() {
    let root = TempDir::new("sync-warned-open-error");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    let db = database_path(&root.path);
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let sidecar = rusqlite::Connection::open(search_index_file_path(&db)).unwrap();
    assert_eq!(sidecar.execute("UPDATE search_meta SET store_revision = -1 WHERE id = 1", []).unwrap(), 1);
    drop(sidecar);
    let reader = Store::open_reader(&db).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let error = sync_project_with_store(&root.path, &reader, &mut None, &changes, &options, &mut |_| {}, None).unwrap_err();
    assert!(matches!(error.error, StoreError::ReadOnly));
    assert!(error.warnings.iter().any(|warning| warning.starts_with("search sidecar: reading its stamp failed")), "{:?}", error.warnings);
}

#[test]
fn rit_pinned_target_partial_sync_with_a_retained_writer_stays_on_the_store_pin() {
    let root = TempDir::new("sync-pinned-retained");
    let home = TempDir::new("sync-pinned-retained-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let store = Store::open_writer(&db).unwrap();
    let mut search = None;
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let changes = ChangeSet {
        changed: vec!["a.rs".into()],
        ..ChangeSet::default()
    };
    let partial = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &changes,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(partial.modified, ["a.rs"]);
    assert!(partial.warnings.is_empty(), "{:?}", partial.warnings);
    assert!(search.is_some(), "the writer is retained for the caller");
    assert!(search_index_file_path(&db).is_file());
    assert!(!search_index_file_path(&database_path(&root.path)).exists());
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
}

#[test]
fn rit_pinned_target_full_sync_on_a_borrowed_store_keeps_the_sidecar_beside_that_store() {
    let root = TempDir::new("sync-pinned-held");
    let home = TempDir::new("sync-pinned-held-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let store = Store::open_writer_with_busy_timeout(&db, Duration::ZERO).unwrap();
    let mut search = None;
    let full = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let result = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &full,
        &IndexOptions::default(),
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(
        search_index_file_path(&db).is_file(),
        "the sidecar is beside the store it borrows"
    );
    assert_eq!(result.added, ["a.rs"]);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        search.as_mut().unwrap().stamped().unwrap(),
        Some(store.content_revision().unwrap())
    );
    assert!(!search_index_file_path(&database_path(&root.path)).exists());
}

#[test]
fn rit_pinned_target_retained_writer_error_discards_the_sidecar_beside_its_store() {
    let root = TempDir::new("sync-pinned-held-error");
    let home = TempDir::new("sync-pinned-held-error-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    Store::open_writer_with_busy_timeout(&db, Duration::ZERO)
        .unwrap()
        .close()
        .unwrap();
    let reader = Store::open_reader(&db).unwrap();
    let mut search = open_hold_search(&reader, &db).0;
    assert!(
        search_index_file_path(&db).is_file(),
        "the retained sidecar exists before the error"
    );
    let full = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let error = sync_project_with_store(
        &root.path,
        &reader,
        &mut search,
        &full,
        &IndexOptions::default(),
        &mut |_| {},
        None,
    )
    .unwrap_err();
    assert!(matches!(error.error, StoreError::ReadOnly));
    assert!(search.is_none());
    assert!(
        !search_index_file_path(&db).exists(),
        "the sidecar beside the store is discarded after the error"
    );
    assert!(!search_index_file_path(&database_path(&root.path)).exists());
}
