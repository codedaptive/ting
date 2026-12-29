use super::answer_missing::answer_missing;
use super::caught_up_on_disk::caught_up_on_disk;
use super::imports_json;
use super::indexed_language::indexed_language;
use crate::handlers::xiu_module_path::{in_one_state, inside_root, unsupported_json};
use ::extract::xiu_reads::{imports, ImportsAnswer};
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::git::default_vcs;
use ::shared::{FileSource, Language};
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::completeness::used_records;
use ::tool_support::folder::{sparse_top_of, SparseTop};
use ::tool_support::handlers::xiu::{
    bytes_hash, files_json, path_read, root_relative, stale_unless_left_out, PathRead, NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state_marked, required_string};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub(super) type OnDisk = (PathBuf, String, Vec<u8>);

pub fn answer_imports(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let file = match required_string(args, "file") {
        Ok(file) => file,
        Err(error) => return error,
    };
    let root = project.root();
    let Some(rel) = inside_root(root, file) else {
        return no_file(file, root);
    };
    let top = sparse_top_of(&default_vcs(), root);
    let on_file = match path_read(project, &top, &rel) {
        PathRead::Unread(kind) => {
            return in_one_state(
                project,
                imports_json(&rel, None, false, Some(kind.reason()), &[]),
            );
        }
        PathRead::View(None) => return no_file(file, root),
        PathRead::View(Some(bytes)) => (root.join(&rel), rel, bytes),
        PathRead::Folder => match caught_up_on_disk(project, &top, file, &rel, fresh_sync) {
            Ok(on_file) => on_file,
            Err(answer) => return answer,
        },
    };
    answer_json_in_one_state_marked(project, |project| {
        let value = read_imports(project, &top, &on_file);
        let used = match value.get("files") {
            Some(_) => used_records(project, [on_file.1.as_str()]),
            None => Vec::new(),
        };
        (value, used)
    })
}

fn read_imports(project: &IndexedProject, top: &SparseTop, on_file: &OnDisk) -> Value {
    let (path, rel, bytes) = on_file;
    let hash = bytes_hash(bytes);
    let (record, language) = match indexed_language(project, top, on_file) {
        None => {
            return with_files(
                project,
                top,
                imports_json(rel, Some(&hash), false, Some(NOT_INDEXED), &[]),
                rel,
            )
        }
        Some(read) => read,
    };
    if !matches!(language, Language::Rust | Language::Python) {
        return unsupported_json(language.as_str());
    }
    let stale = stale_unless_left_out(project, top, rel, record.as_ref(), path);
    let found = match record.filter(|_| !stale) {
        Some(record) => match imports(&String::from_utf8_lossy(bytes), record.language) {
            ImportsAnswer::Imports(found) => found,
            ImportsAnswer::Unsupported => return unsupported_json(record.language.as_str()),
        },
        None => Vec::new(),
    };
    with_files(
        project,
        top,
        imports_json(rel, Some(&hash), stale, None, &found),
        rel,
    )
}

fn with_files(project: &IndexedProject, top: &SparseTop, mut value: Value, rel: &str) -> Value {
    value["files"] = files_json(project, top, &[rel]);
    value
}

pub(super) fn on_disk(files: &dyn FileSource, root: &Path, file: &str) -> Option<OnDisk> {
    let path = path_within_root_in(files, root, file)?;
    let rel = root_relative(&files.canonicalize(root).ok()?, &path)?;
    let bytes = files.read_file(&path, u64::MAX).ok()?.bytes?;
    Some((path, rel, bytes))
}

pub(super) fn miss(
    project: &IndexedProject,
    top: &SparseTop,
    file: &str,
    rel: &str,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let root = project.root();
    if project.file_source().exists(&root.join(rel)) {
        return no_file(file, root);
    }
    answer_missing(project, top, rel, fresh_sync)
}

fn no_file(file: &str, root: &Path) -> ToolResult {
    ToolResult::text(
        json!({
            "file": file,
            "imports": [],
            "not_found": format!("No file \"{file}\" in {}.", root.display()),
        })
        .to_string(),
    )
}
