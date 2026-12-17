// codechi:test rit
use super::super::explore_render_fixture_tests::{budget, context, gather, group, sym};
use super::*;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourceView;
use crate::handlers::explore::flow::ExploreFlow;
use crate::handlers::explore::flow::FlowStep;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_explicit_anchors_and_disabled_adaptation_bypass_even_an_oversize_spine_file() {
    let fixture = TestProject::with_rows("adaptive-admission", &[], &[], &[], false);
    let project = fixture.open();
    let mut g = gather();
    let n = sym("alpha", 1, 90);
    let family = group(vec![n.clone(), sym("other", 100, 110)]);
    let mut flow = ExploreFlow {
        chain: vec![FlowStep {
            node: n,
            edge: None,
        }],
        ..Default::default()
    };
    flow.unique_ids.insert("other".into());
    let text = "  substantial_body_call();\n".repeat(200);
    let raw = SourceView::new(&text, false);
    let mut b = budget();
    b.allowance = 50;
    assert!(adaptive_eligible(&context(&project, &g, &flow), &family, &raw, &b).is_some());
    let mut off = context(&project, &g, &flow);
    off.adaptive = false;
    assert!(adaptive_eligible(&off, &family, &raw, &b).is_none());
    g.anchor_spans
        .insert("a.ts".into(), vec![ExploreLineRange { start: 2, end: 2 }]);
    assert!(adaptive_eligible(&context(&project, &g, &flow), &family, &raw, &b).is_none());
}
