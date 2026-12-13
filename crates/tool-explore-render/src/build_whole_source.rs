//! A small file ships whole only when its relevance earned it and the pending reservations can fund it.
use search::search::js_length;
use tool_explore_budget::{FileBudget, RenderContext, ALLOCATION_POLICY};
use tool_explore_notes::file_section_header;
use tool_explore_parts::{bare_section_text, dedupe_source_parts, wanted_from_nodes, BuiltSource};
use tool_explore_rank::ExploreFileGroup;
use tool_explore_session::ExploreLineRange;
use tool_explore_snapshot::FileSnapshot;
use tool_explore_source::{prove_emitted_ranges, SourceView};
pub(crate) fn build_whole_source(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    snapshot: &FileSnapshot,
    view: &SourceView<'_>,
    budget: &FileBudget,
    served: &[ExploreLineRange],
) -> Option<BuiltSource> {
    let a = &ALLOCATION_POLICY;
    let raw_size = js_length(&snapshot.text);
    let grace = budget.allowance
        + (a.whole_file_grace_max).min((budget.allowance as f64 * a.whole_file_grace_fraction).round() as usize);
    let buy = raw_size <= grace
        || (budget.reserved as f64 >= raw_size as f64 * a.whole_file_buy_fraction
            && raw_size <= budget.source_limit
            && raw_size <= budget.funded);
    if view.line_count() > if group.meta.central { 280 } else { 220 } || !buy {
        return None;
    }
    let body = snapshot.text.trim_end_matches('\n');
    let range = ExploreLineRange { start: 1, end: body.split('\n').count() as u32 };
    let full = view.render(range)?;
    let dd = dedupe_source_parts(view, &[full.clone()], served);
    let body = bare_section_text(&dd.parts);
    let mut symbols = Vec::new();
    for n in &group.nodes {
        let s = format!("{}({})", n.name, n.kind);
        if !symbols.contains(&s) {
            symbols.push(s);
        }
    }
    let shown = symbols.iter().take(ctx.budget.max_symbols_in_file_header).cloned().collect::<Vec<_>>();
    let mut suffix = shown.join(", ");
    if symbols.len() > shown.len() {
        suffix.push_str(&format!(", +{} more", symbols.len() - shown.len()));
    }
    let header = file_section_header(&group.path, &suffix);
    let language = group.nodes.first().map_or(0, |n| n.language.to_string().len());
    if js_length(&body) > budget.funded
        || js_length(&header) + 2 + js_length(&body) + language + 11 > budget.remaining_render
    {
        return None;
    }
    let mut wanted = wanted_from_nodes(ctx, group);
    for w in &mut wanted {
        w.end = w.end.min(range.end);
    }
    let full_proof_ranges = prove_emitted_ranges(view, std::slice::from_ref(&full));
    Some(BuiltSource {
        header,
        parts: dd.parts,
        body,
        covered: dd.covered,
        wanted,
        clipped: false,
        mode: "whole".into(),
        full_body: full.text,
        full_ranges: vec![full.range],
        full_proof_ranges,
    })
}
