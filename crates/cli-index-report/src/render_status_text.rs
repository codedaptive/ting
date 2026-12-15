//! `render_status_text`: the fork's text report of an initialized project (codegraph.ts:1345-1487 at `4fdda779`).

use super::backend_label::backend_label;
use super::log_message::log_message;
use super::status_facts::StatusFacts;
use cli_index_progress::format_number;
use ::cli_support_terminal::Glyphs;
use repo_state_worktrees::worktree_mismatch_warning;
use ::shared::PROGRAM_NAME;
use tool_support_completeness::completeness_line;
use tool_support_state::{index_state_line, state_completeness};
use ::tool_support_text::megabytes_fixed_two;
use std::io::{self, Write};

/// Writes the report: the title and project, its warnings, the index statistics, nodes by kind and files by
/// language. Then the completeness line when a layer is not complete (rule 56: its last job did not finish, or none is
/// recorded finished), rebuild or not; then, unless a rebuild is running, the pending changes (or "up to date" when
/// every layer is complete and nothing changed); then
/// an empty line when either was written. The `Index:` lines of the states it was read from end the report
/// (SPEC-ting-server rule 53). The fork's index-state, re-index and framework warnings, language coverage and
/// missing-symbols lines are left out.
pub fn render_status_text(facts: &StatusFacts, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    writeln!(out, "{} {}", c.paint(c.cyan, "Project:"), facts.project_path.display())?;
    write_project_warnings(facts, g, out)?;
    writeln!(out)?;
    write_statistics(facts, g, out)?;
    write_breakdown("Nodes by Kind:", &facts.nodes_by_kind, g, out)?;
    write_breakdown("Files by Language:", &facts.files_by_language, g, out)?;
    let completeness = state_completeness(&facts.layer_states);
    if let Some(completeness) = &completeness {
        log_message(out, g, c.yellow, g.warn, &completeness_line(completeness))?;
    }
    if !facts.rebuild_in_progress {
        write_changes(facts, completeness.is_none(), g, out)?;
    }
    if completeness.is_some() || !facts.rebuild_in_progress {
        writeln!(out)?;
    }
    writeln!(out, "{}", index_state_line(&facts.layer_states))
}

fn write_project_warnings(facts: &StatusFacts, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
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
    } else if facts.pending_refs > 0 {
        let message = format!(
            "{} references from an interrupted run are awaiting resolution — some callers/impact edges are missing. \
             Run \"{PROGRAM_NAME} sync\" to resolve them.",
            format_number(facts.pending_refs)
        );
        log_message(out, g, yellow, g.warn, &message)?;
    }
    Ok(())
}

fn write_statistics(facts: &StatusFacts, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "{}", c.paint(c.bold, "Index Statistics:"))?;
    writeln!(out, "  Files:     {}", format_number(facts.files))?;
    writeln!(out, "  Nodes:     {}", format_number(facts.nodes))?;
    writeln!(out, "  Edges:     {}", format_number(facts.edges))?;
    writeln!(out, "  DB Size:   {} MB", megabytes_fixed_two(facts.db_bytes))?;
    if facts.wal_bytes > 0 {
        write_wal(facts, g, out)?;
    }
    writeln!(out, "  Backend:   {}", c.paint(c.green, backend_label(facts.search_sidecar)))?;
    // Not read: the Kit asks SQLite for WAL at open and keeps no answer, and no owner exposes the mode in effect.
    writeln!(out, "  Journal:   {}", c.paint(c.green, "wal"))?;
    writeln!(out)
}

/// The WAL line, yellow when the WAL is larger than both the heal threshold and the database: a killed session's
/// leftover, which a sync reclaims. A running rebuild's WAL is its own, so it gets no warning message.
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

/// A titled list of the rows with a count, largest first and ties in name order, then an empty line.
fn write_breakdown(title: &str, rows: &[(String, usize)], g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{}", g.colors.paint(g.colors.bold, title))?;
    let mut shown: Vec<&(String, usize)> = rows.iter().filter(|(_, n)| *n > 0).collect();
    shown.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (name, n) in shown {
        writeln!(out, "  {name:<15} {}", format_number(*n))?;
    }
    writeln!(out)
}

/// The pending changes, nonzero counts unformatted as the fork prints them, and the sync advice. "Up to date" is
/// printed only when every layer is `complete` (SPEC-ting-server rules 46 and 56) and no file changed; the
/// index's health (`filesNeedingReindex`, `filesWithParseErrors`; sync's `index-status-facts`) is not read here.
fn write_changes(facts: &StatusFacts, complete: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    let changes = &facts.changes;
    if changes.added + changes.modified + changes.removed == 0 {
        return if complete { log_message(out, g, c.green, g.ok, "Index is up to date") } else { Ok(()) };
    }
    writeln!(out, "{}", c.paint(c.bold, "Pending Changes:"))?;
    for (label, n) in [("Added:    ", changes.added), ("Modified: ", changes.modified), ("Removed:  ", changes.removed)] {
        if n > 0 {
            writeln!(out, "  {label} {n} files")?;
        }
    }
    log_message(out, g, c.blue, g.info, &format!("Run \"{PROGRAM_NAME} sync\" to update the index"))
}
