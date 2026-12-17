use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::{edge, t_node};
use explore_render_fixtures::*;
use shared_model::EdgeKind;
use tool_explore_flow::ExploreFlow;
use tool_explore_parts::*;
#[test]
fn call_sites_into_other_named_symbols_are_body_focus_not_self_calls() {
    let a = Node { file_path: "a.ts".into(), end_line: 20, ..t_node("alpha", NodeKind::Function) };
    let b = Node { file_path: "a.ts".into(), start_line: 30, end_line: 40, ..t_node("beta", NodeKind::Function) };
    let project = project_fake::FakeProject::with_rows(
        "body-focus",
        &graph_data::StoreBatch {
            nodes: &[a.clone(), b.clone()],
            edges: &[edge("alpha", "beta", EdgeKind::Calls, Some(2)), edge("alpha", "alpha", EdgeKind::Calls, Some(2))],
            ..Default::default()
        },
    ).unwrap();
    let g = gather();
    let flow = ExploreFlow { named: vec![b], ..Default::default() };
    assert_eq!(body_focus_lines(&context(&project, &g, &flow), &a), [2]);
}
