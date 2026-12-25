use std::collections::BTreeMap;
use std::path::{Component, Path};

use crate::{Revision, RevisionEntryKind, Vcs, VcsError};

pub fn commit_files(
    vcs: &dyn Vcs,
    dir: &Path,
    commit: &Revision,
    max_file_bytes: u64,
) -> Result<BTreeMap<String, String>, VcsError> {
    Ok(vcs
        .files_at_revision(dir, commit)?
        .into_iter()
        .filter(|entry| matches!(entry.kind(), RevisionEntryKind::File | RevisionEntryKind::ExecutableFile))
        .filter(|entry| entry.size().is_none_or(|size| size <= max_file_bytes))
        .filter_map(|entry| Some((String::from_utf8(entry.path_bytes().to_vec()).ok()?, entry.id)))
        .filter(|(path, _)| stays_inside(path))
        .collect())
}

fn stays_inside(path: &str) -> bool {
    path.split('/').all(|part| !matches!(part, "" | "." | ".."))
        && Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
}
