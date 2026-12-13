//! `answer_symbols_in`: Xiu's A2 answer, the symbols of one file.

use ::graph::disk::path_within_root;
use ::tool_protocol::ProjectHandle;
use ::tool_protocol::{FreshSync, ToolResult};
use ::shared::FileRecord;
use ::tool_support::completeness::used_records;
use ::tool_support::file_symbol_nodes;
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, indexes_path, is_stale, root_relative, symbol_answer_of, SymbolsInAnswer,
    NOT_INDEXED,
};
use ::tool_support::handlers::{answer_json_in_one_state, error_result, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Answers the `file` argument, a repo-relative or absolute path, always as JSON (server spec rule 32). When
/// `fresh_sync` is lent and the file is on disk inside the root, indexed or indexable (`indexes_path`), and stale
/// against its record or without one, the root is caught up once first (rules 36, 55). The answer is then read
/// whole in one state of the index (`symbols_in_read`, rule 54) and ends with that state, then the file when it is
/// stale (`answer_json_in_one_state`, rule 53). Only a missing, non-string or empty `file` is an error, and it names
/// no state.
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
    if let (Some(fresh_sync), Some((path, rel, _))) = (fresh_sync, on_disk(root, file)) {
        let record = project.graph().store().file_by_path(&rel).ok().flatten();
        if (record.is_some() || indexes_path(root, &rel)) && is_stale(record.as_ref(), &path) {
            catch_up(project, fresh_sync);
        }
    }
    answer_json_in_one_state(project, |p| symbols_in_read(p, file))
}

/// The answer for `file` from the index as it is now. A path that leaves the root or is no regular file is the
/// `no_file` miss. A file with no index record that Tessera does not index answers `not_indexed` with its disk hash
/// and no symbols, never stale (rule 35). A stale file, or an indexable one with no record yet, answers `stale: true`
/// with its disk hash and no symbols (rule 36). A fresh file answers each indexed symbol with its lines and byte span
/// in the raw disk bytes. The hash and the byte spans come from one read, so a write during the call never pairs one
/// version's offsets with another's hash. The file used is the file answered.
fn symbols_in_read(project: &IndexedProject, file: &str) -> OneStateAnswer {
    let root = project.root();
    let Some((path, rel, bytes)) = on_disk(root, file) else {
        return answered(&no_file(file, root), Vec::new());
    };
    let record = project.graph().store().file_by_path(&rel).ok().flatten();
    let not_indexed = record.is_none() && !indexes_path(root, &rel);
    let stale = !not_indexed && is_stale(record.as_ref(), &path);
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
    answered(&answer.to_json(), used)
}

/// The real path of `file` inside `root`, its path relative to the canonical root (`root` canonicalized, the form
/// `path_within_root` returns, so a symlinked or Windows verbatim root still matches) in the index's `/`-separated
/// form, and its raw bytes from one read; None when it leaves the root, is no regular file or cannot be read.
pub(super) fn on_disk(root: &Path, file: &str) -> Option<(PathBuf, String, Vec<u8>)> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = root_relative(&std::fs::canonicalize(root).ok()?, &path)?;
    let bytes = std::fs::read(&path).ok()?;
    Some((path, rel, bytes))
}

/// The miss for a `file` that is not a readable file inside `root`: the file as asked, no symbols and no hash (there
/// are no bytes to hash), and the reason in plain words. An answer, not an error.
fn no_file(file: &str, root: &Path) -> Value {
    json!({
        "file": file,
        "symbols": [],
        "not_found": format!("No file \"{file}\" in {}.", root.display()),
    })
}

/// `body` as the one-state answer, with no completeness of its own and `used` as its used files.
fn answered(body: &Value, used: Vec<FileRecord>) -> OneStateAnswer {
    OneStateAnswer::Answer {
        // Serializing a `Value` cannot fail: every key is a string.
        body: serde_json::to_string_pretty(body).unwrap_or_default(),
        tail: String::new(),
        completeness: None,
        used,
    }
}
