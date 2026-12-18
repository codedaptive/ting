use std::path::{Component, Path};

use ::shared::git::default_vcs;
use ::shared::FileRecord;

use crate::handlers::xiu::is_stale;

pub fn stale_files(root: &Path, records: &[FileRecord]) -> Vec<String> {
    let stale: Vec<String> = records
        .iter()
        .filter(|record| inside_root(&record.path) && is_stale(Some(record), &root.join(&record.path)))
        .map(|record| record.path.clone())
        .collect();
    if stale.is_empty() {
        return stale;
    }
    let left_out = ::repo_state::left_out_paths(&default_vcs(), root);
    stale.into_iter().filter(|path| !left_out.contains(path)).collect()
}

fn inside_root(path: &str) -> bool {
    Path::new(path).components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
