use graph_data::GraphError;
use tool_explore_gather::*;
use tool_protocol::ProjectHandle;
#[test]
fn an_empty_gather_does_not_turn_a_graph_failure_into_no_results() {
    let project = project_fake::FakeProject::new("/fixture");
    project.record_error(GraphError::ReadOnly);
    assert!(gather_explore(&project, "missingThing", 5, None).is_err());
}
