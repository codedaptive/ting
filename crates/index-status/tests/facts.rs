use index_git::INDEXED_WITH_EXTRACTION_VERSION_KEY;
use index_status::*;
use shared::{test_support::TempDir, FileRecord, Language};
use store::{Store, StoreBatch};

#[test]
fn only_an_existing_index_with_a_missing_or_older_extraction_version_is_stale() {
    let dir = TempDir::new("stale");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    assert!(!read_index_build_facts(&store).unwrap().stale);
    // The last indexed time comes from file rows, even when the version stamp is missing.
    let file = FileRecord {
        path: "lib.rs".into(),
        content_hash: "hash".into(),
        language: Language::Rust,
        size: 10,
        modified_at: 1,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        generated: None,
    };
    store.write_batch(&StoreBatch { files: &[file], ..StoreBatch::default() }).unwrap();
    assert!(read_index_build_facts(&store).unwrap().stale);
    store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "  +1old", 2).unwrap();
    let facts = read_index_build_facts(&store).unwrap();
    assert_eq!(facts.built_with_extraction_version, Some(1));
    assert!(facts.stale);
    store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &extract_base::EXTRACTION_VERSION.to_string(), 3).unwrap();
    assert!(!read_index_build_facts(&store).unwrap().stale);
}

#[test]
fn a_stored_run_state_round_trips_and_unknown_states_are_omitted() {
    let dir = TempDir::new("states");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    for state in [IndexState::Complete, IndexState::Partial, IndexState::Failed, IndexState::Indexing] {
        store.set_metadata(INDEX_STATE_KEY, index_state_value(state), 1).unwrap();
        assert_eq!(read_index_build_facts(&store).unwrap().state, Some(state));
    }
    store.set_metadata(INDEX_STATE_KEY, "unknown", 2).unwrap();
    assert_eq!(read_index_build_facts(&store).unwrap().state, None);
}
