//! `render_status`: the text of `status`.

use shared_text::iso_utc;
use ::shared::PROGRAM_NAME;
use repo_state_worktrees::worktree_mismatch_warning;
use repo_state_worktrees::WorktreeIndexMismatch;
use tool_support_text::megabytes_fixed_two;

use super::index_build_label::index_build_label;
use super::language_line::language_line;
use super::running_version_label::running_version_label;
use tool_status_facts::StatusFacts;

/// The fork's `handleStatus` text for `facts`, line for line: the heading, the worktree warning when the index
/// belongs to another working tree, the counts, size, latest indexing and changes, the backend, the version and
/// extraction version the index was built with, the running version and extraction version, whether a re-index is
/// recommended, the journal mode, the pending-resolution warning when references are pending,
/// then nodes by kind and languages, each language with its files with symbols when that count differs.
///
/// Where Tessera differs, on purpose: the backend line names PersistenceKit's SQLite and whether a search sidecar
/// answers (the fork names node:sqlite and FTS5); the journal line is fixed text for WAL, since PersistenceKit
/// asks SQLite for WAL when the store opens and `Store` exposes no read of the mode; there is no update notice (Tessera has no
/// update check); the command a hint names (the re-index and sync hints) is `PROGRAM_NAME`'s; the fork's
/// "No symbols from" section is not printed.
/// When the changes measurement is unavailable or fails (`facts.changes` is `None`), the changes line is the fork's
/// own text for an unknown measurement, kept word for word.
/// This renderer does not emit the fork's watcher-based auto-sync and pending-sync sections.
pub fn render_status(facts: &StatusFacts, mismatch: Option<&WorktreeIndexMismatch>) -> String {
    let mut lines: Vec<String> = vec!["**Ting Status**".into(), String::new()];
    if let Some(mismatch) = mismatch {
        let warning = worktree_mismatch_warning(mismatch).replace('\n', "\n> ");
        lines.push(format!("> ⚠ {warning}"));
        lines.push(String::new());
    }
    lines.push(format!("**Files indexed:** {}", facts.files));
    lines.push(format!("**Total nodes:** {}", facts.nodes));
    lines.push(format!("**Total edges:** {}", facts.edges));
    lines.push(format!(
        "**Database size:** {} MB",
        megabytes_fixed_two(facts.db_bytes)
    ));
    let latest = facts.last_indexed_ms.map_or("never".to_string(), iso_utc);
    lines.push(format!("**Latest file indexed:** {latest}"));
    lines.push(match facts.changes {
        Some(c) => format!(
            "**Changes since index:** {} added, {} modified, {} removed",
            c.added, c.modified, c.removed
        ),
        None => "**Changes since index:** unknown (measurement timed out or failed; do not assume the index is \
                 current)"
            .into(),
    });
    lines.push(if facts.search_sidecar {
        "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".into()
    } else {
        "**Backend:** PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)".into()
    });
    let built_with = match facts.last_indexed_ms {
        None => "not indexed yet".to_string(),
        Some(_) => index_build_label(facts.built_with_version.as_deref(), facts.built_with_extraction_version),
    };
    lines.push(format!("**Index built with:** {built_with}"));
    lines.push(format!(
        "**Running Ting:** {}",
        running_version_label(&facts.running_version, facts.running_extraction_version)
    ));
    lines.push(if facts.reindex_recommended {
        format!("**Re-index recommended:** yes — the user can run `{PROGRAM_NAME} index`")
    } else {
        "**Re-index recommended:** no".into()
    });
    lines.push("**Journal mode:** wal (concurrent reads safe)".into());
    if facts.pending_references > 0 {
        lines.push(format!(
            "**Pending resolution:** ⚠ {} references from an interrupted index run — some caller/impact edges are \
             missing until the next sync (any file change triggers it, or run `{PROGRAM_NAME} sync`)",
            facts.pending_references
        ));
    }
    lines.push(String::new());
    lines.push("**Nodes by Kind:**".into());
    for (kind, n) in facts.nodes_by_kind.iter().filter(|(_, n)| *n > 0) {
        lines.push(format!("- {kind}: {n}"));
    }
    lines.push(String::new());
    lines.push("**Languages:**".into());
    for (language, n) in facts.files_by_language.iter().filter(|(_, n)| *n > 0) {
        let parsed = facts.parsed_by_language.iter().find(|(name, _)| name == language).map(|(_, p)| *p);
        lines.push(language_line(language, *n, parsed));
    }
    lines.join("\n")
}
