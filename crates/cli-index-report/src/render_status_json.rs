//! `render_status_json`: the fork's `status --json` object of an initialized project.

use super::backend_label::backend_label;
use super::status_facts::StatusFacts;
use ::serde_json::{json, Map, Value};
use ::shared_text::iso_utc;
use tool_support_completeness::completeness_json;
use tool_support_state::{index_state_json, state_completeness};

/// The JSON line, every key of the fork's in its order, without a trailing newline. `nodesByKind` holds the node
/// counts of the kinds with a count above zero; `languages` the names of the languages with a file; `filesByLanguage`
/// the file count of every language read; `parsedFilesByLanguage` how many files yielded a symbol, per language
/// expected to yield symbols; `unparsedLanguages` those of them where no file did. `completeness`, after `index`, is
/// present only when a layer is not complete (SPEC-ting-server rules 45, 46 and 56: its last job did not finish,
/// or none is recorded finished); `indexState`, last, names the states the facts were read from (rule 53).
pub fn render_status_json(facts: &StatusFacts) -> String {
    let languages: Vec<&str> =
        facts.files_by_language.iter().filter(|(_, n)| *n > 0).map(|(name, _)| name.as_str()).collect();
    let unparsed: Vec<&str> =
        facts.parsed_by_language.iter().filter(|(_, n)| *n == 0).map(|(name, _)| name.as_str()).collect();
    let frameworks = facts.frameworks_changed.as_ref().map(|c| json!({ "added": c.added, "removed": c.removed }));
    let mismatch = facts.mismatch.as_ref().map(|m| {
        json!({ "worktreeRoot": m.worktree_root.display().to_string(), "indexRoot": m.index_root.display().to_string() })
    });
    let mut value = json!({
        "initialized": true,
        "version": facts.version,
        "projectPath": facts.project_path.display().to_string(),
        "indexPath": facts.index_path.display().to_string(),
        "lastIndexed": facts.last_indexed_ms.map(iso_utc),
        "fileCount": facts.files,
        "nodeCount": facts.nodes,
        "edgeCount": facts.edges,
        "dbSizeBytes": facts.db_bytes,
        "walSizeBytes": facts.wal_bytes,
        "backend": backend_label(facts.search_sidecar),
        "journalMode": "wal",
        "nodesByKind": counts_object(facts.nodes_by_kind.iter().filter(|(_, n)| *n > 0)),
        "languages": languages,
        "filesByLanguage": counts_object(facts.files_by_language.iter()),
        "parsedFilesByLanguage": counts_object(facts.parsed_by_language.iter()),
        "unparsedLanguages": unparsed,
        "pendingChanges": {
            "added": facts.changes.added,
            "modified": facts.changes.modified,
            "removed": facts.changes.removed,
        },
        "worktreeMismatch": mismatch,
        "rebuildInProgress": facts.rebuild_in_progress,
        "index": {
            "builtWithVersion": facts.built_with_version,
            "builtWithExtractionVersion": facts.built_with_extraction_version,
            "currentExtractionVersion": facts.current_extraction_version,
            "reindexRecommended": facts.reindex_recommended,
            "frameworksChangedSinceIndex": frameworks,
            "state": facts.index_state.map(::index_status::index_state_value),
            "pendingRefs": facts.pending_refs,
            "filesNeedingReindex": facts.health.needs_reindex.len(),
            "filesWithParseErrors": facts.health.parse_errors.len(),
        },
    });
    if let Some(completeness) = state_completeness(&facts.layer_states) {
        value["completeness"] = completeness_json(&completeness);
    }
    value["indexState"] = index_state_json(&facts.layer_states);
    value.to_string()
}

fn counts_object<'a>(rows: impl Iterator<Item = &'a (String, usize)>) -> Value {
    Value::Object(rows.map(|(name, n)| (name.clone(), Value::from(*n))).collect::<Map<_, _>>())
}
