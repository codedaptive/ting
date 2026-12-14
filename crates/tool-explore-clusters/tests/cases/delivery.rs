use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::t_node;
use explore_render_fixtures::*;
use tool_explore_clusters::build_cluster_section;
use tool_explore_flow::ExploreFlow;
use tool_explore_session::ExploreLineRange;
#[test]
fn a_covered_body_becomes_a_reference_and_a_short_span_stays_verbatim() {
    let project = project_fake::FakeProject::new("/fixture");
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let file = group(vec![Node { file_path: "a.ts".into(), end_line: 10, ..t_node("alpha", NodeKind::Function) }]);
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
