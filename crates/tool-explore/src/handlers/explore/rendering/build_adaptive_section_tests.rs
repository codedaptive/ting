// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use crate::explore::source::SourceView;
use ::tool_support::project::test_project::TestProject;
#[test]
fn no_named_flow_does_not_select_an_adaptive_section() {
    let fixture = TestProject::with_rows("adaptive-section", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    assert!(matches!(
        build_adaptive_section(
            &context(&project, &g, &flow),
            &group(vec![]),
            &SourceView::new("a", true),
            &SourceView::new("a", false),
            &budget(),
            &[]
        ),
        AdaptiveDecision::NotApplicable
    ));
}
