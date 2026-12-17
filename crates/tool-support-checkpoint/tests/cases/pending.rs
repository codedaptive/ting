use tool_protocol::ProjectHandle;
use graph_data::StoreBatch;
use project_fake::FakeProject;
use std::path::Path;
use tool_support_checkpoint::measure_pending;

#[test]
fn measurement_counts_unexcluded_pending_files_and_propagates_failure() {
    let root = Path::new("/measurement");
    let mut project = FakeProject::with_rows(root, &StoreBatch::default()).unwrap();
    project.sources.insert(root.join(source_data::PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/**"]}"#, 1);
    project.sources.insert(root.join("gen/code.rs"), "fn hidden() {}", 1);
    project.sources.insert(root.join("visible.rs"), "fn visible() {}", 1);
    assert_eq!(measure_pending(project.graph(), || project.count_changes()), Some(1));
    assert_eq!(measure_pending(project.graph(), || None), None);
    let graph = graph_memory::MemoryGraph::default();
    use graph_api::MetadataWrites;
    use graph_data::status::{WRITE_COUNT_KEY, INDEX_INCOMPLETE_KEY};
    graph.set_metadata(WRITE_COUNT_KEY, "invalid", 1).unwrap();
    assert!(graph_api::IndexStatusReads::completion(&graph).is_err());
    assert_eq!(measure_pending(&graph, || panic!("must not count")), None);
    graph.set_metadata(WRITE_COUNT_KEY, "1", 2).unwrap();
    graph.set_metadata(INDEX_INCOMPLETE_KEY, "1", 2).unwrap();
    assert_eq!(graph_api::IndexStatusReads::completion(&graph).unwrap(), graph_data::IndexCompletion::Incomplete);
    assert_eq!(measure_pending(&graph, || panic!("must not count")), None);
}
