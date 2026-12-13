//! Whole members are chosen by query importance before any body is reduced to a source window.
const GAP: usize = tool_explore_source::BARE_GAP_MARKER.len();
use crate::{
    parts_of_members, rendered_members_cost, spine_window_of, ClusterPlan, ExploreCluster, ExploreRange,
    EXACT_IMPORTANCE,
};
use tool_explore_budget::ALLOCATION_POLICY;
use tool_explore_parts::{bare_section_text, dedupe_source_parts};
use tool_explore_source::rendered_span_cost;
pub(crate) fn shrink_cluster(
    plan: &ClusterPlan<'_>,
    c: &ExploreCluster,
    cap: usize,
    incidental_cap: Option<usize>,
) -> Option<Vec<tool_explore_source::SourcePart>> {
    if c.members.len() < 2 {
        return None;
    }
    let protected = |r: &ExploreRange| r.importance >= 9.0 || r.spine;
    let guarded = incidental_cap.is_some();
    let mut ranked = c.members.iter().collect::<Vec<_>>();
    ranked.sort_by(|a, b| {
        (if guarded { protected(b).cmp(&protected(a)) } else { std::cmp::Ordering::Equal })
            .then((b.importance >= EXACT_IMPORTANCE).cmp(&(a.importance >= EXACT_IMPORTANCE)))
            .then(b.spine.cmp(&a.spine))
            .then(b.importance.total_cmp(&a.importance))
            .then(b.named.cmp(&a.named))
            .then((a.end - a.start).cmp(&(b.end - b.start)))
            .then(a.start.cmp(&b.start))
    });
    let mut keep: Vec<ExploreRange> = Vec::new();
    if c.max_importance >= EXACT_IMPORTANCE {
        for r in ranked {
            let limit = if guarded && !protected(r) { cap.min(incidental_cap.unwrap_or(cap)) } else { cap };
            let mut next = keep.clone();
            next.push(r.clone());
            if !keep.is_empty() && rendered_members_cost(plan, &next) > limit {
                continue;
            }
            keep = next;
        }
    } else {
        let mut kept = 0usize;
        let mut rendered = None;
        let asked = plan.pinned && !guarded && !c.members.iter().any(protected);
        let mut dropped = None;
        for r in ranked {
            let oversize = plan.oversize.iter().any(|g| g.start == r.start && g.end == r.end && g.name == r.name);
            let size = if oversize {
                spine_window_of(r).iter().map(|w| rendered_span_cost(&plan.raw_view, w.start, w.end)).sum()
            } else {
                rendered_span_cost(&plan.raw_view, r.start, r.end)
            };
            let size = size + GAP;
            if !keep.is_empty() && kept.saturating_add(size) > cap {
                if dropped.is_none() && (r.named || (asked && r.definition)) {
                    dropped = Some(r.clone());
                }
                continue;
            }
            if guarded && !keep.is_empty() && !protected(r) {
                let current = *rendered.get_or_insert_with(|| {
                    ::search::search::js_length(&bare_section_text(
                        &dedupe_source_parts(&plan.view, &parts_of_members(plan, &keep), &plan.served).parts,
                    ))
                });
                let cost = rendered_span_cost(
                    &plan.view,
                    r.start.saturating_sub(3).max(1),
                    r.end.saturating_add(3).min(plan.view.line_count()),
                ) + 1
                    + GAP;
                if current.saturating_add(cost) > incidental_cap.unwrap_or(0) {
                    continue;
                }
                rendered = Some(current + cost);
            }
            keep.push(r.clone());
            kept += size;
        }
        if let Some(r) = dropped {
            if ::search::search::js_length(&bare_section_text(
                &dedupe_source_parts(&plan.view, &parts_of_members(plan, &keep), &plan.served).parts,
            )) < ALLOCATION_POLICY.min_chars
            {
                keep.push(r);
            }
        }
    }
    if keep.len() == c.members.len() {
        None
    } else {
        Some(parts_of_members(plan, &keep))
    }
}
