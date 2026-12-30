// codechi:test rit
mod integration {
    use ::index::{read_index_status_facts, FrameworkChanges, IndexState, FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY,
        RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
    use ::index::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
    use ::repo_state::git::temp_dir;
    use ::shared::{ExtractionError, FileRecord, IndexHealth, Language, Severity};
    use ::store::{Store, StoreBatch};

    macro_rules! store_in {
        ($name:expr) => {{
            let dir = temp_dir($name);
            let store = Store::open_writer(&dir.join("index.db")).unwrap();
            std::fs::create_dir(dir.join("root")).unwrap();
            (dir, store)
        }};
    }

    fn file(path: &str, node_count: u32, errors: Option<Vec<ExtractionError>>) -> FileRecord {
        FileRecord {
            path: path.into(), content_hash: "hash".into(), language: Language::Rust, size: 1,
            modified_at: 0, indexed_at: 1, node_count, errors, test_level: None, generated: None, reads_env: None,
        }
    }

    #[test]
    fn rit_empty_store_has_no_status_facts() {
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
    }

    #[test]
    fn rit_stored_partial_state_is_read() {
        // fork 4fdda779 src/index.ts:2184-2189.
        let (dir, store) = store_in!("status-facts-state");
        store.set_metadata(INDEX_STATE_KEY, "partial", 1).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().state, Some(IndexState::Partial));
    }

    #[test]
    fn rit_old_build_stamps_are_read_and_recommend_reindex() {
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
    }

    #[test]
    fn rit_current_extraction_stamp_is_not_stale() {
        // fork 4fdda779 src/index.ts:2197-2215.
        let (dir, store) = store_in!("status-facts-current-stamp");
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &::extract_base::EXTRACTION_VERSION.to_string(), 1).unwrap();
        store.write_batch(&StoreBatch { files: &[file("a.rs", 1, None)], ..StoreBatch::default() }).unwrap();
        let facts = read_index_status_facts(&store, &dir.join("root")).unwrap();
        assert!(!facts.stale);
        assert!(!facts.reindex_recommended);
    }

    #[test]
    fn rit_framework_keys_are_read_in_their_own_roles() {
        // fork 4fdda779 src/index.ts:1097-1117.
        let (dir, store) = store_in!("status-facts-framework-keys");
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, r#"{"added":["vapor"],"removed":[]}"#, 1).unwrap();
        store.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed,
            Some(FrameworkChanges { added: vec!["vapor".into()], removed: vec![] }));
    }

    #[test]
    fn rit_swapped_framework_values_do_not_produce_changes() {
        // fork 4fdda779 src/index.ts:1097-1117.
        let (dir, store) = store_in!("status-facts-framework-swapped");
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "[]", 1).unwrap();
        store.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, r#"{"added":["vapor"],"removed":[]}"#, 1).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed, None);
    }

    #[test]
    fn rit_list_of_frameworks_at_index_enables_disk_detection() {
        // fork 4fdda779 src/index.ts:1097-1117.
        let (dir, store) = store_in!("status-facts-detect-list");
        std::fs::write(dir.join("root/Cargo.toml"), "").unwrap();
        store.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed,
            Some(FrameworkChanges { added: vec!["rust".into()], removed: vec![] }));
    }

    #[test]
    fn rit_non_list_framework_metadata_does_not_enable_detection() {
        // fork 4fdda779 src/index.ts:1097-1117.
        let (dir, store) = store_in!("status-facts-detect-non-list");
        std::fs::write(dir.join("root/Cargo.toml"), "").unwrap();
        for value in ["rust", "{}"] {
            store.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, value, 1).unwrap();
            assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed, None, "{value}");
        }
    }

    #[test]
    fn rit_missing_framework_metadata_does_not_enable_detection() {
        // fork 4fdda779 src/index.ts:1097-1117.
        let (dir, store) = store_in!("status-facts-detect-unset");
        std::fs::write(dir.join("root/Cargo.toml"), "").unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed, None);
    }

    #[test]
    fn rit_indexed_manifest_without_disk_file_does_not_detect_rust() {
        // fork 4fdda779 src/index.ts:1097-1117.
        let (dir, store) = store_in!("status-facts-detect-row");
        store.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        store.write_batch(&StoreBatch { files: &[file("Cargo.toml", 1, None)], ..StoreBatch::default() }).unwrap();
        assert_eq!(read_index_status_facts(&store, &dir.join("root")).unwrap().frameworks_changed, None);
    }

    #[test]
    fn zit_terraform_index_stamped_without_terraform_recommends_reindex_not_stale() {
        // fork 4fdda779 src/index.ts:1097-1117, 2211-2214; src/bin/codegraph.ts:1253, 1322: a changed framework set
        // recommends a re-index; on an index with rows, the extraction stamp alone decides stale.
        let (dir, store) = store_in!("status-facts-terraform-unstamped");
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &::extract_base::EXTRACTION_VERSION.to_string(), 1).unwrap();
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
    }

    #[test]
    fn rit_health_uses_stored_rows_and_sorts_paths() {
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
    }
}
