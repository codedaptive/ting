// codechi:test rit
use super::super::explore_render_fixture_tests::{context, gather, sym};
use super::*;
use crate::explore::source::rendered_span_cost;
use crate::explore::source::SourceView;
use crate::handlers::explore::flow::ExploreFlow;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_protected_bodies_are_paid_before_incidental_bodies_and_the_first_body_is_never_empty() {
    let fixture = TestProject::with_rows("adaptive-fund", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let text = "  body();\r\n".repeat(120);
    let view = SourceView::new(&text, true);
    let exact = sym("exact", 1, 8);
    let unique = sym("unique", 80, 120);
    let ranked = [
        AdaptiveBody {
            node: &exact,
            priority: 0,
            spine_order: 0,
        },
        AdaptiveBody {
            node: &unique,
            priority: 3,
            spine_order: usize::MAX,
        },
    ];
    let selected = select_adaptive_bodies(&ctx, &view, &ranked, 150);
    assert!(selected.ids.contains("exact"));
    assert!(!selected.ids.contains("unique"));
    assert!(selected.windows.is_empty());
    assert_eq!(selected.chars, rendered_span_cost(&view, 1, 8));
    let fallback = select_adaptive_bodies(&ctx, &view, &ranked[1..], 0);
    assert!(fallback.ids.contains("unique"));
    assert!(fallback.chars > 0);
}
#[test]
fn rit_a_deferred_spine_keeps_whole_line_windows_around_its_next_hop() {
    let fixture = TestProject::with_rows("adaptive-windows", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let mut flow = ExploreFlow::default();
    flow.call_sites.insert("alpha".into(), 200);
    let ctx = context(&project, &g, &flow);
    let text = "  long_repeated_body_call();\r\n".repeat(300);
    let view = SourceView::new(&text, true);
    let node = sym("alpha", 1, 300);
    let selected = select_adaptive_bodies(
        &ctx,
        &view,
        &[AdaptiveBody {
            node: &node,
            priority: 0,
            spine_order: 0,
        }],
        2000,
    );
    assert!(selected.ids.is_empty());
    let spans = &selected.windows["alpha"];
    assert!(spans.iter().any(|r| r.start <= 200 && r.end >= 200));
    assert_eq!(
        selected.chars,
        spans
            .iter()
            .map(|r| rendered_span_cost(&view, r.start, r.end))
            .sum::<usize>()
    );
}
