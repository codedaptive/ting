// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::sym;
use super::*;
use ::store::StoreError;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_conventional_names_are_candidates_not_invented_graph_edges() {
    let fixture = TestProject::with_rows(
        "shortlist",
        &[sym("onPayment", 1, 3), sym("handlePayment", 5, 7)],
        &[],
        &[],
        true,
    );
    let project = fixture.open();
    let list = shortlist_boundary_candidates(&project, "payment", false, &[], "self").unwrap();
    assert_eq!(list.candidates.len(), 2);
    assert!(list.candidates.iter().all(|c| !c.named));
}
#[test]
fn a_too_short_key_still_propagates_pending_index_failure() {
    let fixture = TestProject::with_rows("short-key", &[], &[], &[], false);
    let project = fixture.open();
    project.graph().record_error(StoreError::ReadOnly);
    assert!(shortlist_boundary_candidates(&project, "x", false, &[], "self").is_err());
}
