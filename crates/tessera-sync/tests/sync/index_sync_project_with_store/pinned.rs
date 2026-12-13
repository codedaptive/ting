use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_pinned_target_partial_sync_with_a_retained_writer_stays_on_the_store_pin", move || {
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
        assert!(search_sidecar_path(&db).is_file());
        assert!(!search_sidecar_path(&database_path(&root.path)).exists());
        assert!(
            !database_path(&root.path).parent().unwrap().exists(),
            "no database is created where a fresh selection would point"
        );
    });

    cases.check("rit_pinned_target_full_sync_on_a_borrowed_store_keeps_the_sidecar_beside_that_store", move || {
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
            search_sidecar_path(&db).is_file(),
            "the sidecar is beside the store it borrows"
        );
        assert_eq!(result.added, ["a.rs"]);
        assert!(result.warnings.is_empty(), "{:?}", result.warnings);
        assert_eq!(
            search.as_mut().unwrap().stamped().unwrap(),
            Some(store.content_revision().unwrap())
        );
        assert!(!search_sidecar_path(&database_path(&root.path)).exists());
    });

    cases.check("rit_pinned_target_retained_writer_error_discards_the_sidecar_beside_its_store", move || {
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
            search_sidecar_path(&db).is_file(),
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
            !search_sidecar_path(&db).exists(),
            "the sidecar beside the store is discarded after the error"
        );
        assert!(!search_sidecar_path(&database_path(&root.path)).exists());
    });
}
