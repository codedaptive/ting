//! `json_report`: the orphans report as JSON for a tool.

use super::{js_number_value, JSON_EVIDENCE_CAP};
use tool_orphans_report::{GuessEdge, GuessedEntry, MentionEvidence, OrphanEntry, OrphansOutput, UnresolvedEvidence};
use serde_json::{Map, Value};
use tool_support_completeness::completeness_json;
use tool_support_state::index_state_json;

/// The fork's `jsonReport` (render.ts): `JSON.stringify(_, null, 2)` of `basis`, `mergeBase`, `added`, `orphans`,
/// `guessed`, `excluded`, `preImageUnread`, `searchUnread`, `completeness` (`completeness_json`), then `indexState`
/// (`index_state_json`; left out when `index_state` is empty), then `staleFiles`, the paths of the listed files that
/// differ on disk (left out when `stale_files` is empty), in that order, with camelCase keys. Each entry carries `id`,
/// `name`, `kind`, `path`, `span`, then `externalConformances` only
/// when set; a guessed entry follows them with its `edges`, `unresolved` and `mentions` (at most
/// `JSON_EVIDENCE_CAP` of each) and its full counts. Numbers
/// print as JavaScript prints them. No trailing newline.
pub fn json_report(out: &OrphansOutput<tool_support_completeness::Completeness>) -> String {
    let r = &out.report;
    let mut map = Map::new();
    map.insert("basis".into(), out.basis.clone().into());
    map.insert("mergeBase".into(), out.merge_base.clone().into());
    map.insert("added".into(), r.added.into());
    map.insert("orphans".into(), r.orphans.iter().map(|e| Value::from(entry_json(e))).collect());
    map.insert("guessed".into(), r.guessed.iter().map(guessed_json).collect());
    let mut excluded = Map::new();
    excluded.insert("test".into(), r.excluded.test.into());
    excluded.insert("implementation".into(), r.excluded.implementation.into());
    excluded.insert("constructor".into(), r.excluded.constructor.into());
    excluded.insert("entry".into(), r.excluded.entry.into());
    map.insert("excluded".into(), excluded.into());
    map.insert("preImageUnread".into(), r.pre_image_unread.into());
    map.insert("searchUnread".into(), r.search_unread.into());
    map.insert("completeness".into(), completeness_json(&out.completeness));
    if !out.index_state.is_empty() {
        map.insert("indexState".into(), index_state_json(&out.index_state));
    }
    if !out.stale_files.is_empty() {
        map.insert("staleFiles".into(), out.stale_files.clone().into());
    }
    // Serializing a `Value` cannot fail: every key is a string.
    serde_json::to_string_pretty(&Value::from(map)).unwrap_or_default()
}

/// An entry's own keys, in the fork's object order.
fn entry_json(e: &OrphanEntry) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("id".into(), e.id.clone().into());
    map.insert("name".into(), e.name.clone().into());
    map.insert("kind".into(), e.kind.clone().into());
    map.insert("path".into(), e.path.clone().into());
    map.insert("span".into(), e.span.clone().into());
    if let Some(names) = &e.external_conformances {
        map.insert("externalConformances".into(), names.clone().into());
    }
    map
}

/// A guessed entry: its entry's keys spread first, then its capped evidence and its counts.
fn guessed_json(g: &GuessedEntry) -> Value {
    let mut map = entry_json(&g.entry);
    map.insert("edges".into(), capped(&g.edges, edge_json));
    map.insert("unresolved".into(), capped(&g.unresolved, unresolved_json));
    map.insert("mentions".into(), capped(&g.mentions, mention_json));
    map.insert("edgeCount".into(), g.edge_count.into());
    map.insert("unresolvedCount".into(), g.unresolved_count.into());
    map.insert("mentionCount".into(), g.mention_count.into());
    map.into()
}

/// The first `JSON_EVIDENCE_CAP` items as a JSON array.
fn capped<T>(items: &[T], json: fn(&T) -> Value) -> Value {
    items.iter().take(JSON_EVIDENCE_CAP).map(json).collect()
}

fn edge_json(g: &GuessEdge) -> Value {
    let mut map = Map::new();
    map.insert("source".into(), g.source.clone().into());
    map.insert("sourceName".into(), g.source_name.clone().into());
    map.insert("sourcePath".into(), g.source_path.clone().into());
    map.insert("line".into(), g.line.into());
    map.insert("kind".into(), g.kind.clone().into());
    map.insert("resolvedBy".into(), g.resolved_by.clone().into());
    map.insert("confidence".into(), g.confidence.map_or(Value::Null, js_number_value));
    map.into()
}

fn unresolved_json(u: &UnresolvedEvidence) -> Value {
    let mut map = Map::new();
    map.insert("name".into(), u.name.clone().into());
    map.insert("kind".into(), u.kind.clone().into());
    map.insert("path".into(), u.path.clone().into());
    map.insert("line".into(), u.line.into());
    map.into()
}

fn mention_json(m: &MentionEvidence) -> Value {
    let mut map = Map::new();
    map.insert("path".into(), m.path.clone().into());
    map.insert("line".into(), m.line.into());
    map.into()
}
