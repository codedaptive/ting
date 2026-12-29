//! Drop whole source sections to meet the hard ceiling; fit the epilogue only when uncapped and collect surviving proof.
use super::assemble_explore_text;
use super::{
    build_explore_epilogue::build_explore_epilogue,
    collect_explore_emission::collect_explore_emission,
    explore_fallback_notes::EXPLORE_FALLBACK_NOTES,
    explore_prefix::ExplorePrefix,
    explore_summary::explore_summary,
    rank::RankedExplore,
    rendering::{ExploreAllocation, ExploreAnswer, FileSection, RenderContext, RenderLedger},
};
use crate::explore::diagnostics::ExploreDiagnostics;
use ::search::search::js_length;

pub(crate) fn finish_explore(
    ctx: &RenderContext<'_>,
    ranked: &RankedExplore,
    allocation: &ExploreAllocation,
    mut ledger: RenderLedger,
    mut prefix: ExplorePrefix,
    focus_note: &str,
    indexed_files: usize,
    diag: &mut Option<ExploreDiagnostics>,
    node_listed: bool,
) -> Result<ExploreAnswer, String> {
    let ceiling = (ctx.budget.max_output_chars * 3 / 2).min(25_000);
    let allocated_chars = ledger.total_chars;
    prefix.lines[prefix.summary_index] =
        explore_summary(ctx.gather, ranked, &ledger.sections, focus_note);
    let mut text = assemble_explore_text(&prefix.lines, &ledger.sections);
    let mut capped = js_length(&text) > ceiling;
    let mut shown = usize::MAX;
    // Rebuild counts after each drop; when no section contains source, the summary falls back to gathered totals.
    while js_length(&text)
        + (if capped {
            js_length(EXPLORE_FALLBACK_NOTES[2][0])
        } else {
            0
        })
        > ceiling
        && !ledger.sections.is_empty()
    {
        if let Some(section) = ledger.sections.pop() {
            if let Some(d) = diag {
                d.record_skip(&section.path, "hard-ceiling");
            }
        }
        capped = true;
        prefix.lines[prefix.summary_index] =
            explore_summary(ctx.gather, ranked, &ledger.sections, focus_note);
        text = assemble_explore_text(&prefix.lines, &ledger.sections);
    }
    if capped {
        let trimmed = !super::explore_trimmed_files::explore_trimmed_files(&ledger.sections)
            .is_empty()
            || ledger.sections.iter().any(|s| s.clipped);
        let note = EXPLORE_FALLBACK_NOTES[2][usize::from(trimmed)];
        // Only metadata remains if the prefix itself overflowed. Never cut a source fence in half.
        if js_length(&text) + js_length(note) > ceiling {
            let mut kept = String::new();
            for line in text.split_inclusive('\n') {
                if js_length(&kept) + js_length(line) + js_length(note) > ceiling {
                    break;
                }
                kept.push_str(line);
            }
            shown = sections_shown(&kept, &ledger.sections);
            text = kept;
        }
        text.push_str(note);
    } else {
        let epilogue = build_explore_epilogue(
            ctx,
            ranked,
            allocation,
            &ledger.sections,
            ceiling.saturating_sub(js_length(&text)),
            indexed_files,
            node_listed,
        )?;
        text.push_str(&epilogue);
    }
    let emission = collect_explore_emission(
        ctx.project,
        &ctx.top,
        &ctx.gather.query,
        &ledger.sections,
        &text,
        ctx.numbered,
    )?;
    if let Some(error) = ctx.project.graph().take_error() {
        return Err(error.to_string());
    }
    let diagnostics = diag.take().map(|mut d| {
        for section in &ledger.sections {
            d.record_render(
                &section.path,
                &section.mode,
                js_length(&section.body),
                section.clipped,
            );
            d.record_dedup(&section.path, section.dedup_saved_chars, &section.covered);
        }
        let report = d.finish(
            &text,
            allocated_chars,
            ceiling,
            ledger
                .sections
                .iter()
                .filter(|s| !s.body.is_empty())
                .count(),
        );
        (d, report)
    });
    let section_paths = ledger
        .sections
        .iter()
        .take(shown)
        .map(|s| s.path.clone())
        .collect();
    Ok(ExploreAnswer {
        text,
        emission,
        section_paths,
        diagnostics,
    })
}

/// How many of `sections` open in `kept`, a cut of their assembled text made at line ends: their header lines come
/// in section order (`assemble_explore_text`), so it counts the header lines `kept` reaches, in that order.
fn sections_shown(kept: &str, sections: &[FileSection]) -> usize {
    let mut headers = sections.iter().map(|s| s.header.as_str()).peekable();
    let mut shown = 0;
    for line in kept.split('\n') {
        if headers.peek() == Some(&line) {
            headers.next();
            shown += 1;
        }
    }
    shown
}
