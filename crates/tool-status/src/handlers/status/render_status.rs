use ::shared::iso_utc;
use ::shared::PROGRAM_NAME;
use ::repo_state::worktree_mismatch_warning;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::text::megabytes_fixed_two;

use super::index_build_label::index_build_label;
use super::language_line::language_line;
use super::lineage_section::lineage_section;
use super::running_version_label::running_version_label;
use super::status_facts::StatusFacts;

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
    if let Some(section) = facts.lineage.as_ref().map(lineage_section).filter(|s| !s.is_empty()) {
        lines.push(String::new());
        lines.push(section);
    }
    lines.join("\n")
}
