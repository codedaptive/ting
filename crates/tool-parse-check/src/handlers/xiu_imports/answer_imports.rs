use super::answer_missing::answer_missing;
use super::imports_json;
use crate::handlers::xiu_module_path::{in_one_state, inside_root, unsupported_json};
use ::extract::xiu_reads::{imports, ImportsAnswer};
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::{FileRecord, FileSource, Language};
use ::source_files::detect_language_with;
use ::tool_support::completeness::used_records;
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, files_json, indexes_path, root_relative, stale_unless_left_out, unread,
    NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state_marked, required_string};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

type OnDisk = (PathBuf, String, Vec<u8>);

pub fn answer_imports(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let file = match required_string(args, "file") {
        Ok(file) => file,
        Err(error) => return error,
    };
    let root = project.root();
    let files = project.file_source();
    let Some(rel) = inside_root(root, file) else {
        return no_file(file, root);
    };
    if let Some(kind) = unread(project, &rel) {
        return in_one_state(project, imports_json(&rel, None, false, Some(kind.reason()), &[]));
    }
    let Some(mut on_file) = on_disk(files, root, file) else {
        return miss(project, file, &rel, fresh_sync);
    };
    if let (Some(fresh_sync), Some((record, Language::Rust | Language::Python))) =
        (fresh_sync, indexed_language(project, &on_file))
    {
        if stale_unless_left_out(project, &on_file.1, record.as_ref(), &on_file.0) {
            catch_up(project, fresh_sync);
            let Some(reread) = on_disk(files, root, file) else {
                return miss(project, file, &on_file.1, None);
            };
            on_file = reread;
        }
    }
    answer_json_in_one_state_marked(project, |project| {
        let value = read_imports(project, &on_file);
        let used = match value.get("files") {
            Some(_) => used_records(project, [on_file.1.as_str()]),
            None => Vec::new(),
        };
        (value, used)
    })
}

fn read_imports(project: &IndexedProject, on_file: &OnDisk) -> Value {
    let (path, rel, bytes) = on_file;
    let hash = bytes_hash(bytes);
    let (record, language) = match indexed_language(project, on_file) {
        None => return with_files(project, imports_json(rel, Some(&hash), false, Some(NOT_INDEXED), &[]), rel),
        Some(read) => read,
    };
    if !matches!(language, Language::Rust | Language::Python) {
        return unsupported_json(language.as_str());
    }
    let stale = stale_unless_left_out(project, rel, record.as_ref(), path);
    let found = match record.filter(|_| !stale) {
        Some(record) => match imports(&String::from_utf8_lossy(bytes), record.language) {
            ImportsAnswer::Imports(found) => found,
            ImportsAnswer::Unsupported => return unsupported_json(record.language.as_str()),
        },
        None => Vec::new(),
    };
    with_files(project, imports_json(rel, Some(&hash), stale, None, &found), rel)
}

fn indexed_language(project: &IndexedProject, (_, rel, bytes): &OnDisk) -> Option<(Option<FileRecord>, Language)> {
    let root = project.root();
    let files = project.file_source();
    match project.graph().store().file_by_path(rel).ok().flatten() {
        Some(record) => {
            let language = record.language;
            Some((Some(record), language))
        }
        None if !indexes_path(files, root, rel) => None,
        None => {
            let source = String::from_utf8_lossy(bytes);
            Some((None, detect_language_with(files, rel, Some(&source), None, Some(root))))
        }
    }
}

fn with_files(project: &IndexedProject, mut value: Value, rel: &str) -> Value {
    value["files"] = files_json(project, &[rel]);
    value
}

pub(super) fn on_disk(files: &dyn FileSource, root: &Path, file: &str) -> Option<OnDisk> {
    let path = path_within_root_in(files, root, file)?;
    let rel = root_relative(&files.canonicalize(root).ok()?, &path)?;
    let bytes = files.read_file(&path, u64::MAX).ok()?.bytes?;
    Some((path, rel, bytes))
}

fn miss(project: &IndexedProject, file: &str, rel: &str, fresh_sync: Option<&dyn FreshSync>) -> ToolResult {
    let root = project.root();
    if project.file_source().exists(&root.join(rel)) {
        return no_file(file, root);
    }
    answer_missing(project, rel, fresh_sync)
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
