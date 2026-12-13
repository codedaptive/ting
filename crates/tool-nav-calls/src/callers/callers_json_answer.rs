//! `callers_json_answer`: a `callers` call's JSON answer, read in one state of the index.

use std::slice;

use serde_json::{Map, Value};

use ::graph::graph::symbol_lookup::group_definitions;
use ::graph::graph::traversal::{CallSiteDirection, GraphTraverser};
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, Node};
use ::tool_support::completeness::{callers_completeness, not_found_completeness, used_records, Completeness};
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::{file_miss_note_text, find_all_symbols};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

use super::callers_json::callers_json;
use super::caller_rows::CallerRows;

/// One try of the JSON answer for `symbol` (SPEC-codegraph-server rules 45, 46 and 53), for
/// `answer_json_in_one_state`: `callers_json` over every definition's call-site rows and their union, pretty-printed
/// as `body`, never cut, with an empty `tail`. `limit` is the caller's, already read and clamped; `file` is read
/// from `args` as the text answer reads it; session focus is not applied, as in the CLI. A `file` that matched no
/// definition gives the CLI's `note`. A symbol not found has no definitions, the `note` `No symbol "X" found in the
/// index` with its did-you-mean note, the completeness `not_found_completeness` judges, and no used files. A found
/// symbol's completeness is
/// `callers_completeness` over every definition, the callers listed anywhere in the answer and every collected edge,
/// cut at `limit` when a list was cut; its used files, for the stale test, are the definitions' files then the files of the callers
/// listed anywhere in the answer. A
/// failed store read is `Failed` (`tool_failure`).
///
/// `shown_files` gets the distinct files in the order the object shows them, first seen first, for the tokens-saved
/// baseline (server spec rule 25): every definition's file, then the files of every caller the object shows (each
/// definition's callers within `limit`, then the top-level `callers` list within `limit`). A symbol not found and a
/// failed read add none.
pub(crate) fn callers_json_answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    symbol: &str,
    limit: f64,
    shown_files: &mut Vec<String>,
) -> OneStateAnswer {
    let file = args.get("file").and_then(Value::as_str);
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    if matches.nodes.is_empty() {
        let note = format!("No symbol \"{symbol}\" found in the index{}", matches.note);
        let completeness = match not_found_completeness(project, symbol) {
            Ok(judged) => judged,
            Err(err) => return OneStateAnswer::Failed(tool_failure(&err.to_string())),
        };
        let body = callers_json(symbol, file, false, Some(&note), &[], &CallerRows::default(), limit);
        return answer(body, completeness, Vec::new());
    }
    let grouped = group_definitions(&matches.nodes, file);
    // Asked only on a miss, because `is_outside_folder` may run git.
    let note = file
        .filter(|_| grouped.filtered_out)
        .map(|f| file_miss_note_text(symbol, f, is_outside_folder(ProjectHandle::root(project), f)));
    let (collected, union) = collect_callers(project, grouped.groups);
    let take = limit.floor() as usize;
    let mut shown: Vec<&Node> = Vec::new();
    for node in collected.iter().chain([&union]).flat_map(|rows| rows.nodes.iter().take(take)) {
        if !shown.iter().any(|kept| kept.id == node.id) {
            shown.push(node);
        }
    }
    let definitions: Vec<&Node> = collected.iter().flat_map(|rows| &rows.group).collect();
    let cut_at = (union.nodes.len() as f64 > limit).then_some(limit);
    let edges = collected.iter().flat_map(|rows| &rows.edges);
    let completeness = callers_completeness(project, definitions.iter().copied(), shown.iter().copied(), edges, cut_at);
    let used = used_records(project, definitions.iter().chain(&shown).map(|node| node.file_path.as_str()));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    for path in definitions.iter().chain(&shown).map(|node| &node.file_path) {
        if !shown_files.contains(path) {
            shown_files.push(path.clone());
        }
    }
    let body = callers_json(symbol, file, grouped.filtered_out, note.as_deref(), &collected, &union, limit);
    answer(body, completeness, used)
}

/// Each group's callers over every overload (`get_call_sites`), and their union, merged as the CLI merges them. The
/// union holds every caller of every group, so it is cut whenever any group's list is.
fn collect_callers(project: &IndexedProject, groups: Vec<Vec<Node>>) -> (Vec<CallerRows>, CallerRows) {
    let traverser = GraphTraverser::new(project.graph());
    let mut union = CallerRows::default();
    let collected = groups
        .into_iter()
        .map(|group| {
            let mut rows = CallerRows::default();
            for target in &group {
                for row in traverser.get_call_sites(&target.id, CallSiteDirection::Callers) {
                    let recursive = row.recursive.then(|| row.node.id.clone());
                    rows.merge(slice::from_ref(&row.node), &row.edges, recursive);
                }
            }
            union.merge(&rows.nodes, &rows.edges, rows.recursive.iter().cloned());
            rows.group = group;
            rows
        })
        .collect();
    (collected, union)
}

/// The finished answer: `body` pretty-printed, never empty, so it is answered as JSON, with no `tail`.
fn answer(body: Map<String, Value>, completeness: Completeness, used: Vec<FileRecord>) -> OneStateAnswer {
    // Serializing a `Value` cannot fail: every key is a string.
    let body = serde_json::to_string_pretty(&Value::Object(body)).unwrap_or_default();
    OneStateAnswer::Answer { body, tail: String::new(), completeness: Some(completeness), used }
}
