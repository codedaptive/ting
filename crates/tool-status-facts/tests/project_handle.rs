use project_fake::FakeProject;
use tool_protocol::ProjectHandle;

#[test]
fn measurement_receives_the_open_graph() {
    let project = FakeProject::new("/fixture");
    let facts = tool_status_facts::read_status_facts_with_measure(&project, |root, graph, _| {
        assert_eq!(root, project.root());
        assert_eq!(graph.layer_id(), project.graph().layer_id());
        Ok(None)
    }).unwrap();
    assert_eq!((facts.files, facts.nodes, facts.db_bytes), (0, 0, 0));
    assert!(!facts.search_sidecar);
}
