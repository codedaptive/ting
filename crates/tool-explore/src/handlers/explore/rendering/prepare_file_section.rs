//! Every render path uses one snapshot and one proof-gated source-accounting step.
use super::super::rank::ExploreFileGroup;
use super::{
    build_adaptive_section, build_cluster_section, build_whole_source, finish_file_section,
    read_explore_file, FileBudget, FileSection, RenderContext,
};
use crate::explore::dedup::served_ranges_for_file;
use crate::explore::source::file_section_header;
use crate::explore::source::SourceView;
use ::tool_support::handlers::xiu::left_out_flat;
pub(crate) fn prepare_file_section(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    budget: &FileBudget,
) -> Result<Option<FileSection>, String> {
    if left_out_flat(ctx.project, &group.path) {
        return Ok(None);
    }
    let snapshot = read_explore_file(ctx.project, &group.path)?;
    if snapshot.stale {
        return Ok(Some(stale_omitted_section(group, snapshot.fingerprint)));
    }
    let view = SourceView::new(&snapshot.text, ctx.numbered);
    let raw = SourceView::new(&snapshot.text, false);
    let served = if ctx.dedup {
        served_ranges_for_file(ctx.prior, &group.path, &snapshot.fingerprint)
    } else {
        Vec::new()
    };
    match build_adaptive_section(ctx, group, &view, &raw, budget, &served) {
        super::AdaptiveDecision::Source(built) => {
            return Ok(Some(finish_file_section(
                group, &snapshot, &view, &raw, built,
            )))
        }
        super::AdaptiveDecision::NoRoom => return Ok(None),
        super::AdaptiveDecision::NotApplicable => {}
    }
    if let Some(built) = build_whole_source(ctx, group, &snapshot, &view, budget, &served) {
        return Ok(Some(finish_file_section(
            group, &snapshot, &view, &raw, built,
        )));
    }
    Ok(
        build_cluster_section(ctx, group, &snapshot.text, budget, served)
            .map(|built| finish_file_section(group, &snapshot, &view, &raw, built)),
    )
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
