//! Fit pointers, honest completeness and advisory guidance in priority order, then document order.
use crate::explore_fallback_notes::EXPLORE_FALLBACK_NOTES;
use crate::explore_pointer_line::explore_pointer_line;
use search::search::js_length;
use tool_explore_budget::{ExploreAllocation, FileSection, RenderContext};
use tool_explore_diagnostics::get_explore_budget;
use tool_explore_notes::{explore_completeness_notes, fit_explore_epilogue, room_for_lines, EpilogueOptions};
use tool_explore_rank::RankedExplore;
pub(crate) fn build_explore_epilogue(
    ctx: &RenderContext<'_>,
    ranked: &RankedExplore,
    allocation: &ExploreAllocation,
    sections: &[FileSection],
    room: usize,
    indexed_files: usize,
    node_listed: bool,
) -> Result<String, String> {
    let rendered = sections.iter().filter(|s| !s.body.is_empty()).map(|s| s.path.as_str()).collect::<Vec<_>>();
    let remaining = if ctx.budget.include_additional_files || !allocation.cliffed.is_empty() {
        ranked
            .files
            .iter()
            .chain(&ranked.peripheral)
            .filter(|f| !rendered.contains(&f.path.as_str()))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let trimmed = crate::explore_trimmed_files::explore_trimmed_files(sections);
    let any_trimmed = !trimmed.is_empty() || sections.iter().any(|s| s.clipped);
    let notes = if ctx.budget.include_completeness_signal {
        let paths = ranked.files.iter().chain(&ranked.peripheral).map(|f| f.path.clone()).collect::<Vec<_>>();
        explore_completeness_notes(rendered.len(), &trimmed, &paths)
            .into_iter()
            .map(|n| vec![String::new(), "---".into(), n])
            .collect()
    } else if any_trimmed {
        vec![vec![String::new(), format!("> Some file sections were trimmed for size. Elided symbols are named inside gap markers as `name (file:line)` and preferred in the file header — run another `explore`{} with those exact names for their source.", if node_listed { " (or `node`)" } else { "" })]]
    } else {
        Vec::new()
    };
    let fitted = fit_explore_epilogue(&EpilogueOptions {
        room: i64::try_from(room).map_err(|e| e.to_string())?,
        note_candidates: notes,
        note_yields: !trimmed.is_empty(),
        pointer_entries: remaining.iter().take(10).map(|f| explore_pointer_line(f)).collect(),
        pointer_omitted: remaining.len().saturating_sub(10),
    });
    let mut lines = fitted.pointers.clone();
    lines.extend(fitted.note);
    let mut left = fitted.room;
    if ctx.budget.include_budget_note {
        let note = vec![String::new(), format!("> **Exploration guidance — advisory only, NOT a quota: this project (~{} files indexed) is usually covered in ≈{} focused explore calls, and extra calls are never rejected or rate-limited.** If the response above does not fully cover your question, run another explore on the uncovered symbols — it is cheaper and more complete than Read. Only stop exploring when the response actually covers the flow you asked about.", comma_count(indexed_files), get_explore_budget(indexed_files))];
        if room_for_lines(&note) <= left {
            left -= room_for_lines(&note);
            lines.extend(note);
        }
    }
    if !remaining.is_empty() && fitted.pointers.is_empty() {
        let note = EXPLORE_FALLBACK_NOTES[0][usize::from(any_trimmed)];
        if i64::try_from(js_length(note) + 2).map_err(|e| e.to_string())? <= left {
            lines.extend([String::new(), note.into()]);
        }
    }
    if lines.is_empty() {
        return Ok(String::new());
    }
    Ok(format!("\n{}", lines.join("\n")))
}
fn comma_count(count: usize) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(ch);
    }
    text
}
