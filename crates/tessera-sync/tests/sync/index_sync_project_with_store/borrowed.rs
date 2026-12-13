use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_partial_sync_keeps_the_writer_and_the_unmentioned_files_for_a_full_sync", move || {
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
    });

    cases.check("rit_scan_config_borrowed_sync_reloads_each_operation_and_preserves_explicit_authority", move || {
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
        assert!(matches!(next.extraction.resolution, ::index_types::ResolutionOutcome::NotRun { .. }));
        let empty = IndexOptions { scan: Some(::source_files_paths::ScanConfig::default()), ..options.clone() };
        let explicit = sync_project_with_store(&root.path, &store, &mut search, &full, &empty, &mut |_| {}, None).unwrap();
        assert_eq!(explicit.removed, ["page.tmpl"], "an empty override discards the root's extension map");
        let excluding = IndexOptions {
            scan: Some(::source_files_paths::ScanConfig { exclude: vec!["a.rs".into()], ..Default::default() }),
            ..options.clone()
        };
        let explicit = sync_project_with_store(&root.path, &store, &mut search, &full, &excluding, &mut |_| {}, None).unwrap();
        assert_eq!(explicit.removed, ["a.rs"], "explicit exclusions replace the root's settings");
        assert!(options.scan.is_none(), "the caller's default intent remains reusable");
        assert!(search.is_some());
        assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
    });
}
