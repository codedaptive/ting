use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::completeness::used_records;
use ::tool_support::file_symbol_nodes;
use ::tool_support::folder::{sparse_top_of, SparseTop};
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, indexes_path, path_read, root_relative, stale_unless_left_out,
    symbol_answer_of, PathRead, SymbolsInAnswer, NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state_marked, error_result};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Component, Path, PathBuf};

pub fn answer_symbols_in(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let Some(file) = args
        .get("file")
        .and_then(Value::as_str)
        .filter(|file| !file.is_empty())
    else {
        return error_result("file must be a non-empty string");
    };
    let root = project.root();
    let files = project.file_source();
    let top = sparse_top_of(&default_vcs(), root);
    if let Some(rel) = lexical_relative(files, root, file) {
        match path_read(project, &top, &rel) {
            PathRead::Folder => {}
            PathRead::View(bytes) => {
                return answer_json_in_one_state_marked(project, |p| match &bytes {
                    Some(bytes) => symbols_in_view(p, &rel, bytes),
                    None => (no_file(file, root), Vec::new()),
                });
            }
            PathRead::Unread(kind) => {
                return answer_json_in_one_state_marked(project, |_| {
                    (
                        json!({"file": rel, "hash": null, "not_indexed": kind.reason(), "symbols": []}),
                        Vec::new(),
                    )
                });
            }
        }
    }
    if let (Some(fresh_sync), Some((path, rel, _))) = (fresh_sync, on_disk(files, root, file)) {
        let record = project.graph().store().file_by_path(&rel).ok().flatten();
        if (record.is_some() || indexes_path(files, root, &top, &rel))
            && stale_unless_left_out(project, &top, &rel, record.as_ref(), &path)
        {
            catch_up(project, fresh_sync);
        }
    }
    answer_json_in_one_state_marked(project, |p| symbols_in_read(p, &top, file))
}

fn symbols_in_read(project: &IndexedProject, top: &SparseTop, file: &str) -> (Value, Vec<FileRecord>) {
    let root = project.root();
    let files = project.file_source();
    let Some((path, rel)) = located(files, root, file) else {
        return (no_file(file, root), Vec::new());
    };
    let Some(bytes) = file_bytes(files, &path) else {
        return (no_file(file, root), Vec::new());
    };
    let record = project.graph().store().file_by_path(&rel).ok().flatten();
    let not_indexed = record.is_none() && !indexes_path(files, root, top, &rel);
    let stale = !not_indexed && stale_unless_left_out(project, top, &rel, record.as_ref(), &path);
    symbols_answer(project, &rel, &bytes, stale, not_indexed)
}

fn symbols_in_view(project: &IndexedProject, rel: &str, bytes: &[u8]) -> (Value, Vec<FileRecord>) {
    let record = project.graph().store().file_by_path(rel).ok().flatten();
    symbols_answer(project, rel, bytes, false, record.is_none())
}

fn symbols_answer(
    project: &IndexedProject,
    rel: &str,
    bytes: &[u8],
    stale: bool,
    not_indexed: bool,
) -> (Value, Vec<FileRecord>) {
    let hash = bytes_hash(bytes);
    let symbols = if stale || not_indexed {
        Vec::new()
    } else {
        file_symbol_nodes(project.graph(), rel)
            .iter()
            .map(|node| symbol_answer_of(node, Some(bytes), &hash, false))
            .collect()
    };
    let used = used_records(project, [rel]);
    let answer = SymbolsInAnswer {
        file: rel.into(),
        hash,
        stale,
        not_indexed: not_indexed.then(|| NOT_INDEXED.into()),
        symbols,
    };
    (answer.to_json(), used)
}

fn lexical_relative(files: &dyn FileSource, root: &Path, file: &str) -> Option<String> {
    let path = Path::new(file);
    let relative = if path.is_absolute() {
        path.strip_prefix(root)
            .ok()
            .or_else(|| path.strip_prefix(files.canonicalize(root).ok()?).ok())?
    } else {
        path
    };
    let mut normalized = PathBuf::new();
    for part in relative.components() {
        match part {
            Component::Normal(name) => normalized.push(name),
            Component::CurDir => {}
            Component::ParentDir if normalized.pop() => {}
            _ => return None,
        }
    }
    root_relative(root, &root.join(normalized)).filter(|rel| !rel.is_empty())
}

fn located(files: &dyn FileSource, root: &Path, file: &str) -> Option<(PathBuf, String)> {
    let path = path_within_root_in(files, root, file)?;
    let rel = root_relative(&files.canonicalize(root).ok()?, &path)?;
    Some((path, rel))
}

fn file_bytes(files: &dyn FileSource, path: &Path) -> Option<Vec<u8>> {
    files.read_file(path, u64::MAX).ok()?.bytes
}

pub(super) fn on_disk(
    files: &dyn FileSource,
    root: &Path,
    file: &str,
) -> Option<(PathBuf, String, Vec<u8>)> {
    let (path, rel) = located(files, root, file)?;
    let bytes = file_bytes(files, &path)?;
    Some((path, rel, bytes))
}

fn no_file(file: &str, root: &Path) -> Value {
    json!({
        "file": file,
        "symbols": [],
        "not_found": format!("No file \"{file}\" in {}.", root.display()),
    })
}
