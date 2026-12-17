// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use ::shared::EdgeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_call_sites_into_other_named_symbols_are_body_focus_not_self_calls() {
    let a = sym("alpha", 1, 20);
    let b = sym("beta", 30, 40);
    let fixture = TestProject::with_rows(
        "body-focus",
        &[a.clone(), b.clone()],
        &[
            edge("alpha", "beta", EdgeKind::Calls),
            edge("alpha", "alpha", EdgeKind::Calls),
        ],
        &[],
        false,
    );
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow {
        named: vec![b],
        ..Default::default()
    };
    assert_eq!(body_focus_lines(&context(&project, &g, &flow), &a), [2]);
}
