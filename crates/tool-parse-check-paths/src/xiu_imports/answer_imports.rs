//! `answer_imports`: Xiu's C2 answer, each import statement in one file (server spec rules 54, 57 and 63).

use super::on_disk::{on_disk, OnDisk};
use super::answer_missing::answer_missing;
use super::imports_json;
use crate::xiu_module_path::{inside_root, unsupported_json};
use ::extract::xiu_reads::{imports, ImportsAnswer};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::{FileRecord, Language};
use ::source_files::detect_language;
use ::tool_support::completeness::{stale_files, used_records, Completeness};
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, files_json, indexes_path, is_stale, NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state, required_string, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::Path;

/// Answers the `file` argument, a repo-relative or absolute path, as JSON. A missing, empty or non-string `file` is
/// an error. A path that leaves the root, or that is on disk inside it but is no readable regular file, is a
/// `not_found` miss; a path inside the root that is not on disk is answered as `answer_missing` does. A file on disk
/// that is read as Rust or Python (its record's language, or, for an unrecorded file Tessera indexes, the language
/// detected for it) and that is stale is caught up once when `fresh_sync` is lent (rule 36) and read from disk again
/// after it, answering as `answer_missing` when it is gone; an unrecorded, indexable file is always stale (`is_stale`
/// of no record), so it is caught up too. The answer is then `read_imports` of the file's last read, every store read
/// it is built from taken in one state of the index (rule 54); the decision to catch up reads the record before that
/// state, and the answer reads it again inside it. An answer that carries `files` uses the file's record, so a file
/// still stale after the catch-up gives completeness `stale` and `staleFiles` (rules 53 and 57); `unsupported` uses
/// none.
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
    let Some(rel) = inside_root(root, file) else {
        return no_file(file, root);
    };
    let Some(mut on_file) = on_disk(root, file) else {
        return miss(project, file, &rel, fresh_sync);
    };
    if let (Some(fresh_sync), Some((record, Language::Rust | Language::Python))) =
        (fresh_sync, indexed_language(project, &on_file))
    {
        if is_stale(record.as_ref(), &on_file.0) {
            catch_up(project, fresh_sync);
            let Some(reread) = on_disk(root, file) else {
                return miss(project, file, &on_file.1, None);
            };
            on_file = reread;
        }
    }
    answer_json_in_one_state(project, |project| {
        let value = read_imports(project, &on_file);
        let used = match value.get("files") {
            Some(_) => used_records(project, [on_file.1.as_str()]),
            None => Vec::new(),
        };
        OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&value).unwrap_or_default(),
            tail: String::new(),
            completeness: (!stale_files(project.root(), &used).is_empty()).then(Completeness::default),
            used,
        }
    })
}

/// The answer for the file on disk `on_file`, read in the one state `project` is given in. A file with no index
/// record that Tessera does not index (`indexes_path`) answers `not_indexed` with its disk hash and no imports, never
/// stale (rule 35). A file whose language (its record's, else detected from its name and content) is other than Rust
/// or Python answers `unsupported` (rule 57). A stale file answers `stale: true` with its disk hash and no imports,
/// and a fresh one each import statement of its bytes; the hash and the statements come from those same bytes. The
/// `not_indexed`, stale and fresh answers carry `files` (`files_json` of the file) as the last of their own keys;
/// `unsupported` carries none.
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
    let stale = is_stale(record.as_ref(), path);
    let found = match record.filter(|_| !stale) {
        Some(record) => match imports(&String::from_utf8_lossy(bytes), record.language) {
            ImportsAnswer::Imports(found) => found,
            ImportsAnswer::Unsupported => return unsupported_json(record.language.as_str()),
        },
        None => Vec::new(),
    };
    with_files(project, imports_json(rel, Some(&hash), stale, None, &found), rel)
}

/// The index record of `on_file` with the language it is read as: the record's language, else the one detected from
/// its name and content. None when it has no record and Tessera does not index it (`indexes_path`).
fn indexed_language(project: &IndexedProject, (_, rel, bytes): &OnDisk) -> Option<(Option<FileRecord>, Language)> {
    let root = project.root();
    match project.graph().store().file_by_path(rel).ok().flatten() {
        Some(record) => {
            let language = record.language;
            Some((Some(record), language))
        }
        None if !indexes_path(root, rel) => None,
        None => Some((None, detect_language(rel, Some(&String::from_utf8_lossy(bytes)), None, Some(root)))),
    }
}

/// `value`, the answer for the on-disk file `rel`, ending with `files`: `files_json` of `rel` (rule 57).
fn with_files(project: &IndexedProject, mut value: Value, rel: &str) -> Value {
    value["files"] = files_json(project, &[rel]);
    value
}

/// The answer for `file`, inside the root as the key `rel`, when `on_disk` reads no bytes of it: the `not_found` miss
/// for a path that is on disk (no readable regular file), else `answer_missing` with `fresh_sync`.
fn miss(project: &IndexedProject, file: &str, rel: &str, fresh_sync: Option<&dyn FreshSync>) -> ToolResult {
    let root = project.root();
    if root.join(rel).exists() {
        return no_file(file, root);
    }
    answer_missing(project, rel, fresh_sync)
}

/// The miss for a `file` that leaves `root`, or is on disk inside it but is no readable regular file: the file as
/// asked, no imports and no hash (there are no bytes to hash), and the reason in plain words. An answer, not an
/// error, and given with no index state.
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
