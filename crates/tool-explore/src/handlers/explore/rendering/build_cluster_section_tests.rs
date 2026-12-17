// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_a_final_section_cap_drops_source_without_claiming_its_ranges() {
    let fixture = TestProject::with_rows("cluster-cap", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let mut cap = budget();
    cap.remaining_render = 1;
    let text = "  alpha();\n".repeat(100);
    assert!(build_cluster_section(
        &context(&project, &g, &flow),
        &group(vec![sym("alpha", 1, 50)]),
        &text,
        &cap,
        vec![]
    )
    .is_none());
}
