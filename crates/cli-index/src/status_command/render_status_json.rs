use super::stack_index_state::stack_index_state;
use super::backend_label::backend_label;
use super::status_facts::StatusFacts;
use super::waiting_count::waiting_count;
use ::serde_json::{json, Map, Value};
use ::shared::iso_utc;
use ::tool_support::completeness::{completeness_json, index_state_json, state_completeness_waiting};

pub(crate) fn render_status_json(facts: &StatusFacts) -> String {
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
        "backend": backend_label(facts.search_sidecar_present),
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
            "state": stack_index_state(facts.index_state, &facts.layer_states).map(::index::index_state_value),
            "pendingRefs": facts.pending_refs,
            "filesNeedingReindex": facts.health.needs_reindex.len(),
            "filesWithParseErrors": facts.health.parse_errors.len(),
        },
    });
    if let Some(completeness) = state_completeness_waiting(&facts.layer_states, waiting_count(facts)) {
        value["completeness"] = completeness_json(&completeness);
    }
    if !facts.not_read_in_time.is_empty() {
        let keys: Vec<_> = facts.not_read_in_time.iter().flat_map(|part| part.json_keys()).copied().collect();
        for object in [None, Some("index")] {
            let target = match object {
                None => &mut value,
                Some(key) => &mut value[key],
            };
            if let Some(fields) = target.as_object_mut() {
                fields.retain(|key, _| !keys.contains(&key.as_str()));
            }
        }
        value["notReadInTime"] = json!(keys);
    }
    value["indexState"] = index_state_json(&facts.layer_states);
    value.to_string()
}

fn counts_object<'a>(rows: impl Iterator<Item = &'a (String, usize)>) -> Value {
    Value::Object(rows.map(|(name, n)| (name.clone(), Value::from(*n))).collect::<Map<_, _>>())
}
