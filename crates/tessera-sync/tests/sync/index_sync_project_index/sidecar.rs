use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_sidecar_whose_check_warns_is_dropped_before_the_sync_writes", move || {
        let root = TempDir::new("sync-entry-check-warning");
        let db = database_path(&root.path);
        std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
        let options = IndexOptions::default();
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();

        let sidecar = rusqlite::Connection::open(search_sidecar_path(&db)).unwrap();
        assert_eq!(sidecar.execute("UPDATE search_meta SET store_revision = -1 WHERE id = 1", []).unwrap(), 1);
        drop(sidecar);
        let store = Store::open_reader(&db).unwrap();
        let (writer, warning) = ::index_project::open_hold_search(&store, &db);
        assert!(writer.is_some() && warning.is_some(), "warning: {warning:?}");
        drop(writer);
        drop(store);

        std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
        let sidecar_path = search_sidecar_path(&db);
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
    });

    cases.check("rit_pinned_target_sync_reconciles_the_supplied_database_and_its_sidecar", move || {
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
    });

    cases.check("rit_pinned_target_sidecar_failure_warns_at_the_supplied_database", move || {
        let root = TempDir::new("sync-pinned-warning");
        let home = TempDir::new("sync-pinned-warning-home");
        let db = home.join(DATABASE_FILENAME);
        std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
        Store::open_writer_with_busy_timeout(&db, Duration::ZERO)
            .unwrap()
            .close()
            .unwrap();
        // A folder where the sidecar file should be: SQLite cannot open it.
        std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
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
    });
}
