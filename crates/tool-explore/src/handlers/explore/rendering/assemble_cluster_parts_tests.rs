// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_assembly_keeps_parts_and_proven_back_references_separate() {
    let fixture = TestProject::with_rows("assemble", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let p = plan("  alpha();\r\n", vec![range(1, 1, 10.0)]);
    let part = p
        .view
        .render(crate::explore::session::ExploreLineRange { start: 1, end: 1 })
        .unwrap();
    let (_, body, parts, covered) = assemble_cluster_parts(
        &context(&project, &g, &flow),
        &p,
        &[(
            0,
            ClusterRender {
                parts: vec![part.clone()],
                covered: vec![],
                shrunk: false,
            },
        )],
        1000,
        None,
    );
    assert_eq!(body, part.text);
    assert_eq!(parts, [part]);
    assert!(covered.is_empty());
}
