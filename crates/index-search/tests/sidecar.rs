use index_search::{check_search, notify_search};
use search_sink_fake::{RecordingSearchSink, SinkCall};
use graph_api::IndexLayer;
use graph_memory::MemoryGraph;

#[test]
fn only_an_existing_sidecar_stamped_with_the_content_revision_is_kept() {
    let store = MemoryGraph::default();
    let content = store.content_revision().unwrap();
    for (stamp, created, rebuild) in [
        (None, false, true),
        (Some(content + 1), false, true),
        (Some(content), true, true),
        (Some(content), false, false),
    ] {
        let mut sink = RecordingSearchSink { stamp, ..Default::default() };
        assert_eq!(check_search(&store, &mut sink, created), None);
        assert_eq!(sink.calls.iter().any(|c| matches!(c, SinkCall::Rebuild { .. })), rebuild);
        assert_eq!(sink.stamp, Some(content));
        sink.calls.clear();
        assert_eq!(check_search(&store, &mut sink, false), None);
        assert!(sink.calls.is_empty());
    }
}

#[test]
fn the_first_failure_ends_the_batch_without_commit() {
    let store = MemoryGraph::default();
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = notify_search(&store, &mut sink, &["a.rs".into()], &[], false).unwrap();
    assert!(warning.starts_with("search sidecar: begin failed"), "{warning}");
    assert_eq!(sink.calls, vec![SinkCall::Begin]);
}

#[test]
fn publish_changes() {
    use index_search::{is_sink_warning, sink_warning, store_nodes, store_nodes_with};
    let graph = MemoryGraph::default();
    let mut sink = RecordingSearchSink::default();
    assert_eq!(notify_search(&graph, &mut sink, &[], &[], false), None);
    assert!(sink.calls.is_empty());
    assert_eq!(notify_search(&graph, &mut sink, &[], &[], true), None);
    assert_eq!(sink.calls, [SinkCall::Begin, SinkCall::Stamp { revision: 0 }, SinkCall::Commit]);
    sink.calls.clear();
    assert_eq!(notify_search(&graph, &mut sink, &["a".into()], &["b".into()], false), None);
    assert_eq!(sink.calls, [
        SinkCall::Begin, SinkCall::ReplaceFile { path: "a".into(), node_ids: vec![] },
        SinkCall::RemoveFile { path: "b".into() }, SinkCall::Stamp { revision: 0 }, SinkCall::Commit,
    ]);
    assert!(store_nodes(&graph).unwrap().is_empty());
    assert!(store_nodes_with(&graph, &mut || panic!()).unwrap().is_empty());
    let warning = sink_warning("begin", "search sidecar: failed");
    assert!(is_sink_warning(&warning));
    assert_eq!(warning.matches("search sidecar: ").count(), 1);
    assert!(!is_sink_warning("other"));
}

#[test]
fn discard() {
    use index_search::discard_index;
    let root = std::env::temp_dir().join(format!("ting-discard-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let db = root.join("graph.db");
    let mut search = RecordingSearchSink { failing: true, ..Default::default() };
    std::fs::write(&db, b"data").unwrap();
    assert!(discard_index(&db, &mut search, |path| std::fs::remove_file(path)).unwrap().is_some());
    assert!(!db.exists());
    assert_eq!(search.calls, [SinkCall::Discard { db_path: db.clone() }]);
    std::fs::create_dir(&db).unwrap();
    assert!(discard_index(&db, &mut search, |path| std::fs::remove_file(path)).is_err());
    assert_eq!(search.calls.len(), 1);
    std::fs::remove_dir(&db).unwrap();
    std::fs::remove_dir(&root).unwrap();
}

#[test]
fn a_sink_on_the_defaults_keeps_no_stamp() {
    let mut sink = index_search::NoSearchSink;
    search_sink_api::contracts::check(&mut sink, std::path::Path::new("index.db"), false, false, &mut || {});
}
