use ::index_status::{read_index_status_facts, FrameworkChanges, IndexState, FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use ::index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
use shared::test_support::TempDir;
use ::shared_model::{ExtractionError, FileRecord, IndexHealth, Language, Severity};
use ::store_handle::Store;
use ::graph_data::StoreBatch;

macro_rules! store_in {
    ($name:expr) => {{
        let dir = TempDir::new($name);
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        std::fs::create_dir(dir.join("root")).unwrap();
        (dir, store)
    }};
}

fn file(path: &str, node_count: u32, errors: Option<Vec<ExtractionError>>) -> FileRecord {
    FileRecord {
        path: path.into(), content_hash: "hash".into(), language: Language::Rust, size: 1,
        modified_at: 0, indexed_at: 1, node_count, errors, generated: None,
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_empty_store_has_no_status_facts", move || {
        // fork 4fdda779 src/index.ts:1097-1117, 2184-2215, 2992-3013.
        let (dir, store) = store_in!("status-facts-empty");
        let facts = read_index_status_facts(&store, &dir.join("root")).unwrap();
        assert_eq!(facts.state, None);
        assert_eq!(facts.built_with_version, None);
        assert_eq!(facts.built_with_extraction_version, None);
        assert!(!facts.stale);
        assert_eq!(facts.frameworks_changed, None);
        assert!(!facts.reindex_recommended);
        assert_eq!(facts.health, IndexHealth { needs_reindex: vec![], parse_errors: vec![] });
    });

    cases.check("rit_stored_partial_state_is_read", move || {
        // fork 4fdda779 src/index.ts:2184-2189.
        let (dir, store) = store_in!("status-facts-state");
        store.set_metadata(INDEX_STATE_KEY, "partial", 1).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().state, Some(IndexState::Partial));
    });

    cases.check("rit_old_build_stamps_are_read_and_recommend_reindex", move || {
        // fork 4fdda779 src/index.ts:2197-2215.
        let (dir, store) = store_in!("status-facts-old-stamp");
        store.set_metadata(INDEXED_WITH_VERSION_KEY, "0.1.0", 1).unwrap();
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "27", 1).unwrap();
        store.write_batch(&StoreBatch { files: &[file("a.rs", 1, None)], ..StoreBatch::default() }).unwrap();
        let facts = read_index_status_facts(&store, &dir.join("root")).unwrap();
        assert_eq!(facts.built_with_version.as_deref(), Some("0.1.0"));
        assert_eq!(facts.built_with_extraction_version, Some(27));
        assert!(facts.stale);
        assert!(facts.reindex_recommended);
    });

    cases.check("rit_current_extraction_stamp_is_not_stale", move || {
        // fork 4fdda779 src/index.ts:2197-2215.
        let (dir, store) = store_in!("status-facts-current-stamp");
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &::extract_base_records::EXTRACTION_VERSION.to_string(), 1).unwrap();
        store.write_batch(&StoreBatch { files: &[file("a.rs", 1, None)], ..StoreBatch::default() }).unwrap();
        let facts = read_index_status_facts(&store, &dir.join("root")).unwrap();
        assert!(!facts.stale);
        assert!(!facts.reindex_recommended);
    });

    // Fork 4fdda779 src/index.ts:1097-1117. The two framework keys have distinct roles.
    let changes = r#"{"added":["vapor"],"removed":[]}"#;
    for (name, since, at_index, on_disk, indexed, added) in [
        ("framework-keys", Some(changes), Some("[]"), false, false, Some("vapor")),
        ("framework-swapped", Some("[]"), Some(changes), false, false, None),
        ("detect-list", None, Some("[]"), true, false, Some("rust")),
        ("detect-non-list-string", None, Some("rust"), true, false, None),
        ("detect-non-list-object", None, Some("{}"), true, false, None),
        ("detect-unset", None, None, true, false, None),
        ("detect-row", None, Some("[]"), false, true, None),
    ] {
        cases.check(name, move || {
            let (dir, store) = store_in!(name);
            if on_disk { std::fs::write(dir.join("root/Cargo.toml"), "").unwrap(); }
            if indexed {
                store.write_batch(&StoreBatch { files: &[file("Cargo.toml", 1, None)], ..Default::default() }).unwrap();
            }
            for (key, value) in [(FRAMEWORKS_SINCE_INDEX_KEY, since), (RESOLVER_FRAMEWORKS_AT_INDEX_KEY, at_index)] {
                if let Some(value) = value { store.set_metadata(key, value, 1).unwrap(); }
            }
            let expected = added.map(|name| FrameworkChanges { added: vec![name.into()], removed: vec![] });
            assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed, expected);
        });
    }

    cases.check("zit_terraform_index_stamped_without_terraform_recommends_reindex_not_stale", move || {
        // fork 4fdda779 src/index.ts:1097-1117, 2211-2214; src/bin/codegraph.ts:1253, 1322: a changed framework set
        // recommends a re-index; on an index with rows, the extraction stamp alone decides stale.
        let (dir, store) = store_in!("status-facts-terraform-unstamped");
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &::extract_base_records::EXTRACTION_VERSION.to_string(), 1).unwrap();
        store.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        store.write_batch(&StoreBatch {
            files: &[FileRecord { language: Language::Terraform, ..file("main.tf", 1, None) }],
            ..StoreBatch::default()
        }).unwrap();
        let facts = read_index_status_facts(&store, &dir.join("root")).unwrap();
        assert!(!facts.stale);
        assert!(facts.reindex_recommended);
        assert_eq!(facts.frameworks_changed,
            Some(FrameworkChanges { added: vec!["terraform".into()], removed: vec![] }));
    });

    cases.check("rit_health_uses_stored_rows_and_sorts_paths", move || {
        // fork 4fdda779 src/index.ts:2992-3013.
        let (dir, store) = store_in!("status-facts-health");
        let cancelled = ExtractionError { message: "cancelled".into(), file_path: None, line: None, column: None,
            severity: Severity::Error, code: Some("kernel_cancelled".into()) };
        let records = [file("z.rs", 0, None), file("y.rs", 0, Some(vec![cancelled.clone()])),
            file("healthy.rs", 3, None), file("b.rs", 0, Some(vec![cancelled])), file("a.rs", 0, None)];
        store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() }).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().health, IndexHealth {
            needs_reindex: vec!["a.rs".into(), "z.rs".into()],
            parse_errors: vec!["b.rs".into(), "y.rs".into()],
        });
    });
}
