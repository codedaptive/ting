// codechi:test rit
mod integration {
    use ::index::{read_index_build_facts, IndexBuildFacts, IndexState, INDEX_STATE_KEY};
    use ::index::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
    use ::repo_state::git::temp_dir;
    use ::shared::{FileRecord, Language};
    use ::store::{Store, StoreBatch};

    macro_rules! store_in {
        ($name:expr) => {{
            let dir = temp_dir($name);
            let store = Store::open_writer(&dir.join("index.db")).unwrap();
            std::fs::create_dir(dir.join("root")).unwrap();
            (dir, store)
        }};
    }

    fn file() -> FileRecord {
        FileRecord {
            path: "a.rs".into(), content_hash: "hash".into(), language: Language::Rust, size: 1,
            modified_at: 0, indexed_at: 1, node_count: 1, errors: None, test_level: None, generated: None,
            reads_env: None,
        }
    }

    fn set_old_stamps(store: &Store) {
        store.set_metadata(INDEX_STATE_KEY, "partial", 1).unwrap();
        store.set_metadata(INDEXED_WITH_VERSION_KEY, "0.1.0", 1).unwrap();
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "27", 1).unwrap();
    }

    #[test]
    fn rit_empty_store_has_no_build_facts() {
        let (_dir, store) = store_in!("build-facts-empty");
        assert_eq!(read_index_build_facts(&store).unwrap(), IndexBuildFacts {
            state: None,
            built_with_version: None,
            built_with_extraction_version: None,
            stale: false,
        });
    }

    #[test]
    fn rit_old_stamps_and_indexed_file_are_stale() {
        let (_dir, store) = store_in!("build-facts-old-stamp");
        set_old_stamps(&store);
        store.write_batch(&StoreBatch { files: &[file()], ..StoreBatch::default() }).unwrap();
        assert_eq!(read_index_build_facts(&store).unwrap(), IndexBuildFacts {
            state: Some(IndexState::Partial),
            built_with_version: Some("0.1.0".into()),
            built_with_extraction_version: Some(27),
            stale: true,
        });
    }

    #[test]
    fn rit_current_extraction_stamp_and_indexed_file_are_not_stale() {
        let (_dir, store) = store_in!("build-facts-current-stamp");
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &::extract_base::EXTRACTION_VERSION.to_string(), 1).unwrap();
        store.write_batch(&StoreBatch { files: &[file()], ..StoreBatch::default() }).unwrap();
        assert!(!read_index_build_facts(&store).unwrap().stale);
    }

    #[test]
    fn rit_old_stamps_without_indexed_file_are_not_stale() {
        let (_dir, store) = store_in!("build-facts-no-index");
        set_old_stamps(&store);
        assert_eq!(read_index_build_facts(&store).unwrap(), IndexBuildFacts {
            state: Some(IndexState::Partial),
            built_with_version: Some("0.1.0".into()),
            built_with_extraction_version: Some(27),
            stale: false,
        });
    }
}
