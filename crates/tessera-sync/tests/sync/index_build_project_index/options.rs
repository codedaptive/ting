use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_builds_with_the_callers_batch_progress_and_resolution_settings", move || {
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
    });

    cases.check("rit_scan_config_build_uses_one_snapshot_then_loads_again_for_the_next_build", move || {
        use std::fs::{self, FileTimes};

        let root = TempDir::new("scan-config-build-snapshot");
        let config = root.join(PROJECT_CONFIG_FILENAME);
        fs::write(&config, r#"{"extensions":{".tmpl":"typescript"}}"#).unwrap();
        fs::write(root.join("a.tmpl"), "export function alpha(): void {}\n").unwrap();
        fs::write(root.join("b.tmpl"), "export function bravo(): void {}\n").unwrap();
        let previous = fs::metadata(&config).unwrap().modified().unwrap();
        let options = IndexOptions { threads: 1, window: 1, indexed_at: Some(41), ..IndexOptions::default() };
        let first_db = root.join("first.db");
        let mut edit_after_snapshot = |progress: &::index_types::IndexProgress| {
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
    });

    cases.check("rit_forwards_cancellation_without_taking_or_releasing_caller_locks", move || {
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
    });
}
