use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_a_cold_build_leaves_the_wal_empty_while_a_reader_is_open", move || {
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
                assert_eq!(reader.metadata(::index_status::INDEX_STATE_KEY).unwrap().as_deref(), Some(state), "{name}");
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
    });

    cases.check("zit_cold_build_resolves_with_zero_busy_timeout_beside_the_search_rebuild", move || {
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
    });

    cases.check("rit_a_default_cold_build_writes_two_hundred_files_per_transaction", move || {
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
    });

    cases.check("rit_an_explicit_files_per_batch_is_kept_over_the_cold_build_default", move || {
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
    });

    cases.check("rit_a_sync_with_default_options_stays_one_file_per_transaction", move || {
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
    });
}
