use store::StoreError;
use tool_explore_gather::*;
use tool_support_project::test_project::TestProject;
#[test]
fn an_empty_gather_does_not_turn_a_graph_failure_into_no_results() {
    let fixture = TestProject::with_rows("gather-error", &[], &[], &[], false);
    let project = fixture.open();
    project.graph().record_error(StoreError::ReadOnly);
    assert!(gather_explore(&project, "missingThing", 5, None).is_err());
}
