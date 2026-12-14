//! `answer_module_path`: Xiu's C1 answer, how other files name one file's items (server spec rules 35, 54, 57 and
//! 62).

use super::other_language::other_language;
use super::{inside_root, module_path_json, unsupported};
use ::resolve_paths::module_path;
use ::resolve_base_store::StoreContext;
use ::tool_protocol::ProjectHandle;
use ::tool_protocol::{FreshSync, ToolResult};
use shared_model::FileRecord;
use tool_support_state::{stale_files, used_records};
use tool_support_completeness::Completeness;
use tool_support_revision::{bytes_hash, catch_up, is_stale};
use tool_support_xiu::{files_json, indexes_path, NOT_INDEXED};
use tool_support_answers::{answer_json_in_one_state, OneStateAnswer};
use tool_support_arguments::required_string;
use serde_json::{json, Map, Value};
use std::cell::OnceCell;
use std::path::Path;

/// Answers the `file` argument, a repo-relative or absolute path that need not exist, read as `language`, Tessera's
/// language name. A missing, empty or non-string `file` or `language` is an error; a language other than `rust` or
/// `python` answers `unsupported`, with the index state it is given in. A path that leaves the root (`inside_root`)
/// answers `not_found` with the file as asked. Otherwise, when `fresh_sync` is lent and the file is stale, the root
/// is caught up once (rule 57): the index holds a record and the file differs from it on disk or is gone from disk
/// (`is_stale`), or it holds none and the file is on disk and Tessera indexes it (`indexes_path`). The answer then
/// names the file by its index key, with the hash of its disk bytes read after that catch-up (null when it is not on
/// disk), read in one state of the index: a file on disk that the index reads, or that Tessera would index, as
/// another language answers `not_found`; any other file answers `module_path_json` of `module_path` over the index
/// and the disk. A file with no record that Tessera does not index also carries `not_indexed` (rule 35). A rust or
/// python answer for
/// a file on disk, its `not_found` for another language included, carries `files`, `files_json` of the file in the
/// same state, as the last of its own keys (before `completeness`, `indexState` and `staleFiles`); `unsupported`, the
/// miss outside the root and the answer for a file not on disk carry none. Every answer that names the file uses its
/// record, so a file still stale after the catch-up gives completeness `stale` and `staleFiles` (rules 53 and 57).
/// The answer reads `mod` declarations from disk, the indexed files and an indexed file's language from the store
/// (an unindexed file's language from its name and, for a Shopify theme's JSON, the theme's files on disk).
pub fn answer_module_path(
    project: &dyn ProjectHandle,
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
    let Some(rel) = inside_root(project, file) else {
        return ToolResult::text(
            json!({
                "file": file,
                "module_path": null,
                "not_found": format!("\"{file}\" is outside the project root {}.", root.display()),
            })
            .to_string(),
        );
    };
    // `indexes_path` scans the root for a file on disk, so it runs at most once per call, and only when a file has
    // no record.
    let indexable = OnceCell::new();
    let indexes = || *indexable.get_or_init(|| indexes_path(project, &rel));
    if let Some(fresh_sync) = fresh_sync {
        let record = project.graph().file_by_path(&rel).ok().flatten();
        if stale(project, record.as_ref(), &root.join(&rel), indexes) {
            catch_up(project, fresh_sync);
        }
    }
    let hash = project.sources().path_within_root(root, file)
        .and_then(|path| project.sources().read_unbounded_source(&path).ok())
        .map(|bytes| bytes_hash(&bytes));
    answer_json_in_one_state(project, |project| {
        let used = used_records(project, [rel.as_str()]);
        let value = read_module_path(project, &rel, language, hash.as_deref(), used.first(), indexes);
        OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&value).unwrap_or_default(),
            tail: String::new(),
            completeness: (!stale_files(project, &used).is_empty()).then(Completeness::default),
            used,
        }
    })
}

/// Whether the file at `path` is behind the index: its `record` differs from the disk (`is_stale`), or there is no
/// record and the file is on disk and Tessera indexes it (`indexes`).
fn stale(project: &dyn ProjectHandle, record: Option<&FileRecord>, path: &Path, indexes: impl Fn() -> bool) -> bool {
    match record {
        Some(record) => is_stale(project.sources(), Some(record), path),
        None => project.sources().stat(path).is_ok() && indexes(),
    }
}

/// The answer's object for `rel`, with the disk `hash` (None when not on disk) and the index's `record` of it in the
/// state `project` is given in: `not_found` for another language (`other_language`), else the module path;
/// `not_indexed` when it has no record and Tessera does not index it (`indexes`); `files` when it is on disk.
fn read_module_path(
    project: &dyn ProjectHandle,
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
            let context = StoreContext::with_sources(project.graph(), project.root(), project.sources());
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
