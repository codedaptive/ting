use graph_api::{MetadataWrites, SyncReads};
use graph_memory::MemoryGraph;
use index_status::*;

#[test]
fn interrupted() {
    let graph = MemoryGraph::default();
    assert_eq!(close_index_state(&graph), None);
    for value in ["unknown", "failed", "partial", "complete", "indexing"] {
        graph.set_metadata(INDEX_STATE_KEY, value, 1).unwrap();
        let repair = (value == "indexing").then_some((INDEX_STATE_KEY, "complete"));
        assert_eq!(close_index_state(&graph), repair);
        assert_eq!(graph.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some(value));
    }
}

#[test]
fn framework_delta() {
    let graph = MemoryGraph::default();
    let names = ["z".into(), "a".into()];
    let read = || graph.metadata(FRAMEWORKS_SINCE_INDEX_KEY).unwrap();
    follow_sync_frameworks(&graph, Some(&names), 1);
    assert_eq!(read(), None);
    graph.set_metadata(FRAMEWORKS_AT_INDEX_KEY, "?", 1).unwrap();
    follow_sync_frameworks(&graph, Some(&names), 1);
    assert_eq!(read(), None);
    graph.set_metadata(FRAMEWORKS_AT_INDEX_KEY, r#"["d","b"]"#, 1).unwrap();
    follow_sync_frameworks(&graph, Some(&names), 2);
    let recorded = read().unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&recorded).unwrap(),
        serde_json::json!({"added": ["a", "z"], "removed": ["d", "b"]}));
    follow_sync_frameworks(&graph, None, 3);
    assert_eq!(read(), Some(recorded));
    follow_sync_frameworks(&graph, Some(&["b".into(), "d".into()]), 4);
    assert_eq!(read().as_deref(), Some(""));
}
