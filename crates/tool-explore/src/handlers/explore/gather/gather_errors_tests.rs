// codechi:test rit
use super::*;
use ::store::StoreError;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_an_empty_gather_does_not_turn_a_graph_failure_into_no_results() {
    let fixture = TestProject::with_rows("gather-error", &[], &[], &[], false);
    let project = fixture.open();
    project.graph().record_error(StoreError::ReadOnly);
    assert!(gather_explore(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "missingThing", 5, None).is_err());
}
