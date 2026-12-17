// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use ::shared::NodeKind;
use crate::explore::source::SourceView;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_a_file_envelope_cannot_swallow_an_exact_body_or_explicit_anchor() {
    let mut envelope = sym("Class", 1, 100);
    envelope.kind = NodeKind::Class;
    let exact = sym("alpha", 30, 40);
    let fixture = TestProject::with_rows("plan", &[exact.clone()], &[], &[], false);
    let project = fixture.open();
    let mut g = gather();
    g.exact_ids.insert(exact.id.clone());
    g.anchor_spans.insert(
        "a.ts".into(),
        vec![crate::explore::session::ExploreLineRange { start: 70, end: 72 }],
    );
    let flow = ExploreFlow::default();
    let text = "line\n".repeat(100);
    let ranges = plan_file_ranges(
        &context(&project, &g, &flow),
        &group(vec![envelope]),
        &SourceView::new(&text, true),
    );
    assert!(!ranges.iter().any(|r| r.name == "Class"));
    assert!(ranges
        .iter()
        .any(|r| r.name == "alpha" && r.importance == EXACT_IMPORTANCE));
    assert!(ranges
        .iter()
        .any(|r| r.start == 70 && r.end == 72 && r.importance == EXACT_IMPORTANCE));
}
