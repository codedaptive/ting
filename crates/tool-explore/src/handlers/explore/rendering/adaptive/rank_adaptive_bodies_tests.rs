// codechi:test rit
use super::super::explore_render_fixture_tests::{context, gather, sym};
use super::adaptive_fixture_tests::roles;
use super::*;
use crate::handlers::explore::flow::ExploreFlow;
use crate::handlers::explore::flow::FlowStep;
use ::tool_support::project::test_project::TestProject;
#[test]
fn exact_priority_precedes_spine_order_while_invalid_spans_are_not_bodies() {
    let fixture = TestProject::with_rows("adaptive-rank", &[], &[], &[], false);
    let project = fixture.open();
    let mut g = gather();
    g.exact_ids.insert("exact".into());
    let alpha = sym("alpha", 10, 14);
    let beta = sym("beta", 20, 24);
    let exact = sym("exact", 30, 34);
    let invalid = sym("invalid", 40, 39);
    let flow = ExploreFlow {
        chain: vec![
            FlowStep {
                node: beta.clone(),
                edge: None,
            },
            FlowStep {
                node: alpha.clone(),
                edge: None,
            },
        ],
        ..Default::default()
    };
    let ctx = context(&project, &g, &flow);
    let roles = roles(&["alpha", "beta"], &["alpha", "beta"], false, true);
    let bodies = rank_adaptive_bodies(&ctx, &roles, &[&alpha, &beta, &exact, &invalid]);
    assert_eq!(
        bodies
            .iter()
            .map(|b| b.node.id.as_str())
            .collect::<Vec<_>>(),
        ["exact", "beta", "alpha"]
    );
}
