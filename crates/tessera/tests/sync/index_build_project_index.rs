// codechi:test rit
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::source_files::PROJECT_CONFIG_FILENAME;
use ::store::location::database_path;
use ::store::location::DATABASE_FILENAME;
use ::store::Store;
use ::index::build_project_index;
use ::index::IndexOptions;
use ::index::IndexPhase;
use ::index::ResolutionOutcome;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_builds_with_the_callers_batch_progress_and_resolution_settings() {
    let root = TempDir::new("sync-entry-build");
    let db = database_path(&root.path);
    for name in ["a", "b", "c"] {
        std::fs::write(
            root.join(&format!("{name}.rs")),
            format!("pub fn {name}() {{}}\n"),
        )
        .unwrap();
    }
    let options = IndexOptions {
        files_per_batch: 2,
        threads: 1,
        resolve: false,
        indexed_at: Some(41),
        ..IndexOptions::default()
    };
    let mut reports = Vec::new();
    let result = build_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |p| reports.push(p.clone()),
        None,
    )
    .unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(result.files_indexed, 3);
    assert!(matches!(
        result.resolution,
        ResolutionOutcome::NotRun { .. }
    ));
    // A pulse (total 0, `IndexProgress`) is no store transaction.
    let stored: Vec<_> = reports
        .iter()
        .filter(|p| p.phase == IndexPhase::Storing && p.total > 0)
        .map(|p| p.current)
        .collect();
    assert_eq!(stored, [2, 3]);
    assert_eq!(reports[0].phase, IndexPhase::Scanning);
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 41);
    let mut search = SearchWriter::open(&db).unwrap();
    assert_eq!(search.stamped().unwrap(), Some(store.content_revision().unwrap()));
}

