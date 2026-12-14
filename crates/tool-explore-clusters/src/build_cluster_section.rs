//! Pick protected clusters before source-order emission, trimming the weakest selection rather than whole files.
use crate::{
    assemble_cluster_parts, build_cluster_plan, cluster_focus_lines, note_cut_bodies, render_cluster,
    section_ranges_of, select_source_clusters,
};
use search_text::js_length;
use tool_explore_budget::{
    overrun_header_limit, section_cost, section_overhead, FileBudget, RenderContext, ALLOCATION_POLICY,
};
use tool_explore_notes::ExploreWantedSpan;
use tool_explore_parts::BuiltSource;
use tool_explore_rank::ExploreFileGroup;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::prove_emitted_ranges;
pub fn build_cluster_section(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    content: &str,
    budget: &FileBudget,
    served: Vec<ExploreLineRange>,
) -> Option<BuiltSource> {
    let plan = build_cluster_plan(ctx, group, content, served);
    if plan.clusters.is_empty() {
        return None;
    }
    let mut selected = select_source_clusters(&plan, budget);
    let projected =
        selected.iter().map(|(_, r)| js_length(&tool_explore_parts::bare_section_text(&r.parts))).sum::<usize>()
            + selected.len().saturating_sub(1) * tool_explore_source::BARE_GAP_MARKER.len();
    let gap_budget = budget.allowance.min(budget.funded).max(projected);
    let language = group.nodes.first().map_or(0, |n| n.language.to_string().len());
    let remaining = budget.remaining_render;
    let mut assembled = assemble_cluster_parts(ctx, &plan, &selected, gap_budget, None);
    // An overrun is paid first from the header: it lists fewer names, down to the length the file was funded for.
    let header_limit =
        overrun_header_limit(&assembled.0, &assembled.1, language, remaining, || section_overhead(ctx.budget, group));
    if header_limit.is_some() {
        assembled = assemble_cluster_parts(ctx, &plan, &selected, gap_budget, header_limit);
    }
    let mut reshrunk = std::collections::HashSet::new();
    let mut rank = selected.iter().map(|(i, _)| *i).collect::<Vec<_>>();
    rank.sort_by(|&i, &j| {
        let (a, b) = (&plan.clusters[i], &plan.clusters[j]);
        b.max_importance.total_cmp(&a.max_importance).then(b.score.total_cmp(&a.score))
    });
    while selected.len() > 1 && section_cost(&assembled.0, &assembled.1, language) > remaining {
        let Some(&weakest) = rank.iter().rev().find(|i| selected.iter().any(|(k, _)| k == *i)) else {
            break;
        };
        let Some(at) = selected.iter().position(|(i, _)| *i == weakest) else {
            break;
        };
        let current = js_length(&tool_explore_parts::bare_section_text(&selected[at].1.parts));
        let over = section_cost(&assembled.0, &assembled.1, language) - remaining;
        let room = current.saturating_sub(over);
        let mut reduced = false;
        if room >= ALLOCATION_POLICY.min_chars && reshrunk.insert(weakest) {
            let next = render_cluster(&plan, &plan.clusters[weakest], room, room, None);
            let size = js_length(&tool_explore_parts::bare_section_text(&next.parts));
            if size > 0 && size < current {
                selected[at].1 = next;
                reduced = true;
            }
        }
        if !reduced {
            selected.remove(at);
        }
        assembled = assemble_cluster_parts(ctx, &plan, &selected, gap_budget, header_limit);
    }
    if selected.len() == 1 && section_cost(&assembled.0, &assembled.1, language) > remaining {
        let i = selected[0].0;
        let room = remaining.saturating_sub(js_length(&assembled.0) + 2 + language + 11);
        let mut next = render_cluster(&plan, &plan.clusters[i], room, room, None);
        let focus = cluster_focus_lines(&plan, &plan.clusters[i]);
        while next.parts.len() > 1 && js_length(&tool_explore_parts::bare_section_text(&next.parts)) > room {
            let drop = next
                .parts
                .iter()
                .rposition(|p| !focus.iter().any(|&line| line >= p.range.start && line <= p.range.end))
                .unwrap_or(next.parts.len() - 1);
            next.parts.remove(drop);
            next.parts = note_cut_bodies(&plan, &next.parts, &next.parts, &plan.clusters[i], &focus);
            next.shrunk = true;
        }
        selected[0].1 = next;
        // The header measured before this re-render is kept; it is not rebuilt from the shrunk parts, as in the fork.
        let kept = std::mem::take(&mut assembled.0);
        assembled = assemble_cluster_parts(ctx, &plan, &selected, gap_budget, header_limit);
        assembled.0 = kept;
    }
    if section_cost(&assembled.0, &assembled.1, language) > remaining {
        return None;
    }
    let (header, body, parts, covered) = assembled;
    let clipped = selected.len() < plan.clusters.len() || selected.iter().any(|(_, r)| r.shrunk);
    let full_parts = if body.is_empty() {
        selected
            .iter()
            .flat_map(|(i, _)| section_ranges_of(&plan, plan.clusters[*i].start, plan.clusters[*i].end))
            .filter_map(|r| plan.view.render(r))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let wanted = plan
        .ranges
        .iter()
        .map(|r| ExploreWantedSpan {
            name: r.name.clone(),
            kind: r.kind.clone(),
            start: r.start,
            end: r.end,
            importance: r.importance,
            spine: r.spine,
            qualified_name: r.qualified_name.clone(),
        })
        .collect();
    Some(BuiltSource {
        header,
        parts,
        body,
        covered,
        wanted,
        clipped,
        mode: "clusters".into(),
        full_body: tool_explore_parts::bare_section_text(&full_parts),
        full_ranges: full_parts.iter().map(|p| p.range).collect(),
        full_proof_ranges: prove_emitted_ranges(&plan.view, &full_parts),
    })
}
