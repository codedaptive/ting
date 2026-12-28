use super::{bytes_hash, indexes_path, left_out_flat, stale_unless_left_out};
use crate::completeness::stale_files_with;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

pub fn files_json(project: &IndexedProject, paths: &[&str]) -> Value {
    let files = project.file_source();
    let distinct: BTreeSet<&str> = paths.iter().copied().collect();
    let entries: Vec<Value> = distinct
        .into_iter()
        .map(|file| {
            if left_out_flat(project, file) {
                return json!({"file": file, "hash": null, "stale": false});
            }
            match path_within_root_in(files, project.root(), file) {
                Some(path) => json!({
                    "file": file,
                    "hash": files.read_file(&path, u64::MAX).ok().and_then(|read| read.bytes).map(|bytes| bytes_hash(&bytes)),
                    "stale": disk_stale(project, file, &path),
                }),
                None => json!({"file": file, "hash": null, "stale": gone_stale(project, file)}),
            }
        })
        .collect();
    Value::Array(entries)
}

fn disk_stale(project: &IndexedProject, file: &str, path: &Path) -> bool {
    let record = project.graph().store().file_by_path(file).ok().flatten();
    if record.is_none() && !indexes_path(project.file_source(), project.root(), file) {
        return false;
    }
    stale_unless_left_out(project, file, record.as_ref(), path)
}

fn gone_stale(project: &IndexedProject, file: &str) -> bool {
    project
        .graph()
        .store()
        .file_by_path(file)
        .ok()
        .flatten()
        .is_some_and(|record| !stale_files_with(project.file_source(), project.root(), &[record]).is_empty())
}
