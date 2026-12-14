use tool_protocol::ProjectHandle;
use graph_api::StoreBatch;
use project_fake::FakeProject;
use shared::test_support::TempDir;
use tool_support_checkpoint::measure_pending;

#[test]
fn measurement_counts_unexcluded_pending_files_and_propagates_failure() {
    let dir = TempDir::new("measurement");
    let root = &dir.path;
    let mut project = FakeProject::with_rows(root, &StoreBatch::default()).unwrap();
    project.sources.insert(root.join(source_data::PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/**"]}"#, 1);
    std::fs::create_dir(root.join("gen")).unwrap();
    std::fs::write(root.join("gen/code.rs"), "fn hidden() {}").unwrap();
    std::fs::write(root.join("visible.rs"), "fn visible() {}").unwrap();
    assert_eq!(measure_pending(root, project.graph(), project.sources()), Some(1));
    let graph = graph_memory::MemoryGraph::default();
    use graph_api::MetadataWrites;
    use graph_data::status::{WRITE_COUNT_KEY, INDEX_INCOMPLETE_KEY};
    graph.set_metadata(WRITE_COUNT_KEY, "invalid", 1).unwrap();
    assert!(graph_api::IndexStatusReads::completion(&graph).is_err());
    assert_eq!(measure_pending(root, &graph, project.sources()), None);
    graph.set_metadata(INDEX_INCOMPLETE_KEY, "1", 2).unwrap();
    assert_eq!(measure_pending(root, &graph, project.sources()), None);
}
