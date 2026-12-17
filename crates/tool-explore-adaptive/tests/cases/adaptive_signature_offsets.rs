use graph_reader::contracts::rows::{edge, t_node};
use explore_render_fixtures::*;
use shared_model::{EdgeKind, Node, NodeKind};
use tool_explore_adaptive::*;
use tool_explore_flow::{ExploreFlow, FlowStep};
use tool_explore_source::{prove_emitted_ranges, SourceView};
#[test]
fn name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven() {
    let symbol = |name, kind, path: &str, start_line, end_line| Node {
        file_path: path.into(), start_line, end_line, ..t_node(name, kind)
    };
    let child = symbol("Child", NodeKind::Class, "a.ts", 1, 10);
    let base = symbol("Base", NodeKind::Class, "a.ts", 1, 2);
    let a = symbol("A", NodeKind::Class, "other.ts", 1, 2);
    let b = symbol("B", NodeKind::Class, "other.ts", 3, 4);
    let run = symbol("run", NodeKind::Method, "a.ts", 2, 5);
    let stop = symbol("stop", NodeKind::Method, "a.ts", 6, 10);
    let project = project_fake::FakeProject::with_rows(
        "offsets",
        &graph_data::StoreBatch {
            nodes: &[child.clone(), base, a.clone(), b, run.clone(), stop.clone()],
            edges: &[
                edge("Child", "Base", EdgeKind::Extends, Some(2)),
                edge("A", "Base", EdgeKind::Extends, Some(2)),
                edge("B", "Base", EdgeKind::Extends, Some(2)),
            ],
            ..Default::default()
        },
    ).unwrap();
    let g = gather();
    let flow = ExploreFlow { chain: vec![FlowStep { node: a, edge: None }], ..Default::default() };
    let text = "class Child {\n  @a\n  @b\n  run() {\n  }\n  @a\n  @b\n  @c\n  stop() {\n  }";
    let view = SourceView::new(text, true);
    let AdaptiveDecision::Source(out) = build_adaptive_section(
        &context(&project, &g, &flow),
        &group(vec![child, run, stop]),
        &view,
        &SourceView::new(text, false),
        &budget(),
        &[],
    ) else {
        panic!("expected an adaptive section")
    };
    assert_eq!(
        out.parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(),
        ["1\tclass Child {", "4\trun() {", "9\tstop() {"]
    );
    assert_eq!(prove_emitted_ranges(&view, &out.parts).len(), 1);
}
