//! `answer_symbol`: Xiu's A1 answer, one symbol's place, byte span, file hash and source, caught up first when its
//! file is behind or the folder's revision moved.

use ::tool_protocol::ProjectHandle;
use ::tool_protocol::{FreshSync, ToolResult};
use tool_support_state::used_records;
use tool_support_lookup::SymbolMatches;
use tool_support_xiu::{answer_of, behind, candidates_json, file_stale, id_file, indexes_path, not_found, symbol_lookup, SymbolAnswer, SymbolId, NOT_INDEXED};
use tool_support_revision::{bytes_hash, catch_up};
use tool_support_answers::{answer_json_in_one_state_with_folder, read_moved_caught_up, OneStateAnswer};
use tool_support_arguments::error_result;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Answers the `symbol` argument, an id or a name (`id_file`, `symbol_lookup`, server spec rule 34), always as JSON
/// (rule 32). An id naming a file on disk that has no record and that Tessera does not index (`indexes_path`)
/// answers `not_indexed` with the file's disk hash, never stale and never caught up (rule 35). Otherwise, when
/// `fresh_sync` is lent, the root is caught up once if a matched node's file is stale or gone, or the id's file is
/// stale, has no record yet or is gone (rules 35, 36, 55), or the folder's revision has moved from the one the index
/// records (`revision_moved_now`, rule 55); a name matching nothing in a folder whose revision has not moved is never
/// caught up. The answer is then read whole in one state of the index (`symbol_read`, rule 54) and ends with that
/// state, then, when the folder's revision still differs from the one that state records, `folderRevision`, then the
/// stale files it answered, those differing since the recorded revision included
/// (`answer_json_in_one_state_with_folder`, rules 53 and 55): a file still stale answers `stale: true` with no source
/// (rule 36). Only a missing, non-string or empty `symbol` is an error, and it names no state.
pub fn answer_symbol(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let Some(query) = args
        .get("symbol")
        .and_then(Value::as_str)
        .filter(|query| !query.is_empty())
    else {
        return error_result("symbol must be a non-empty string");
    };
    if let Some(fresh_sync) = fresh_sync {
        let id_file = id_file(project, query);
        let id = id_file.as_ref().map(|(id, _)| id);
        if not_indexed(project, query, id_file.as_ref()).is_none()
            && (behind(project, &symbol_lookup(project, query, id).nodes, id_file.as_ref())
                || revision_moved_now(project))
        {
            catch_up(project, fresh_sync);
        }
    }
    answer_json_in_one_state_with_folder(project, |p| symbol_read(p, query))
}

/// Whether the folder's checked-out revision has moved from the one the index records now: a read of nothing in one
/// state of the index, with no sync (`read_moved_caught_up`), gives the move, whatever the read gave (an answer, an
/// unsettled read, or the guidance for a layer not caught up over its base), and never a move while the index is
/// copied in (rule 55).
fn revision_moved_now(project: &dyn ProjectHandle) -> bool {
    let nothing = |_: &dyn ProjectHandle| OneStateAnswer::Answer {
        body: String::new(), tail: String::new(),
        completeness: None, used: Vec::new(),
    };
    matches!(read_moved_caught_up(project, false, None, nothing), Ok((_, _, Some(_))))
}

/// The answer to `query` from the index as it is now: the `not_indexed` answer if the query earns it, else
/// `looked_up`'s. The files used are the answered symbols' files and the id's file.
fn symbol_read(project: &dyn ProjectHandle, query: &str) -> OneStateAnswer {
    let id_file = id_file(project, query);
    let (body, answers) = match not_indexed(project, query, id_file.as_ref()) {
        Some(answer) => (answer, Vec::new()),
        None => looked_up(project, query, id_file.as_ref()),
    };
    let id_path = id_file.as_ref().map(|(id, _)| id.file.as_str());
    let paths = answers.iter().map(|a| a.file.as_str()).chain(id_path);
    OneStateAnswer::Answer {
        // Serializing a `Value` cannot fail: every key is a string.
        body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used: used_records(project, paths),
    }
}

/// The lookup's answer and the symbols it answered. The nodes whose file is on disk are each answered from one read
/// of their file (`answer_of`): one answers its JSON, with source when its file is fresh and `stale: true` with no
/// lines, bytes or source when not (rule 36); several answer their candidates without source, so the caller picks
/// one by id; none answers `unanswered`.
fn looked_up(
    project: &dyn ProjectHandle,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
) -> (Value, Vec<SymbolAnswer>) {
    let matches = symbol_lookup(project, query, id_file.map(|(id, _)| id));
    let answers: Vec<SymbolAnswer> = matches
        .nodes
        .iter()
        .filter_map(|node| answer_of(project, node, true))
        .collect();
    let body = match answers.as_slice() {
        [] => unanswered(project, query, id_file, &matches),
        [answer] => answer.to_json(),
        _ => candidates_json(&answers),
    };
    (body, answers)
}

/// The rule 35 answer for an id whose file is on disk with no record and is rejected by `indexes_path`: the id, the
/// file, its disk hash and the not-indexed words. A file that cannot be read has no hash and answers the
/// `not_found` miss. None for any other query, which goes on to the lookup.
fn not_indexed(
    project: &dyn ProjectHandle,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
) -> Option<Value> {
    let (id, Some(path)) = id_file? else {
        return None;
    };
    let recorded = matches!(project.graph().file_by_path(&id.file), Ok(Some(_)));
    if recorded || indexes_path(project.root(), &id.file) {
        return None;
    }
    Some(match tool_source_read::bytes(|p| project.sources().read_bounded_source(p), path) {
        Ok(bytes) => {
            json!({"id": query, "file": id.file, "hash": bytes_hash(&bytes), "not_indexed": NOT_INDEXED})
        }
        Err(_) => not_found(query, ""),
    })
}

/// The answer when no node is left: for an id whose file is on disk and still stale, the id, file, disk hash and
/// `stale: true` (rule 36: no lines, bytes or source); otherwise the `not_found` miss with the name lookup's note.
fn unanswered(
    project: &dyn ProjectHandle,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
    matches: &SymbolMatches,
) -> Value {
    if let Some((id, Some(path))) = id_file {
        if file_stale(project, &id.file, path) {
            if let Ok(bytes) = tool_source_read::bytes(|p| project.sources().read_bounded_source(p), path) {
                return json!({"id": query, "file": id.file, "hash": bytes_hash(&bytes), "stale": true});
            }
        }
    }
    not_found(query, &matches.note)
}
