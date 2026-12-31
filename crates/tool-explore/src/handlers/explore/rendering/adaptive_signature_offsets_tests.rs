// codechi:test rit
use super::super::flow::{ExploreFlow, FlowStep};
use super::explore_render_fixture_tests::*;
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use crate::explore::source::prove_emitted_ranges;
use crate::explore::source::SourceView;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven() {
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
    let fixture = TestProject::with_rows(
        "offsets",
        &[child.clone(), base, a.clone(), b, run.clone(), stop.clone()],
        &[
            edge("Child", "Base", EdgeKind::Extends),
            edge("A", "Base", EdgeKind::Extends),
            edge("B", "Base", EdgeKind::Extends),
        ],
        &[],
        false,
    );
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow {
        chain: vec![FlowStep {
            node: a,
            edge: None,
        }],
        ..Default::default()
    };
    let text = "class Child {\n  @a\n  @b\n  run() {\n  }\n  @a\n  @b\n  @c\n  stop() {\n  }";
    let view = SourceView::new(text, true);
    let out = build_adaptive_source(
        &context(&project, &g, &flow),
        &group(vec![child, run, stop]),
        &view,
        &SourceView::new(text, false),
        &budget(),
    )
    .unwrap();
    assert_eq!(
        out.parts
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>(),
        ["1\tclass Child {", "4\trun() {", "9\tstop() {"]
    );
    assert_eq!(prove_emitted_ranges(&view, &out.parts).len(), 1);
}
