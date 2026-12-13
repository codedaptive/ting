//! Every render path uses one snapshot and one proof-gated source-accounting step.
use crate::{build_whole_source, finish_file_section};
use tool_explore_adaptive::build_adaptive_section;
use tool_explore_budget::{FileBudget, FileSection, RenderContext};
use tool_explore_clusters::build_cluster_section;
use tool_explore_dedup::served_ranges_for_file;
use tool_explore_notes::file_section_header;
use tool_explore_rank::ExploreFileGroup;
use tool_explore_snapshot::read_explore_file;
use tool_explore_source::SourceView;
/// The section of `group`'s file: for a file stale on disk (`FileSnapshot::stale`), its header alone, its source left
/// out, and the answer lists it as stale at its end. That is SPEC-codegraph-server rule 55's fallback (no disk lines
/// beside the index's older relationships), used when the answer-level catch-up (`explore_parts`) did not bring the
/// file level within its bound. Otherwise its adaptive, whole-file or cluster source, the first that applies.
pub(crate) fn prepare_file_section(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    budget: &FileBudget,
) -> Result<Option<FileSection>, String> {
    let snapshot = read_explore_file(ctx.project, &group.path)?;
    if snapshot.stale {
        return Ok(Some(stale_omitted_section(group, snapshot.fingerprint)));
    }
    let view = SourceView::new(&snapshot.text, ctx.numbered);
    let raw = SourceView::new(&snapshot.text, false);
    let served =
        if ctx.dedup { served_ranges_for_file(ctx.prior, &group.path, &snapshot.fingerprint) } else { Vec::new() };
    match build_adaptive_section(ctx, group, &view, &raw, budget, &served) {
        tool_explore_adaptive::AdaptiveDecision::Source(built) => {
            return Ok(Some(finish_file_section(group, &snapshot, &view, &raw, built)))
        }
        tool_explore_adaptive::AdaptiveDecision::NoRoom => return Ok(None),
        tool_explore_adaptive::AdaptiveDecision::NotApplicable => {}
    }
    if let Some(built) = build_whole_source(ctx, group, &snapshot, &view, budget, &served) {
        return Ok(Some(finish_file_section(group, &snapshot, &view, &raw, built)));
    }
    Ok(build_cluster_section(ctx, group, &snapshot.text, budget, served)
        .map(|built| finish_file_section(group, &snapshot, &view, &raw, built)))
}

/// A stale file's section: a header saying its source is omitted, no body and no source ranges.
fn stale_omitted_section(group: &ExploreFileGroup, fingerprint: String) -> FileSection {
    let header = file_section_header(&group.path, "⚠ changed on disk after the last index sync — source omitted (indexed line ranges no longer match, so a slice could show the wrong code). Read this file directly for current content; the change is picked up on that project's next index sync.");
    FileSection {
        path: group.path.clone(),
        header,
        language: String::new(),
        body: String::new(),
        pointer: String::new(),
        ranges: Vec::new(),
        covered: Vec::new(),
        fingerprint,
        wanted: Vec::new(),
        clipped: true,
        mode: "stale-omitted".into(),
        full_body: String::new(),
        full_ranges: Vec::new(),
        full_proof_ranges: Vec::new(),
        delivered_ranges: Vec::new(),
        dedup_saved_chars: 0,
    }
}
