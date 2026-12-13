use crate::explore_render_fixture_tests::*;
use tool_explore_clusters::build_cluster_section;
use tool_explore_flow::ExploreFlow;
use tool_explore_session::ExploreLineRange;
use tool_support_project::test_project::TestProject;
#[test]
fn a_covered_body_becomes_a_reference_and_a_short_span_stays_verbatim() {
    let fixture = TestProject::new("cluster-source", &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let file = group(vec![sym("alpha", 1, 10)]);
    let text = "  alpha();\r\n".repeat(10).trim_end_matches('\n').to_string();
    let build = |end| {
        build_cluster_section(&ctx, &file, &text, &budget(), vec![ExploreLineRange { start: 1, end }]).unwrap()
    };
    let long = build(10);
    assert!(long.parts.is_empty());
    assert_eq!(long.covered, [ExploreLineRange { start: 1, end: 10 }]);
    let short = build(2);
    assert!(short.covered.is_empty());
    assert!(short.body.contains("1\t  alpha();\r"));
}
