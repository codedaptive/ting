use ::index_status::{read_index_build_facts, IndexBuildFacts, IndexState, INDEX_STATE_KEY};
use ::index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
use shared::test_support::TempDir;
use ::shared_model::{FileRecord, Language};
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

fn file() -> FileRecord {
    FileRecord {
        path: "a.rs".into(), content_hash: "hash".into(), language: Language::Rust, size: 1,
        modified_at: 0, indexed_at: 1, node_count: 1, errors: None, generated: None,
    }
}

fn set_old_stamps(store: &Store) {
    store.set_metadata(INDEX_STATE_KEY, "partial", 1).unwrap();
    store.set_metadata(INDEXED_WITH_VERSION_KEY, "0.1.0", 1).unwrap();
    store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "27", 1).unwrap();
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_empty_store_has_no_build_facts", move || {
        let (_dir, store) = store_in!("build-facts-empty");
        assert_eq!(read_index_build_facts(&store).unwrap(), IndexBuildFacts {
            state: None,
            built_with_version: None,
            built_with_extraction_version: None,
            stale: false,
        });
    });

    for (name, indexed, stale) in [("old-stamp", true, true), ("no-index", false, false)] {
        cases.check(name, move || {
            let (_dir, store) = store_in!(name);
            set_old_stamps(&store);
            if indexed {
                store.write_batch(&StoreBatch { files: &[file()], ..StoreBatch::default() }).unwrap();
            }
            assert_eq!(read_index_build_facts(&store).unwrap(), IndexBuildFacts {
                state: Some(IndexState::Partial),
                built_with_version: Some("0.1.0".into()),
                built_with_extraction_version: Some(27),
                stale,
            });
        });
    }

    cases.check("rit_current_extraction_stamp_and_indexed_file_are_not_stale", move || {
        let (_dir, store) = store_in!("build-facts-current-stamp");
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &::extract_base_records::EXTRACTION_VERSION.to_string(), 1).unwrap();
        store.write_batch(&StoreBatch { files: &[file()], ..StoreBatch::default() }).unwrap();
        assert!(!read_index_build_facts(&store).unwrap().stale);
    });
}
