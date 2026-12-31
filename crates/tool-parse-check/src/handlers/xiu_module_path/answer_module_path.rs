use super::{in_one_state, inside_root, module_path_json, unsupported};
use ::resolve::module_path;
use ::resolve_base::store_context::{MemoBounds, StoreContext};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::git::default_vcs;
use ::shared::{EntryKind, FileRecord, Language};
use ::source_files::detect_language_with;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::completeness::used_records;
use ::tool_support::folder::{sparse_top_of, view_file_bytes, SparseTop};
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, files_json, indexes_path, path_read, stale_unless_left_out, PathRead,
    NOT_INDEXED, NOT_READ,
};
use ::tool_support::handlers::{answer_json_in_one_state_marked, required_string};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::cell::OnceCell;
use std::path::Path;

pub fn answer_module_path(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let (file, language) = match (
        required_string(args, "file"),
        required_string(args, "language"),
    ) {
        (Ok(file), Ok(language)) => (file, language),
        (Err(error), _) | (_, Err(error)) => return error,
    };
    if !matches!(language, "rust" | "python") {
        return unsupported(project, language);
    }
    let root = project.root();
    let files = project.file_source();
    let Some(rel) = inside_root(root, file) else {
        return ToolResult::text(
            json!({
                "file": file,
                "module_path": null,
                "not_found": format!("\"{file}\" is outside the project root {}.", root.display()),
            })
            .to_string(),
        );
    };
    let top = sparse_top_of(&default_vcs(), root);
    let indexable = OnceCell::new();
    let indexes = || *indexable.get_or_init(|| indexes_path(files, root, &top, &rel));
    let hash = match path_read(project, &top, &rel) {
        PathRead::Unread(kind) => {
            return in_one_state(project, unread_json(&rel, language, kind.reason()));
        }
        PathRead::View(bytes) => bytes.map(|bytes| bytes_hash(&bytes)),
        PathRead::Folder => fresh_hash(project, &top, &rel, fresh_sync, indexes),
    };
    answer_json_in_one_state_marked(project, |project| {
        let used = used_records(project, [rel.as_str()]);
        let reason = (used.is_empty() && !indexes()).then_some(NOT_INDEXED);
        let value = read_module_path(
            project,
            &top,
            &rel,
            language,
            hash.as_deref(),
            used.first(),
            reason,
        );
        (value, used)
    })
}

fn fresh_hash(
    project: &IndexedProject,
    top: &SparseTop,
    rel: &str,
    fresh_sync: Option<BudgetedSync<'_>>,
    indexes: impl Fn() -> bool,
) -> Option<String> {
    if let Some(fresh_sync) = fresh_sync {
        let record = project.graph().store().file_by_path(rel).ok().flatten();
        if stale(
            project,
            top,
            rel,
            record.as_ref(),
            &project.root().join(rel),
            indexes,
        ) {
            catch_up(project, fresh_sync);
        }
    }
    view_file_bytes(project, top, rel)
        .ok()
        .flatten()
        .map(|bytes| bytes_hash(&bytes))
}

fn stale(
    project: &IndexedProject,
    top: &SparseTop,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
    indexes: impl Fn() -> bool,
) -> bool {
    match record {
        Some(record) => stale_unless_left_out(project, top, rel, Some(record), path),
        None => {
            stale_unless_left_out(project, top, rel, None, path)
                && project
                    .file_source()
                    .metadata(path)
                    .is_ok_and(|m| m.kind == EntryKind::File)
                && indexes()
        }
    }
}

fn unread_json(rel: &str, language: &str, reason: &str) -> Value {
    json!({"file": rel, "hash": null, "language": language, "module_path": null, "not_indexed": reason})
}

fn read_module_path(
    project: &IndexedProject,
    top: &SparseTop,
    rel: &str,
    language: &str,
    hash: Option<&str>,
    record: Option<&FileRecord>,
    reason: Option<&str>,
) -> Value {
    let mut value = match other_language(
        project,
        rel,
        language,
        hash.is_some(),
        record,
        reason.is_none(),
    ) {
        Some(words) => {
            let mut value = module_path_json(rel, hash, language, None);
            value["not_found"] = json!(words);
            value
        }
        None => {
            let context = StoreContext::with_source(
                project.graph().store(),
                project.root(),
                MemoBounds::default(),
                project.file_source_arc(),
            );
            match module_path(&context, rel, language) {
                Ok(found) => module_path_json(rel, hash, language, found.as_ref()),
                Err(_) => return unread_json(rel, language, NOT_READ),
            }
        }
    };
    if let Some(reason) = reason {
        value["not_indexed"] = json!(reason);
    }
    if hash.is_some() {
        value["files"] = files_json(project, top, &[rel]);
    }
    value
}

fn other_language(
    project: &IndexedProject,
    rel: &str,
    language: &str,
    on_disk: bool,
    record: Option<&FileRecord>,
    indexed: bool,
) -> Option<String> {
    if !on_disk {
        return None;
    }
    match record {
        Some(record) => (record.language.as_str() != language)
            .then(|| format!("{rel} is indexed as {}, not {language}.", record.language)),
        None if indexed => {
            let detected =
                detect_language_with(project.file_source(), rel, None, None, Some(project.root()));
            (detected != Language::Unknown && detected.as_str() != language)
                .then(|| format!("{rel} is a {detected} file, not {language}."))
        }
        None => None,
    }
}