#[test]
fn rit_scan_config_build_uses_one_snapshot_then_loads_again_for_the_next_build() {
    use std::fs::{self, FileTimes};

    let root = TempDir::new("scan-config-build-snapshot");
    let config = root.join(PROJECT_CONFIG_FILENAME);
    fs::write(&config, r#"{"extensions":{".tmpl":"typescript"}}"#).unwrap();
    fs::write(root.join("a.tmpl"), "export function alpha(): void {}\n").unwrap();
    fs::write(root.join("b.tmpl"), "export function bravo(): void {}\n").unwrap();
    let previous = fs::metadata(&config).unwrap().modified().unwrap();
    let options = IndexOptions { threads: 1, window: 1, indexed_at: Some(41), ..IndexOptions::default() };
    let first_db = root.join("first.db");
    let mut edit_after_snapshot = |progress: &::index::IndexProgress| {
        if progress.phase == IndexPhase::Scanning {
            fs::write(&config, r#"{"exclude":["b.tmpl"],"extensions":{".tmpl":"typescript"}}"#).unwrap();
            // Advance by an hour so the next build invalidates the mtime cache without waiting.
            fs::File::options().write(true).open(&config).unwrap()
                .set_times(FileTimes::new().set_modified(previous + Duration::from_secs(3600))).unwrap();
        }
    };
    let first = build_project_index(&root.path, &first_db, &options, Duration::ZERO, &mut edit_after_snapshot, None).unwrap();
    assert!(first.success, "{first:?}");
    let store = Store::open_reader(&first_db).unwrap();
    assert!(!store.nodes_by_name("alpha").unwrap().is_empty());
    assert!(!store.nodes_by_name("bravo").unwrap().is_empty(), "the current build keeps its snapshot");
    assert_eq!(store.file_by_path("b.tmpl").unwrap().unwrap().indexed_at, 41);
    let next_db = root.join("next.db");
    let next = build_project_index(&root.path, &next_db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(next.success, "{next:?}");
    let store = Store::open_reader(&next_db).unwrap();
    assert!(store.file_by_path("a.tmpl").unwrap().is_some());
    assert!(store.file_by_path("b.tmpl").unwrap().is_none(), "the next build loads a new snapshot");
    assert!(options.scan.is_none());
}

#[test]
fn rit_forwards_cancellation_without_taking_or_releasing_caller_locks() {
    let root = TempDir::new("sync-entry-build-cancel");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let db = database_path(&root.path);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let lock = db.parent().unwrap().join("rebuild.pid");
    std::fs::write(&lock, "caller-owned").unwrap();
    let cancel = AtomicBool::new(true);
    let result = build_project_index(
        &root.path,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |_| {},
        Some(&cancel),
    )
    .unwrap();
    assert!(result.cancelled && !result.success);
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "caller-owned");
    assert!(
        search_sidecar_path(&db).is_file(),
        "cancellation alone is not sidecar failure"
    );
}

#[test]
fn rit_a_sidecar_failure_is_a_warning_not_a_failed_build() {
    let root = TempDir::new("sync-entry-build-warning");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let db = database_path(&root.path);
    std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
    let result = build_project_index(
        &root.path,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success);
    assert!(!result.warnings.is_empty());
    assert!(result.warnings.iter().all(|warning| warning.starts_with("search sidecar:")), "{:?}", result.warnings);
    assert!(!Store::open_reader(&db)
        .unwrap()
        .nodes_by_name("a")
        .unwrap()
        .is_empty());
}

#[test]
fn rit_a_store_open_failure_does_not_open_a_search_writer() {
    let root = TempDir::new("sync-entry-build-store-error");
    let db = database_path(&root.path);
    std::fs::create_dir_all(&db).unwrap();
    let error = build_project_index(
        &root.path,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap_err();
    assert!(error.warnings.is_empty());
    assert!(!search_sidecar_path(&db).exists());
}

#[test]
fn rit_pinned_target_build_scans_the_project_root_into_the_supplied_database() {
    let root = TempDir::new("sync-pinned-build");
    let home = TempDir::new("sync-pinned-build-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let result = build_project_index(
        &root.path,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(result.files_indexed, 1);
    let store = Store::open_reader(&db).unwrap();
    assert!(store.file_by_path("a.rs").unwrap().is_some());
    let mut search = SearchWriter::open(&db).unwrap();
    assert_eq!(search.stamped().unwrap(), Some(store.content_revision().unwrap()));
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
    assert!(!search_sidecar_path(&database_path(&root.path)).exists());
}

mod integration {
    use super::*;
    use ::index::sync_project_index;

    /// Writes `count` one-function Rust files into `root`.
    fn write_files(root: &TempDir, count: usize) {
        for i in 0..count {
            std::fs::write(root.join(&format!("f{i:03}.rs")), format!("pub fn f{i}() {{}}\n")).unwrap();
        }
    }

    /// The `current` of every `Storing` report: the files written so far, once per store transaction.
    fn storing(reports: &[::index::IndexProgress]) -> Vec<usize> {
        // A pulse (total 0, `IndexProgress`) is no store transaction.
        reports.iter().filter(|p| p.phase == IndexPhase::Storing && p.total > 0).map(|p| p.current).collect()
    }

    #[test]
    fn zit_a_cold_build_leaves_the_wal_empty_while_a_reader_is_open() {
        let mut failures = Vec::new();
        for (name, cancelled, state) in [("completed", false, "complete"), ("cancelled", true, "failed")] {
            let case = std::panic::catch_unwind(|| {
                let root = TempDir::new(&format!("sync-cold-wal-{name}"));
                write_files(&root, 3);
                let db = database_path(&root.path);
                Store::open_writer(&db).unwrap().close().unwrap();
                let reader = Store::open_reader(&db).unwrap();
                let cancel = AtomicBool::new(true);
                let options = IndexOptions { threads: 1, resolve: false, ..IndexOptions::default() };
                let result = build_project_index(
                    &root.path, &db, &options, Duration::ZERO, &mut |_| {},
                    cancelled.then_some(&cancel),
                ).unwrap();
                assert_eq!(result.cancelled, cancelled, "{name}");
                assert_eq!(reader.metadata(::index::INDEX_STATE_KEY).unwrap().as_deref(), Some(state), "{name}");
                let mut wal = db.as_os_str().to_os_string();
                wal.push("-wal");
                let size = match std::fs::metadata(wal) {
                    Ok(metadata) => metadata.len(),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
                    Err(error) => panic!("{name}: WAL metadata: {error}"),
                };
                assert_eq!(size, 0, "{name}: WAL must be empty while reader is open");
            });
            if case.is_err() {
                failures.push(name);
            }
        }
        assert!(failures.is_empty(), "failed cases: {failures:?}");
    }

    #[test]
    fn zit_cold_build_resolves_with_zero_busy_timeout_beside_the_search_rebuild() {
        let options = IndexOptions {
            threads: 1,
            resolve: true,
            resolve_batch: 10,
            parallel_resolve: false,
            resolve_workers: Some(0),
            ..IndexOptions::default()
        };
        for iteration in 0..2 {
            let root = TempDir::new(&format!("sync-bulk-window-{iteration}"));
            for file in 0..120 {
                let previous = (file + 119) % 120;
                let mut source = format!("import {{ f{previous}_0 }} from './f{previous}';\n");
                for function in 0..4 {
                    source.push_str(&format!(
                        "export function f{file}_{function}() {{ f{previous}_0(); missing{file}_{function}(); }}\n"
                    ));
                }
                std::fs::write(root.join(&format!("f{file}.ts")), source).unwrap();
            }
            let result = build_project_index(
                &root.path, &database_path(&root.path), &options, Duration::ZERO, &mut |_| {}, None,
            ).unwrap_or_else(|error| panic!("iteration {iteration}: build failed: {error:?}"));
            assert!(
                result.success && matches!(result.resolution, ResolutionOutcome::Ran(_)),
                "iteration {iteration}: success={}, resolution={:?}", result.success, result.resolution
            );
        }
    }

    #[test]
    fn rit_a_default_cold_build_writes_two_hundred_files_per_transaction() {
        let root = TempDir::new("sync-cold-build-default-batch");
        write_files(&root, 205);
        let options = IndexOptions { threads: 1, resolve: false, ..IndexOptions::default() };
        let mut reports = Vec::new();
        let db = database_path(&root.path);
        let result =
            build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |p| reports.push(p.clone()), None)
                .unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.files_indexed, 205);
        assert_eq!(storing(&reports), [200, 205]);
    }

    #[test]
    fn rit_an_explicit_files_per_batch_is_kept_over_the_cold_build_default() {
        let root = TempDir::new("sync-cold-build-explicit-batch");
        write_files(&root, 3);
        let options = IndexOptions { files_per_batch: 1, threads: 1, resolve: false, ..IndexOptions::default() };
        let mut reports = Vec::new();
        let db = database_path(&root.path);
        let result =
            build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |p| reports.push(p.clone()), None)
                .unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(storing(&reports), [1, 2, 3]);
    }

    #[test]
    fn rit_a_sync_with_default_options_stays_one_file_per_transaction() {
        let root = TempDir::new("sync-cold-build-sync-batch");
        write_files(&root, 3);
        let options = IndexOptions { threads: 1, resolve: false, ..IndexOptions::default() };
        let db = database_path(&root.path);
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        for i in 0..3 {
            std::fs::write(root.join(&format!("f{i:03}.rs")), format!("pub fn g{i}() {{}}\n")).unwrap();
        }
        let mut reports = Vec::new();
        let result =
            sync_project_index(&root.path, &db, &options, Duration::ZERO, &mut |p| reports.push(p.clone()), None)
                .unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified.len(), 3);
        assert_eq!(storing(&reports), [1, 2, 3]);
    }
}
