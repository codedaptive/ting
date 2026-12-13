use std::time::Duration;

use ::shared::test_support::TempDir;
use ::store_location::database_path;
use ::store_location::DATABASE_FILENAME;
use ::store_handle::Store;
use ::index_project::build_project_index;
use ::index_project::discard_project_index;
use ::index_project::sync_project_index;
use ::index_types::IndexOptions;
use ::search_sidecar::search_sidecar_path;
use ::search_writer::SearchWriter;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_discards_database_wal_and_every_search_tier_before_a_fresh_build", move || {
        let root = TempDir::new("sync-entry-discard");
        let db = database_path(&root.path);
        let source = root.join("a.rs");
        std::fs::write(&source, "pub fn a() {}\n").unwrap();
        let options = IndexOptions::default();
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
        sync_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(search_sidecar_path(&db).is_file());
        assert_eq!(discard_project_index(&db).unwrap(), None);
        assert_eq!(std::fs::read_dir(db.parent().unwrap()).unwrap().count(), 0);
        assert!(source.is_file());
        assert_eq!(discard_project_index(&db).unwrap(), None);
        let fresh =
            build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(fresh.success && fresh.warnings.is_empty());
        assert_eq!(fresh.files_indexed, 2);
    });

    cases.check("rit_a_database_removal_error_does_not_touch_the_sidecar", move || {
        let root = TempDir::new("sync-entry-discard-store-error");
        let db = database_path(&root.path);
        std::fs::create_dir_all(&db).unwrap();
        let sidecar = search_sidecar_path(&db);
        std::fs::write(&sidecar, "unchanged-sidecar").unwrap();
        assert!(discard_project_index(&db).is_err());
        assert_eq!(
            std::fs::read_to_string(sidecar).unwrap(),
            "unchanged-sidecar"
        );
    });

    cases.check("rit_an_unopenable_sidecar_warns_after_the_database_is_removed", move || {
        let root = TempDir::new("sync-entry-discard-warning");
        let db = database_path(&root.path);
        std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
        std::fs::write(&db, "index").unwrap();
        let warning = discard_project_index(&db).unwrap().unwrap();
        assert!(
            warning.starts_with("search sidecar:"),
            "{warning}"
        );
        assert!(!db.exists());
        assert!(search_sidecar_path(&db).is_dir());
    });

    cases.check("rit_a_missing_index_needs_no_directory_or_lock_files", move || {
        let root = TempDir::new("sync-entry-discard-missing");
        let db = database_path(&root.path);
        assert_eq!(discard_project_index(&db).unwrap(), None);
        assert_eq!(std::fs::read_dir(&root.path).unwrap().count(), 0);
    });

    cases.check("rit_pinned_target_discard_removes_the_database_it_was_given", move || {
        let home = TempDir::new("sync-pinned-discard");
        let db = home.join(DATABASE_FILENAME);
        Store::open_writer_with_busy_timeout(&db, Duration::ZERO)
            .unwrap()
            .close()
            .unwrap();
        let mut writer = SearchWriter::open(&db).unwrap();
        writer.rebuild(&[]).unwrap();
        drop(writer);
        assert!(search_sidecar_path(&db).is_file());
        let outcome = discard_project_index(&db);
        assert!(
            !db.exists(),
            "the database at the supplied path is removed: {outcome:?}"
        );
        assert!(!search_sidecar_path(&db).exists(), "and its sidecar beside it");
        assert_eq!(outcome.unwrap(), None);
    });

    cases.check("rit_pinned_target_discard_then_build_stays_at_the_same_database", move || {
        let root = TempDir::new("sync-pinned-rebuild");
        let home = TempDir::new("sync-pinned-rebuild-home");
        let db = home.join(DATABASE_FILENAME);
        let source = root.join("a.rs");
        std::fs::write(&source, "pub fn a() {}\n").unwrap();
        let options = IndexOptions::default();
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(search_sidecar_path(&db).is_file());
        assert_eq!(discard_project_index(&db).unwrap(), None);
        assert!(!db.exists() && !search_sidecar_path(&db).exists());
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
        assert!(!search_sidecar_path(&database_path(&root.path)).exists());
    });
}
