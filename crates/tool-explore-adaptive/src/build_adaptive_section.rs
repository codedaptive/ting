//! Adaptive signatures use normalised whitespace; full and windowed body parts remain disk-exact.
use crate::build_adaptive_source;
use search::search::js_length;
use tool_explore_budget::{FileBudget, RenderContext};
use tool_explore_notes::file_section_header;
use tool_explore_parts::{dedupe_source_parts, wanted_from_nodes, BuiltSource};
use tool_explore_rank::ExploreFileGroup;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::{prove_emitted_ranges, SourceView};
pub fn build_adaptive_section(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    view: &SourceView<'_>,
    raw: &SourceView<'_>,
    budget: &FileBudget,
    served: &[ExploreLineRange],
) -> crate::AdaptiveDecision {
    use crate::AdaptiveDecision;
    let Some(selected) = build_adaptive_source(ctx, group, view, raw, budget) else {
        return AdaptiveDecision::NotApplicable;
    };
    if selected.parts.is_empty() {
        return AdaptiveDecision::NotApplicable;
    }
    let mut names = Vec::new();
    for n in &group.nodes {
        if !names.contains(&n.name) {
            names.push(n.name.clone());
        }
    }
    names.truncate(ctx.budget.max_symbols_in_file_header);
    let tag = if selected.focused {
        "focused (the methods you named in full, the rest as signatures — explore a signature by name for its body; do NOT Read)"
    } else {
        "skeleton (signatures only — explore a name for its full body; do NOT Read)"
    };
    let header = file_section_header(&group.path, &format!("{} · {tag}", names.join(", ")));
    let language = group.nodes.first().map_or(0, |n| n.language.to_string().len());
    let dd = dedupe_source_parts(view, &selected.parts, served);
    let mut parts = dd.parts;
    let mut trimmed = 0usize;
    let with_tail = |parts: &[tool_explore_source::SourcePart], extra: usize| {
        let mut lines = parts.iter().map(|p| p.text.clone()).collect::<Vec<_>>();
        let dropped = selected.dropped + extra;
        if dropped > 0 {
            lines.push(format!("… +{dropped} more (signatures elided)"));
        }
        lines.join("\n")
    };
    while parts.len() > 1
        && js_length(&header) + 2 + js_length(&with_tail(&parts, trimmed)) + language + 11
            > budget.remaining_render
    {
        let drop = parts.iter().rposition(|p| p.range.start == p.range.end).unwrap_or(parts.len() - 1);
        if parts[drop].range.start == parts[drop].range.end {
            trimmed += 1;
        }
        parts.remove(drop);
    }
    let body = if parts.is_empty() { String::new() } else { with_tail(&parts, trimmed) };
    if !parts.is_empty() && js_length(&header) + 2 + js_length(&body) + language + 11 > budget.remaining_render {
        return AdaptiveDecision::NoRoom;
    }
    AdaptiveDecision::Source(BuiltSource {
        header,
        parts,
        body,
        covered: dd.covered,
        wanted: wanted_from_nodes(ctx, group),
        clipped: true,
        mode: if selected.focused { "focused" } else { "skeleton" }.into(),
        full_body: with_tail(&selected.parts, 0),
        full_ranges: selected.parts.iter().map(|p| p.range).collect(),
        full_proof_ranges: prove_emitted_ranges(view, &selected.parts),
    })
}
