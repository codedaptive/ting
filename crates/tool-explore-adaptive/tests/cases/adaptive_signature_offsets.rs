use crate::explore_render_fixture_tests::*;
use shared::{EdgeKind, NodeKind};
use tool_explore_adaptive::*;
use tool_explore_flow::{ExploreFlow, FlowStep};
use tool_explore_source::{prove_emitted_ranges, SourceView};
#[test]
fn name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven() {
    let mut child = sym("Child", 1, 10);
    child.kind = NodeKind::Class;
    let mut base = sym("Base", 1, 2);
    base.kind = NodeKind::Class;
    let mut a = sym("A", 1, 2);
    a.kind = NodeKind::Class;
    a.file_path = "other.ts".into();
    let mut b = sym("B", 3, 4);
    b.kind = NodeKind::Class;
    b.file_path = "other.ts".into();
    let mut run = sym("run", 2, 5);
    run.kind = NodeKind::Method;
    let mut stop = sym("stop", 6, 10);
    stop.kind = NodeKind::Method;
    let project = project_fake::FakeProject::with_rows(
        "offsets",
        &graph_api::StoreBatch {
            nodes: &[child.clone(), base, a.clone(), b, run.clone(), stop.clone()],
            edges: &[
                edge("Child", "Base", EdgeKind::Extends),
                edge("A", "Base", EdgeKind::Extends),
                edge("B", "Base", EdgeKind::Extends),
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
