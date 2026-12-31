// codechi:test rit
use super::*;
use ::store::StoreError;
use ::tool_support::project::test_project::TestProject;
#[test]
fn no_boundary_scan_does_not_hide_a_pending_index_failure() {
    let fixture = TestProject::with_rows("boundary-error", &[], &[], &[], false);
    let project = fixture.open();
    project.graph().record_error(StoreError::ReadOnly);
    assert!(build_dynamic_boundaries(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &[], &[], None, false).is_err());
}
#[test]
fn rit_the_trusted_listed_flag_alone_adds_the_node_followup_to_the_dynamic_hint() {
    let node = super::super::rendering::explore_render_fixture_tests::sym("alpha", 1, 3);
    let fixture = TestProject::with_rows("boundary-capability", &[node.clone()], &[], &[], false);
    std::fs::write(
        fixture.root().join("a.ts"),
        "function alpha(action) {\n  this.handlers[action.type](action);\n}",
    )
    .unwrap();
    let project = fixture.open();
    let unlisted = build_dynamic_boundaries(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &[node.clone()], &[], None, false).unwrap();
    let listed = build_dynamic_boundaries(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &[node], &[], None, true).unwrap();
    assert!(unlisted.contains("To follow it, run explore on a candidate;"));
    assert!(!unlisted.contains("or node"));
    assert_eq!(
        listed,
        unlisted.replace(
            "explore on a candidate",
            "explore or node on a candidate"
        )
    );
}
