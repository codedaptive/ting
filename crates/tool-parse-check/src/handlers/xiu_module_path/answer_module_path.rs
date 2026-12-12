//! `answer_module_path`: Xiu's C1 answer, how other files name one file's items (server spec rules 35, 54, 57 and
//! 62).
//!
//! It opens the index and reads files on disk, so it has no unit test: the integration tests of
//! crates/tool-parse-check/tests/parse_check/xiu_module_path.rs prove it.

use super::{inside_root, module_path_json, unsupported};
use ::graph::disk::path_within_root;
use ::resolve::module_path;
use ::resolve_base::store_context::StoreContext;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::{FileRecord, Language};
use ::source_files::detect_language;
use ::tool_support::completeness::used_records;
use ::tool_support::handlers::xiu::{bytes_hash, catch_up, files_json, indexes_path, is_stale, NOT_INDEXED};
use ::tool_support::handlers::{answer_json_in_one_state_marked, required_string};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::cell::OnceCell;
use std::path::Path;

pub fn answer_module_path(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let (file, language) = match (required_string(args, "file"), required_string(args, "language")) {
        (Ok(file), Ok(language)) => (file, language),
        (Err(error), _) | (_, Err(error)) => return error,
    };
    if !matches!(language, "rust" | "python") {
        return unsupported(project, language);
    }
    let root = project.root();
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
    let indexable = OnceCell::new();
    let indexes = || *indexable.get_or_init(|| indexes_path(root, &rel));
    if let Some(fresh_sync) = fresh_sync {
        let record = project.graph().store().file_by_path(&rel).ok().flatten();
        if stale(record.as_ref(), &root.join(&rel), indexes) {
            catch_up(project, fresh_sync);
        }
    }
    let hash = path_within_root(root, file)
        .filter(|path| path.is_file())
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| bytes_hash(&bytes));
    answer_json_in_one_state_marked(project, |project| {
        let used = used_records(project, [rel.as_str()]);
        let value = read_module_path(project, &rel, language, hash.as_deref(), used.first(), indexes);
        (value, used)
    })
}

/// Whether the file at `path` is behind the index: its `record` differs from the disk (`is_stale`), or there is no
/// record and the file is on disk and Tessera indexes it (`indexes`).
fn stale(record: Option<&FileRecord>, path: &Path, indexes: impl Fn() -> bool) -> bool {
    match record {
        Some(record) => is_stale(Some(record), path),
        None => path.is_file() && indexes(),
    }
}

/// The answer's object for `rel`, with the disk `hash` (None when not on disk) and the index's `record` of it in the
/// state `project` is given in: `not_found` for another language (`other_language`), else the module path;
/// `not_indexed` when it has no record and Tessera does not index it (`indexes`); `files` when it is on disk.
fn read_module_path(
    project: &IndexedProject,
    rel: &str,
    language: &str,
    hash: Option<&str>,
    record: Option<&FileRecord>,
    indexes: impl Fn() -> bool,
) -> Value {
    let indexed = record.is_some() || indexes();
    let mut value = match other_language(project, rel, language, hash.is_some(), record, indexed) {
        Some(words) => {
            let mut value = module_path_json(rel, hash, language, None);
            value["not_found"] = json!(words);
            value
        }
        None => {
            let context = StoreContext::new(project.graph().store(), project.root());
            module_path_json(rel, hash, language, module_path(&context, rel, language).as_ref())
        }
    };
    if !indexed {
        value["not_indexed"] = json!(NOT_INDEXED);
    }
    if hash.is_some() {
        value["files"] = files_json(project, &[rel]);
    }
    value
}

/// Why `rel`, on disk when `on_disk`, is not a `language` file, in plain words: its `record` reads it as another
/// language, or it has no record and Tessera would index it (`indexed`) as another. None for a file not on disk, and
/// for one read as `language` or as no language Tessera indexes.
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
        None => {
            let detected = detect_language(rel, None, None, Some(project.root()));
            (indexed && detected != Language::Unknown && detected.as_str() != language)
                .then(|| format!("{rel} is a {detected} file, not {language}."))
        }
    }
}
