use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_sidecar_failure_is_a_warning_not_a_failed_build", move || {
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
    });

    cases.check("rit_a_store_open_failure_does_not_open_a_search_writer", move || {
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
    });

    cases.check("rit_pinned_target_build_scans_the_project_root_into_the_supplied_database", move || {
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
    });
}
