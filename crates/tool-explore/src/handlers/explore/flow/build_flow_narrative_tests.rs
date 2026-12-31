// codechi:test rit
use super::*;
use ::store::StoreError;
use ::tool_support::project::test_project::TestProject;
#[test]
fn single_token_and_empty_narrative_exits_still_propagate_pending_errors() {
    let fixture = TestProject::with_rows("narrative-error", &[], &[], &[], false);
    let project = fixture.open();
    project.graph().record_error(StoreError::ReadOnly);
    assert!(build_flow_narrative(
        &project,
        &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()),
        &mut ExploreFlow::default(),
        None,
        false,
        &|_| true,
    )
    .is_err());
    project.graph().record_error(StoreError::ReadOnly);
    assert!(resolve_named_flow(&project, "alpha", None).is_err());
}
#[test]
fn rit_the_narrative_forwards_the_trusted_capability_to_runtime_boundaries() {
    let node = super::super::rendering::explore_render_fixture_tests::sym("alpha", 1, 3);
    let fixture = TestProject::with_rows("narrative-capability", &[node.clone()], &[], &[], false);
    std::fs::write(
        fixture.root().join("a.ts"),
        "function alpha(action) {\n  this.handlers[action.type](action);\n}",
    )
    .unwrap();
    let project = fixture.open();
    let flow = || ExploreFlow {
        tokens: vec!["alpha".into(), "other".into()],
        named: vec![node.clone()],
        ..Default::default()
    };
    let top = ::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root());
    let unlisted = build_flow_narrative(&project, &top, &mut flow(), None, false, &|_| true).unwrap();
    let listed = build_flow_narrative(&project, &top, &mut flow(), None, true, &|_| true).unwrap();
    assert!(unlisted.contains("**Dynamic boundaries"));
    assert!(!unlisted.contains("or node"));
    assert!(listed.contains("explore or node on a candidate;"));
    assert_eq!(
        listed,
        unlisted.replace(
            "explore on a candidate",
            "explore or node on a candidate"
        )
    );
}
