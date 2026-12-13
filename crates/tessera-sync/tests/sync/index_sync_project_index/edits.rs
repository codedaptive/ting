use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_syncs_an_edit_add_and_removal_and_keeps_a_current_search_stamp", move || {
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
    });

    cases.check("rit_cancellation_and_sidecar_open_warnings_reach_the_caller", move || {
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
        std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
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
    });
}
