use super::backend_label::backend_label;
use super::log_message::log_message;
use super::status_facts::StatusFacts;
use super::waiting_count::waiting_count;
use super::status_part::StatusPart;
use ::tool_support::text::comma_count;
use ::cli_support::Glyphs;
use ::repo_state::worktree_mismatch_warning;
use ::shared::PROGRAM_NAME;
use ::tool_support::completeness::{completeness_line, index_state_line, state_completeness_waiting};
use ::tool_support::text::megabytes_fixed_two;
use std::io::{self, Write};

pub(crate) fn render_status_text(facts: &StatusFacts, syncing: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    writeln!(out, "{} {}", c.paint(c.cyan, "Project:"), facts.project_path.display())?;
    let completeness = state_completeness_waiting(&facts.layer_states, waiting_count(facts));
    write_project_warnings(facts, completeness.is_none(), g, out)?;
    writeln!(out)?;
    write_statistics(facts, g, out)?;
    if !facts.not_read_in_time.contains(&StatusPart::Counts) {
        write_breakdown("Nodes by Kind:", &facts.nodes_by_kind, g, out)?;
        write_breakdown("Files by Language:", &facts.files_by_language, g, out)?;
    }
    if let Some(completeness) = &completeness {
        log_message(out, g, c.yellow, g.warn, &completeness_line(completeness))?;
    }
    if !facts.rebuild_in_progress && !facts.not_read_in_time.contains(&StatusPart::Changes) {
        write_changes(facts, !syncing && completeness.is_none(), g, out)?;
    }
    if completeness.is_some() || !facts.rebuild_in_progress {
        writeln!(out)?;
    }
    if !facts.not_read_in_time.is_empty() {
        let names = facts.not_read_in_time.iter().map(|part| part.text_name()).collect::<Vec<_>>().join(", ");
        log_message(out, g, c.yellow, g.warn, &format!("Not read in time: {names}"))?;
    }
    writeln!(out, "{}", index_state_line(&facts.layer_states))
}

fn write_project_warnings(facts: &StatusFacts, complete: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let yellow = g.colors.yellow;
    if let Some(mismatch) = &facts.mismatch {
        log_message(out, g, yellow, g.warn, &worktree_mismatch_warning(mismatch))?;
    }
    if facts.rebuild_in_progress {
        let message = format!(
            "An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — the statistics below are a \
             snapshot of it."
        );
        log_message(out, g, yellow, g.warn, &message)?;
    } else if complete && !facts.not_read_in_time.contains(&StatusPart::Counts) && facts.pending_refs > 0 {
        let message = format!(
            "{} references from an interrupted run wait for resolution; a sync is queued or running to finish \
             them.",
            comma_count(facts.pending_refs)
        );
        log_message(out, g, yellow, g.warn, &message)?;
    }
    Ok(())
}

fn write_statistics(facts: &StatusFacts, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "{}", c.paint(c.bold, "Index Statistics:"))?;
    if !facts.not_read_in_time.contains(&StatusPart::Counts) {
        writeln!(out, "  Files:     {}", comma_count(facts.files))?;
        writeln!(out, "  Nodes:     {}", comma_count(facts.nodes))?;
        writeln!(out, "  Edges:     {}", comma_count(facts.edges))?;
    }
    writeln!(out, "  DB Size:   {} MB", megabytes_fixed_two(facts.db_bytes))?;
    if facts.wal_bytes > 0 {
        write_wal(facts, g, out)?;
    }
    writeln!(out, "  Backend:   {}", c.paint(c.green, backend_label(facts.search_sidecar_present)))?;
    writeln!(out, "  Journal:   {}", c.paint(c.green, "wal"))?;
    writeln!(out)
}

fn write_wal(facts: &StatusFacts, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    let oversized = facts.wal_bytes > facts.wal_heal_threshold.max(facts.db_bytes);
    let label = format!("{} MB", megabytes_fixed_two(facts.wal_bytes));
    let shown = if oversized { c.paint(c.yellow, &label) } else { label };
    writeln!(out, "  WAL Size:  {shown}")?;
    if oversized && !facts.rebuild_in_progress {
        let message = format!(
            "The write-ahead log is larger than the database — killed sessions left it behind. The next \
             \"{PROGRAM_NAME} sync\" reclaims it; if it persists after that, another live Ting process is \
             holding it."
        );
        log_message(out, g, c.yellow, g.warn, &message)?;
    }
    Ok(())
}

fn write_breakdown(title: &str, rows: &[(String, usize)], g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{}", g.colors.paint(g.colors.bold, title))?;
    let mut shown: Vec<&(String, usize)> = rows.iter().filter(|(_, n)| *n > 0).collect();
    shown.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (name, n) in shown {
        writeln!(out, "  {name:<15} {}", comma_count(*n))?;
    }
    writeln!(out)
}

fn write_changes(facts: &StatusFacts, complete: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    let changes = &facts.changes;
    if changes.added + changes.modified + changes.removed == 0 {
        let current = complete && facts.pending_refs == 0 && !facts.not_read_in_time.contains(&StatusPart::Counts);
        return if current { log_message(out, g, c.green, g.ok, "Index is up to date") } else { Ok(()) };
    }
    writeln!(out, "{}", c.paint(c.bold, "Pending Changes:"))?;
    for (label, n) in [("Added:    ", changes.added), ("Modified: ", changes.modified), ("Removed:  ", changes.removed)] {
        if n > 0 {
            writeln!(out, "  {label} {n} files")?;
        }
    }
    log_message(out, g, c.blue, g.info, &format!("Run \"{PROGRAM_NAME} sync\" to update the index"))
}
