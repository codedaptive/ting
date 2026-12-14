use project_fake::FakeProject;
use tool_protocol::ProjectHandle;

#[test]
fn empty_graph_has_no_candidates() {
    let project = FakeProject::new("/fixture");
    assert!(tool_suspects_store::candidate_rows(project.graph()).unwrap().is_empty());
}
