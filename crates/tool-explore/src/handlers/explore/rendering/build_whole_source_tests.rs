// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use crate::explore::source::SourceView;
use ::tool_support::project::test_project::TestProject;
#[test]
fn a_small_whole_file_keeps_disk_indentation_and_cr() {
    let fixture = TestProject::with_rows("whole", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let text = "  alpha();\r\n\tbeta();\r\n";
    let snapshot = FileSnapshot {
        text: text.into(),
        fingerprint: "h".into(),
        stale: false,
    };
    let b = build_whole_source(
        &context(&project, &g, &flow),
        &group(vec![sym("alpha", 1, 2)]),
        &snapshot,
        &SourceView::new(text, true),
        &budget(),
        &[],
    )
    .unwrap();
    assert_eq!(b.body, "1\t  alpha();\r\n2\t\tbeta();\r");
    assert_eq!(b.full_proof_ranges[0].end, 2);
}
