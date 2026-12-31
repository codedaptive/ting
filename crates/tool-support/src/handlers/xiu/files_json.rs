use super::{bytes_hash, indexes_path, path_read, stale_unless_left_out, PathRead};
use crate::completeness::stale_records_with;
use crate::folder::{view_file_bytes, SparseTop};
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

pub fn files_json(project: &IndexedProject, top: &SparseTop, paths: &[&str]) -> Value {
    let files = project.file_source();
    let distinct: BTreeSet<&str> = paths.iter().copied().collect();
    let entries: Vec<Value> = distinct
        .into_iter()
        .map(|file| {
            let (bytes, stale) = match path_read(project, top, file) {
                PathRead::Unread(_) => (None, false),
                PathRead::View(bytes) => (bytes, false),
                PathRead::Folder => {
                    let bytes = view_file_bytes(project, top, file).ok().flatten();
                    let stale = match path_within_root_in(files, project.root(), file) {
                        Some(path) => disk_stale(project, top, file, &path),
                        None => bytes.is_none() && gone_stale(project, top, file),
                    };
                    (bytes, stale)
                }
            };
            let hash = bytes.as_deref().map(bytes_hash);
            json!({"file": file, "hash": hash, "stale": stale})
        })
        .collect();
    Value::Array(entries)
}

fn disk_stale(project: &IndexedProject, top: &SparseTop, file: &str, path: &Path) -> bool {
    let record = project.graph().store().file_by_path(file).ok().flatten();
    if record.is_none() && !indexes_path(project.file_source(), project.root(), top, file) {
        return false;
    }
    stale_unless_left_out(project, top, file, record.as_ref(), path)
}

fn gone_stale(project: &IndexedProject, top: &SparseTop, file: &str) -> bool {
    project.graph().store().file_by_path(file).ok().flatten().is_some_and(|record| {
        !stale_records_with(project.file_source(), project.root(), top, &[record]).is_empty()
    })
}
