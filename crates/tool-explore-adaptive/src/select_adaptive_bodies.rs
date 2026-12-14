//! Fund protected whole bodies first, then their windows, before spending any remainder on lower priorities.
use crate::{AdaptiveBodies, AdaptiveBody};
use shared_model::Node;
use tool_explore_budget::{RenderContext, ALLOCATION_POLICY};
use tool_explore_parts::body_focus_lines;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::{rendered_span_cost, window_to_ceiling, SourceView};
pub(crate) fn select_adaptive_bodies(
    ctx: &RenderContext<'_>,
    view: &SourceView<'_>,
    ranked: &[AdaptiveBody<'_>],
    cap: usize,
) -> AdaptiveBodies {
    let mut bodies = AdaptiveBodies::default();
    let mut deferred = Vec::new();
    for body in ranked.iter().filter(|body| body.priority <= 1) {
        let node = body.node;
        let size = rendered_span_cost(view, node.start_line, node.end_line);
        if bodies.chars.saturating_add(size) <= cap {
            bodies.ids.insert(node.id.clone());
            bodies.chars += size;
        } else {
            deferred.push(node);
        }
    }
    window_deferred(ctx, view, &deferred, cap, &mut bodies);
    fund_incidental(view, ranked, cap, &mut bodies);
    bodies
}
fn has_source(bodies: &AdaptiveBodies) -> bool {
    !bodies.ids.is_empty() || !bodies.windows.is_empty()
}
fn window_deferred(
    ctx: &RenderContext<'_>,
    view: &SourceView<'_>,
    deferred: &[&Node],
    cap: usize,
    bodies: &mut AdaptiveBodies,
) {
    for &node in deferred {
        let room = cap.saturating_sub(bodies.chars);
        if room < ALLOCATION_POLICY.min_chars && has_source(bodies) {
            continue;
        }
        let Some(part) = view.render(ExploreLineRange { start: node.start_line, end: node.end_line }) else {
            continue;
        };
        let parts = window_to_ceiling(view, &[part], room, &body_focus_lines(ctx, node));
        if parts.is_empty() {
            continue;
        }
        let spans = parts.into_iter().map(|part| part.range).collect::<Vec<_>>();
        bodies.chars += spans.iter().map(|span| rendered_span_cost(view, span.start, span.end)).sum::<usize>();
        bodies.windows.insert(node.id.clone(), spans);
    }
}
fn fund_incidental(view: &SourceView<'_>, ranked: &[AdaptiveBody<'_>], cap: usize, bodies: &mut AdaptiveBodies) {
    for body in ranked.iter().filter(|body| body.priority > 1) {
        let node = body.node;
        let size = rendered_span_cost(view, node.start_line, node.end_line);
        if bodies.chars.saturating_add(size) > cap && has_source(bodies) {
            continue;
        }
        bodies.ids.insert(node.id.clone());
        bodies.chars += size;
    }
}
