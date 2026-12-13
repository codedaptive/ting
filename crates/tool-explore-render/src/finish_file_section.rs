//! A fold discards its unserved remainder from both completeness and history; pointers retain only proof.
use search::search::js_length;
use tool_explore_budget::FileSection;
use tool_explore_dedup::{format_back_reference, merge_ranges, symbols_in_spans};
use tool_explore_parts::BuiltSource;
use tool_explore_rank::ExploreFileGroup;
use tool_explore_snapshot::FileSnapshot;
use tool_explore_source::{prove_emitted_ranges, rendered_span_cost, SourceView};
pub(crate) fn finish_file_section(
    group: &ExploreFileGroup,
    snapshot: &FileSnapshot,
    view: &SourceView<'_>,
    raw: &SourceView<'_>,
    built: BuiltSource,
) -> FileSection {
    let folded = !built.covered.is_empty() && js_length(&built.body) < 160;
    let body = if folded { String::new() } else { built.body };
    let delivered_ranges =
        if body.is_empty() { Vec::new() } else { built.parts.iter().map(|p| p.range).collect() };
    let ranges = if body.is_empty() { Vec::new() } else { prove_emitted_ranges(view, &built.parts) };
    let covered = merge_ranges(&built.covered);
    let pointer = if covered.is_empty() {
        String::new()
    } else {
        format_back_reference(&group.path, &covered, &symbols_in_spans(&group.nodes, &covered), !body.is_empty())
    };
    let saved = covered.iter().map(|r| rendered_span_cost(raw, r.start, r.end)).sum();
    FileSection {
        path: group.path.clone(),
        header: built.header,
        language: group.nodes.first().map_or(String::new(), |n| n.language.to_string()),
        body,
        pointer,
        ranges,
        covered,
        fingerprint: snapshot.fingerprint.clone(),
        wanted: built.wanted,
        clipped: built.clipped,
        mode: built.mode,
        full_body: built.full_body,
        full_ranges: built.full_ranges,
        full_proof_ranges: built.full_proof_ranges,
        delivered_ranges,
        dedup_saved_chars: saved,
    }
}
