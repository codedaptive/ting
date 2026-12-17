// codechi:test rit
use super::super::explore_render_fixture_tests::{budget, context, gather, group, sym};
use super::adaptive_fixture_tests::roles;
use super::*;
use crate::explore::source::SourceView;
use crate::handlers::explore::flow::ExploreFlow;
use ::tool_support::project::test_project::TestProject;
#[test]
fn the_spine_exception_requires_both_an_oversize_body_and_a_unique_off_spine_callable() {
    let fixture = TestProject::with_rows("adaptive-god", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let mut flow = ExploreFlow::default();
    flow.unique_ids.insert("other".into());
    let ctx = context(&project, &g, &flow);
    let family = group(vec![sym("alpha", 1, 90), sym("other", 100, 110)]);
    let text = "  substantial_body_call();\r\n".repeat(200);
    let raw = SourceView::new(&text, false);
    let roles = roles(&["alpha"], &[], false, false);
    let mut b = budget();
    b.allowance = 50;
    assert!(is_oversize_spine_file(
        &ctx, &family, &raw, &b, &roles, true
    ));
    assert!(!is_oversize_spine_file(
        &ctx, &family, &raw, &b, &roles, false
    ));
    b.allowance = 10_000;
    assert!(!is_oversize_spine_file(
        &ctx, &family, &raw, &b, &roles, true
    ));
    let only_spine = group(vec![sym("alpha", 1, 90)]);
    b.allowance = 50;
    assert!(!is_oversize_spine_file(
        &ctx,
        &only_spine,
        &raw,
        &b,
        &roles,
        true
    ));
}
