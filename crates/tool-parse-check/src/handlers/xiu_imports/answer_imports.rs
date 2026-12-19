//! `answer_imports`: Xiu's C2 answer, each import statement in one file (server spec rules 54, 57 and 63).
//!
//! The answer opens the index and reads files on disk: the integration tests of
//! crates/tool-parse-check/tests/parse_check/xiu_imports.rs prove it. `answer_imports_tests` proves `on_disk`'s key
//! under a symlinked root.

use super::answer_missing::answer_missing;
use super::imports_json;
use crate::handlers::xiu_module_path::{inside_root, unsupported_json};
use ::extract::xiu_reads::{imports, ImportsAnswer};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::{FileRecord, Language};
use ::source_files::detect_language;
use ::tool_support::completeness::used_records;
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, files_json, indexes_path, is_stale, root_relative, NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state_marked, required_string};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// A file read from disk: its real path, its index key and its raw bytes, from one read.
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
    answer_json_in_one_state_marked(project, |project| {
        let value = read_imports(project, &on_file);
        let used = match value.get("files") {
            Some(_) => used_records(project, [on_file.1.as_str()]),
            None => Vec::new(),
        };
        (value, used)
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

/// The real path of `file` inside `root`, its path relative to the canonical root (`root` canonicalized, the form
/// `path_within_root` returns, so a symlinked or Windows verbatim root still matches) in the index's `/`-separated
/// form, and its raw bytes from one read; None when it leaves the root, is not on disk, is no regular file or cannot
/// be read.
pub(super) fn on_disk(root: &Path, file: &str) -> Option<OnDisk> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = root_relative(&std::fs::canonicalize(root).ok()?, &path)?;
    let bytes = std::fs::read(&path).ok()?;
    Some((path, rel, bytes))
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
