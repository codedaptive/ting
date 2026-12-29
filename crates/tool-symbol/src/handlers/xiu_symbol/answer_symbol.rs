use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::git::default_vcs;
use ::shared::FileRecord;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::completeness::used_records;
use ::tool_support::folder::{sparse_top_of, SparseTop};
use ::tool_support::handlers::symbols::SymbolMatches;
use ::tool_support::handlers::xiu::{
    answer_of, behind, bytes_hash, candidates_json, catch_up, file_stale, id_file, indexes_path,
    not_found, path_read, symbol_lookup, PathRead, SymbolAnswer, SymbolId, NOT_INDEXED,
};
use ::tool_support::handlers::{
    answer_json_in_one_state_with_folder_marked, error_result, read_moved_caught_up, OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::cell::LazyCell;
use std::ops::Deref;
use std::path::{Path, PathBuf};

pub fn answer_symbol(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let Some(query) = args
        .get("symbol")
        .and_then(Value::as_str)
        .filter(|query| !query.is_empty())
    else {
        return error_result("symbol must be a non-empty string");
    };
    let top = LazyCell::new(|| sparse_top_of(&default_vcs(), project.root()));
    if let Some(fresh_sync) = fresh_sync {
        let id_file = id_file(project, query);
        let id = id_file.as_ref().map(|(id, _)| id);
        if not_indexed(project, &top, query, id_file.as_ref()).is_none()
            && (behind(
                project,
                &top,
                &symbol_lookup(project, query, id).nodes,
                id_file.as_ref(),
            ) || revision_moved_now(project))
        {
            catch_up(project, fresh_sync);
        }
    }
    answer_json_in_one_state_with_folder_marked(project, |p| symbol_read(p, &top, query))
}

fn revision_moved_now(project: &IndexedProject) -> bool {
    let nothing = |_: &IndexedProject| OneStateAnswer::Answer {
        body: String::new(),
        tail: String::new(),
        completeness: None,
        used: Vec::new(),
    };
    matches!(
        read_moved_caught_up(project, false, None, nothing),
        Ok((_, _, Some(_), _))
    )
}

fn symbol_read(
    project: &IndexedProject,
    top: &impl Deref<Target = SparseTop>,
    query: &str,
) -> (Value, Vec<FileRecord>) {
    let id_file = id_file(project, query);
    let (body, answers) = match not_indexed(project, top, query, id_file.as_ref()) {
        Some(answer) => (answer, Vec::new()),
        None => looked_up(project, top, query, id_file.as_ref()),
    };
    let id_path = id_file.as_ref().map(|(id, _)| id.file.as_str());
    let paths = answers.iter().map(|a| a.file.as_str()).chain(id_path);
    (body, used_records(project, paths))
}

fn looked_up(
    project: &IndexedProject,
    top: &impl Deref<Target = SparseTop>,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
) -> (Value, Vec<SymbolAnswer>) {
    let matches = symbol_lookup(project, query, id_file.map(|(id, _)| id));
    let answers: Vec<SymbolAnswer> = matches
        .nodes
        .iter()
        .filter_map(|node| answer_of(project, top, node, true))
        .collect();
    let body = match answers.as_slice() {
        [] => unanswered(project, top, query, id_file, &matches),
        [answer] => answer.to_json(),
        _ => candidates_json(&answers),
    };
    (body, answers)
}

fn not_indexed(
    project: &IndexedProject,
    top: &impl Deref<Target = SparseTop>,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
) -> Option<Value> {
    let (id, path) = id_file?;
    match path_read(project, top, &id.file) {
        PathRead::Unread(kind) => {
            return Some(
                json!({"id": query, "file": id.file, "hash": null, "not_indexed": kind.reason()}),
            );
        }
        PathRead::View(_) => return None,
        PathRead::Folder => {}
    }
    let path = path.as_ref()?;
    let recorded = matches!(project.graph().store().file_by_path(&id.file), Ok(Some(_)));
    if recorded || indexes_path(project.file_source(), project.root(), top, &id.file) {
        return None;
    }
    Some(match read_hash(project, path) {
        Some(hash) => {
            json!({"id": query, "file": id.file, "hash": hash, "not_indexed": NOT_INDEXED})
        }
        None => not_found(query, ""),
    })
}

fn read_hash(project: &IndexedProject, path: &Path) -> Option<String> {
    let bytes = project
        .file_source()
        .read_file(path, u64::MAX)
        .ok()?
        .bytes?;
    Some(bytes_hash(&bytes))
}

fn unanswered(
    project: &IndexedProject,
    top: &impl Deref<Target = SparseTop>,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
    matches: &SymbolMatches,
) -> Value {
    if let Some((id, Some(path))) = id_file {
        if file_stale(project, top, &id.file, path) {
            if let Some(hash) = read_hash(project, path) {
                return json!({"id": query, "file": id.file, "hash": hash, "stale": true});
            }
        }
    }
    not_found(query, &matches.note)
}
