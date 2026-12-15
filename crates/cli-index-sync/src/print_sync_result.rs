//! Script-visible sync summaries, with unsuccessful sync answers kept off the success path.

use index_data::{ResolutionOutcome, SyncResult};
use ::cli_support_help::format_duration;
use cli_index_progress::format_number;
use ::cli_support_terminal::Glyphs;
use std::io::{self, Write};

/// Prints a sync's warnings and the pinned success summary, or returns a failure for the command's diagnostic.
/// The answer is the server builder's, as `request_project_sync` returns it.
/// Pending-reference output waits for the owner's pending-only recovery contract.
pub fn print_sync_result(answer: &SyncResult, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<()> {
    for warning in &answer.warnings { writeln!(err, "{} {warning}", g.warn)?; }
    if !answer.success {
        return Err(io::Error::other(match &answer.extraction.resolution {
            ResolutionOutcome::Failed { error } => error.as_str(),
            _ if answer.cancelled => "Sync cancelled",
            _ => "Sync failed",
        }.to_owned()));
    }
    let added = answer.added.len(); let modified = answer.modified.len(); let removed = answer.removed.len();
    let changes = added + modified + removed;
    if changes == 0 {
        writeln!(out, "{} Already up to date", g.info)?;
    } else {
        writeln!(out, "{} Synced {} changed files", g.ok, format_number(changes))?;
        let mut details = Vec::new();
        if added > 0 { details.push(format!("Added: {added}")); }
        if modified > 0 { details.push(format!("Modified: {modified}")); }
        if removed > 0 { details.push(format!("Removed: {removed}")); }
        writeln!(out, "{} {} {} {} nodes in {}", g.info, details.join(", "), g.dash,
            format_number(answer.extraction.nodes_created), format_duration(answer.extraction.timings.total_ms.max(0.0) as u64))?;
    }
    writeln!(out, "Done")
}
