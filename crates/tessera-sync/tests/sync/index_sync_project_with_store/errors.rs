use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_store_error_discards_the_writer_and_preserves_the_typed_cause", move || {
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
        assert!(!search_sidecar_path(&db).exists());
        assert!(reader.file_by_path("a.rs").unwrap().is_some());
    });

    cases.check("zit_named_index_folder_excludes_embedded_repo_from_scope_rules", move || {
        let tree = crate::support::temp_tree("named-index-folder-scope");
        let root = &tree.root;
        let nested = root.join("container/cg-alt/nested");
        crate::support::write(&nested, "source.rs", "pub fn source() {}\n");
        crate::support::write(&nested, ".gitignore", "source.rs\n");
        crate::support::git(root, &["init", "-q"]);
        crate::support::git(&nested, &["init", "-q"]);
        let paths = vec!["container/cg-alt/nested/source.rs".to_string()];
        assert_eq!(::index_project::path_scope_in(root, &paths, None), [::index_changes::ScopeVerdict::Ignored]);
        assert_eq!(::index_project::path_scope_in(root, &paths, Some("cg-alt")), [::index_changes::ScopeVerdict::InScope]);
    });

    cases.check("zit_warned_search_open_is_reported_when_sync_fails", move || {
        let root = TempDir::new("sync-warned-open-error");
        std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
        let options = IndexOptions::default();
        let db = database_path(&root.path);
        build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        let sidecar = rusqlite::Connection::open(search_sidecar_path(&db)).unwrap();
        assert_eq!(sidecar.execute("UPDATE search_meta SET store_revision = -1 WHERE id = 1", []).unwrap(), 1);
        drop(sidecar);
        let reader = Store::open_reader(&db).unwrap();
        std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
        let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
        let error = sync_project_with_store(&root.path, &reader, &mut None, &changes, &options, &mut |_| {}, None).unwrap_err();
        assert!(matches!(error.error, StoreError::ReadOnly));
        assert!(error.warnings.iter().any(|warning| warning.starts_with("search sidecar: reading its stamp failed")), "{:?}", error.warnings);
    });
}
