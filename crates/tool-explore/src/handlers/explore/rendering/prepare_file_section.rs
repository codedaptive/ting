use super::super::rank::ExploreFileGroup;
use super::{
    build_adaptive_section, build_cluster_section, build_whole_source, finish_file_section,
    read_explore_file, FileBudget, FileSection, RenderContext,
};
use crate::explore::dedup::served_ranges_for_file;
use crate::explore::source::file_section_header;
use crate::explore::source::SourceView;
use ::tool_support::handlers::xiu::NOT_READ;

pub(crate) fn prepare_file_section(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    budget: &FileBudget,
    unknown: &dyn Fn(&str) -> bool,
) -> Result<Option<FileSection>, String> {
    if !ctx.project.has_base() && unknown(&group.path) {
        return Ok(Some(omitted_section(&group.path, Omission::Unknown)));
    }
    let Some(snapshot) = read_explore_file(ctx.project, &ctx.top, &group.path)? else {
        return Ok(None);
    };
    if snapshot.stale {
        return Ok(Some(omitted_section(
            &group.path,
            Omission::Stale(snapshot.fingerprint),
        )));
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

enum Omission {
    Unknown,
    Stale(String),
}

fn omitted_section(path: &str, omission: Omission) -> FileSection {
    let (reason, mode, fingerprint, clipped) = match omission {
        Omission::Unknown => (NOT_READ, "not-read", String::new(), false),
        Omission::Stale(fingerprint) => (
            "⚠ changed on disk after the last index sync — source omitted (indexed line ranges no longer match, so a slice could show the wrong code). Read this file directly for current content; the change is picked up on that project's next index sync.",
            "stale-omitted",
            fingerprint,
            true,
        ),
    };
    FileSection {
        path: path.into(),
        header: file_section_header(path, reason),
        language: String::new(),
        body: String::new(),
        pointer: String::new(),
        ranges: Vec::new(),
        covered: Vec::new(),
        fingerprint,
        wanted: Vec::new(),
        clipped,
        mode: mode.into(),
        full_body: String::new(),
        full_ranges: Vec::new(),
        full_proof_ranges: Vec::new(),
        delivered_ranges: Vec::new(),
        dedup_saved_chars: 0,
    }
}
