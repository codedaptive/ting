// codechi:test rit
use super::super::flow::{ExploreFlow, FlowStep};
use super::explore_render_fixture_tests::*;
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_a_large_spine_body_is_windowed_only_when_the_next_hop_is_inside_it() {
    let n = sym("alpha", 1, 300);
    let fixture = TestProject::with_rows("cluster-plan", &[n.clone()], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let mut flow = ExploreFlow {
        chain: vec![FlowStep {
            node: n.clone(),
            edge: None,
        }],
        ..Default::default()
    };
    flow.call_sites.insert(n.id.clone(), 250);
    let text = "line\n".repeat(400);
    let p = build_cluster_plan(
        &context(&project, &g, &flow),
        &group(vec![n]),
        &text,
        vec![],
    );
    assert_eq!(p.oversize.len(), 1);
    assert_eq!(p.oversize[0].spine_call_line, Some(250));
}
