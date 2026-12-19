use std::path::{Path, PathBuf};

use super::nearest_source::nearest_source;
use crate::folder::index_folder;
use ::shared::git::canonical_path;
use ::store::location::database_path_in;

pub fn sibling_copy_source(path: &Path, folder: Option<&str>) -> Option<PathBuf> {
    sibling_copy_source_with(path, folder, &nearest_source)
}

pub(super) fn sibling_copy_source_with(
    path: &Path,
    folder: Option<&str>,
    find: &dyn Fn(&Path, Option<&str>) -> Option<(PathBuf, PathBuf)>,
) -> Option<PathBuf> {
    let (worktree, source) = find(&canonical_path(path), folder)?;
    (!database_path_in(&worktree, index_folder(folder).as_deref()).is_file()).then_some(source)
}
