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
    let changes = answer.added.len() + answer.modified.len() + answer.removed.len();
    if changes > 0 {
        write_changes(answer, changes, g, out)?;
    } else if answer.not_read.is_empty() {
        writeln!(out, "{} Already up to date", g.info)?;
    }
    if !answer.not_read.is_empty() {
        writeln!(out, "{} Not read: {}", g.warn, answer.not_read.join(", "))?;
    }
    writeln!(out, "Done")
}

fn write_changes(answer: &SyncAnswer, changes: usize, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{} Synced {} changed files", g.ok, comma_count(changes))?;
    let added = answer.added.len(); let modified = answer.modified.len(); let removed = answer.removed.len();
    let mut details = Vec::new();
    if added > 0 { details.push(format!("Added: {added}")); }
    if modified > 0 { details.push(format!("Modified: {modified}")); }
    if removed > 0 { details.push(format!("Removed: {removed}")); }
    writeln!(out, "{} {} {} {} nodes in {}", g.info, details.join(", "), g.dash,
        comma_count(answer.extraction.nodes_created), format_duration(answer.extraction.total_ms.max(0.0) as u64))
}
