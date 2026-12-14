//! `stale_files`: which of an answer's used files differ on disk from the index or are gone from it.

use std::path::{Component, Path};

use ::shared_model::FileRecord;
use tool_protocol::ProjectHandle;

use tool_support_revision::is_stale;

/// The paths of `records`, in the order given, that are lexically inside `root` (relative, no `..`) and whose file
/// under `root` is stale against its record (`is_stale`: it fails rule 33's hash test, or it is gone from disk): the
/// files rule 53 has the answer list as stale. A path that would reach outside `root` is never listed.
pub fn stale_files(project: &dyn ProjectHandle, records: &[FileRecord]) -> Vec<String> {
    records
        .iter()
        .filter(|record| inside_root(&record.path) && is_stale(project.sources(), Some(record), &project.root().join(&record.path)))
        .map(|record| record.path.clone())
        .collect()
}

/// Whether `path` is relative with no `..`, so joining it to a root stays lexically inside that root.
fn inside_root(path: &str) -> bool {
    Path::new(path).components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
