use index_git::INDEXED_WITH_EXTRACTION_VERSION_KEY;
use index_status::*;
use shared_model::{FileRecord, Language};
use graph_api::{FileWrites, MetadataWrites};
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;

#[test]
fn only_an_existing_index_with_a_missing_or_older_extraction_version_is_stale() {
    let store = MemoryGraph::default();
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
    store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, &extract_base_records::EXTRACTION_VERSION.to_string(), 3).unwrap();
    assert!(!read_index_build_facts(&store).unwrap().stale);
}

#[test]
fn a_stored_run_state_round_trips_and_unknown_states_are_omitted() {
    let store = MemoryGraph::default();
    for state in [IndexState::Complete, IndexState::Partial, IndexState::Failed, IndexState::Indexing] {
        store.set_metadata(INDEX_STATE_KEY, index_state_value(state), 1).unwrap();
        assert_eq!(read_index_build_facts(&store).unwrap().state, Some(state));
    }
    store.set_metadata(INDEX_STATE_KEY, "unknown", 2).unwrap();
    assert_eq!(read_index_build_facts(&store).unwrap().state, None);
}

#[test]
fn status_combines_recorded_changes() {
    let graph = MemoryGraph::default();
    let read = || read_index_status_facts(&graph, std::path::Path::new("unused")).unwrap();
    assert!(!read().reindex_recommended);
    graph.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "bad", 1).unwrap();
    graph.set_metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY, "[3]", 1).unwrap();
    assert!(read().frameworks_changed.is_none());
    graph.set_metadata(index_git::INDEXED_WITH_VERSION_KEY, "1.2", 1).unwrap();
    let changes = r#"{"added":["z","a",3,"z"],"removed":["old"]}"#;
    graph.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, changes, 2).unwrap();
    let facts = read();
    assert_eq!(facts.built_with_version.as_deref(), Some("1.2"));
    assert!(facts.reindex_recommended);
    let delta = facts.frameworks_changed.unwrap();
    assert_eq!(delta.added, ["a", "z"]);
    assert_eq!(delta.removed, ["old"]);
}
