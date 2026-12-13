//! `files_json`: the `files` array of a Xiu Part B and Part C answer (server spec rule 57).
//!
//! It reads files on disk and the index's store, so it has no unit test. The integration tests in
//! `crates/tessera/tests/tools/xiu_references.rs` (`zit_xiu_references_rust`, `zit_xiu_references_python`,
//! `zit_xiu_references_stale_file_omits_places`), `xiu_reachable.rs` and `xiu_orphaned_by.rs` prove it through B1-B3,
//! and `crates/tool-parse-check/tests/parse_check/xiu_module_path.rs` and `xiu_imports.rs` through C1 (module-path)
//! and C2 (imports); `zit_xiu_imports_unindexed_on_disk` proves that a file Tessera does not index is not stale.

use crate::indexes_path;
use graph::disk::path_within_root;
use serde_json::{json, Value};
use server_core::projects::ProjectHandle;
use std::collections::BTreeSet;
use std::path::Path;
use tool_support_project::IndexedProject;
use tool_support_revision::{bytes_hash, is_stale};
use tool_support_state::stale_files;

/// One `{"file", "hash", "stale"}` entry per distinct path of `paths`, in path order (rule 33's hash and `stale`):
/// `hash` is `bytes_hash` of the file's disk bytes, or null when it cannot be read, and `stale` is `disk_stale`. A
/// path whose real location is not under the root has a null hash; it is stale only when the index holds a record for
/// it and `stale_files` lists it (a used file gone from disk).
pub fn files_json(project: &IndexedProject, paths: &[&str]) -> Value {
    let distinct: BTreeSet<&str> = paths.iter().copied().collect();
    let entries: Vec<Value> = distinct
        .into_iter()
        .map(|file| match path_within_root(project.root(), file) {
            Some(path) => json!({
                "file": file,
                "hash": std::fs::read(&path).ok().map(|bytes| bytes_hash(&bytes)),
                "stale": disk_stale(project, file, &path),
            }),
            None => json!({"file": file, "hash": null, "stale": gone_stale(project, file)}),
        })
        .collect();
    Value::Array(entries)
}

/// `is_stale` of the file at `path` against the record the index holds now for `file` (as `file_stale` gives it), save
/// that a file with no record which `indexes_path` rejects is never stale (server spec rules 35 and 63): Tessera does
/// not index it, so there is nothing for it to be stale against.
fn disk_stale(project: &IndexedProject, file: &str, path: &Path) -> bool {
    let record = project.graph().store().file_by_path(file).ok().flatten();
    if record.is_none() && !indexes_path(project.root(), file) {
        return false;
    }
    is_stale(record.as_ref(), path)
}

/// Whether the index holds a record for `file` and `stale_files` lists it.
fn gone_stale(project: &IndexedProject, file: &str) -> bool {
    project
        .graph()
        .store()
        .file_by_path(file)
        .ok()
        .flatten()
        .is_some_and(|record| !stale_files(project.root(), &[record]).is_empty())
}
