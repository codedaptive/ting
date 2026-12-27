use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::{FileRecord, FileSource};
use ::tool_support::completeness::used_records;
use ::tool_support::file_symbol_nodes;
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, indexes_path, root_relative, stale_unless_left_out,
    symbol_answer_of, SymbolsInAnswer, NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state_marked, error_result};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub fn answer_symbols_in(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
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
    if let (Some(fresh_sync), Some((path, rel, _))) = (fresh_sync, on_disk(files, root, file)) {
        let record = project.graph().store().file_by_path(&rel).ok().flatten();
        if (record.is_some() || indexes_path(files, root, &rel))
            && stale_unless_left_out(project, &rel, record.as_ref(), &path)
        {
            catch_up(project, fresh_sync);
        }
    }
    answer_json_in_one_state_marked(project, |p| symbols_in_read(p, file))
}

fn symbols_in_read(project: &IndexedProject, file: &str) -> (Value, Vec<FileRecord>) {
    let root = project.root();
    let files = project.file_source();
    let Some((path, rel, bytes)) = on_disk(files, root, file) else {
        return (no_file(file, root), Vec::new());
    };
    let record = project.graph().store().file_by_path(&rel).ok().flatten();
    let not_indexed = record.is_none() && !indexes_path(files, root, &rel);
    let stale = !not_indexed && stale_unless_left_out(project, &rel, record.as_ref(), &path);
    let hash = bytes_hash(&bytes);
    let symbols = if stale || not_indexed {
        Vec::new()
    } else {
        file_symbol_nodes(project.graph(), &rel)
            .iter()
            .map(|node| symbol_answer_of(node, Some(&bytes), &hash, false))
            .collect()
    };
    let used = used_records(project, [rel.as_str()]);
    let answer = SymbolsInAnswer {
        file: rel,
        hash,
        stale,
        not_indexed: not_indexed.then(|| NOT_INDEXED.into()),
        symbols,
    };
    (answer.to_json(), used)
}

pub(super) fn on_disk(files: &dyn FileSource, root: &Path, file: &str) -> Option<(PathBuf, String, Vec<u8>)> {
    let path = path_within_root_in(files, root, file)?;
    let rel = root_relative(&files.canonicalize(root).ok()?, &path)?;
    let bytes = files.read_file(&path, u64::MAX).ok()?.bytes?;
    Some((path, rel, bytes))
}

fn no_file(file: &str, root: &Path) -> Value {
    json!({
        "file": file,
        "symbols": [],
        "not_found": format!("No file \"{file}\" in {}.", root.display()),
    })
}
