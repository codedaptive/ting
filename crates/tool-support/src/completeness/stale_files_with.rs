use std::path::{Component, Path};

use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};

use crate::folder::sparse_top_of;
use crate::handlers::xiu::stale_unless_left_out_with;

pub fn stale_files_with(files: &dyn FileSource, root: &Path, records: &[FileRecord]) -> Vec<String> {
    if records.is_empty() {
        return Vec::new();
    }
    let vcs = default_vcs();
    let top = sparse_top_of(&vcs, root);
    records
        .iter()
        .filter(|record| {
            inside_root(&record.path)
                && stale_unless_left_out_with(
                    &vcs,
                    files,
                    &top,
                    &record.path,
                    Some(record),
                    &root.join(&record.path),
                )
        })
        .map(|record| record.path.clone())
        .collect()
}

fn inside_root(path: &str) -> bool {
    Path::new(path).components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
