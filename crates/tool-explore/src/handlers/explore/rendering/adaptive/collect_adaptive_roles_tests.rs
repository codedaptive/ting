// codechi:test rit
use super::super::explore_render_fixture_tests::{context, edge, gather, group, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use crate::handlers::explore::flow::ExploreFlow;
use crate::handlers::explore::flow::FlowStep;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_indexed_family_facts_and_flow_identities_remain_distinct() {
    let mut base = sym("Base", 1, 10);
    base.kind = NodeKind::Interface;
    let mut child = sym("Child", 1, 10);
    child.kind = NodeKind::Class;
    let a = sym("OtherA", 1, 10);
    let b = sym("OtherB", 1, 10);
    let edges = [
        edge("Child", "Base", EdgeKind::Implements),
        edge("OtherA", "Base", EdgeKind::Implements),
        edge("OtherB", "Base", EdgeKind::Implements),
    ];
    let fixture = TestProject::with_rows(
        "adaptive-roles",
        &[base.clone(), child.clone(), a, b],
        &edges,
        &[],
        false,
    );
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow {
        chain: vec![FlowStep {
            node: child.clone(),
            edge: None,
        }],
        named: vec![base.clone()],
        ..Default::default()
    };
    let ctx = context(&project, &g, &flow);
    let root = collect_adaptive_roles(&ctx, &group(vec![base]));
    assert!(root.defines);
    assert!(!root.sibling);
    assert!(root.spine.contains("Child"));
    assert!(root.named.contains("Base"));
    let sibling = collect_adaptive_roles(&ctx, &group(vec![child]));
    assert!(!sibling.defines);
    assert!(sibling.sibling);
}
