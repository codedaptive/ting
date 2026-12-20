use ::builder::SyncAnswer;
use ::cli_support::format_duration;
use ::tool_support::text::comma_count;
use ::cli_support::Glyphs;
use std::io::{self, Write};

pub(super) fn print_sync_result(answer: &SyncAnswer, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<()> {
    for warning in &answer.warnings { writeln!(err, "{} {warning}", g.warn)?; }
    if !answer.success {
        return Err(io::Error::other(match &answer.extraction.resolution_error {
            Some(error) => error.as_str(),
            None if answer.cancelled => "Sync cancelled",
            None => "Sync failed",
        }.to_owned()));
    }
    let added = answer.added.len(); let modified = answer.modified.len(); let removed = answer.removed.len();
    let changes = added + modified + removed;
    if changes == 0 {
        writeln!(out, "{} Already up to date", g.info)?;
    } else {
        writeln!(out, "{} Synced {} changed files", g.ok, comma_count(changes))?;
        let mut details = Vec::new();
        if added > 0 { details.push(format!("Added: {added}")); }
        if modified > 0 { details.push(format!("Modified: {modified}")); }
        if removed > 0 { details.push(format!("Removed: {removed}")); }
        writeln!(out, "{} {} {} {} nodes in {}", g.info, details.join(", "), g.dash,
            comma_count(answer.extraction.nodes_created), format_duration(answer.extraction.total_ms.max(0.0) as u64))?;
    }
    writeln!(out, "Done")
}
