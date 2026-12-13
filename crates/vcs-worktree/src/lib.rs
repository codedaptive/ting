//! Resolve checkout paths using the caller's version control client.
use ccvcslib::{OwnRepository, Vcs};
use shared_paths::{canonical_path, resolve_path};
use std::path::{Path, PathBuf};

mod canonical_with_missing_tail;
mod nearest_existing_directory;
mod is_same_or_below;
mod working_copy_root;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use nearest_existing_directory::nearest_existing_directory;
pub use is_same_or_below::is_same_or_below;
pub use working_copy_root::working_copy_root;

/// Find the shared store from an existing file, a directory or a missing descendant.
pub fn common_dir(vcs: &dyn Vcs, path: &Path) -> Option<PathBuf> {
    let cwd = nearest_existing_directory(path)?;
    vcs.shared_store(&cwd).ok().map(|store| canonical_path(&store))
}

/// Walk the real ancestors to the first checkout marker, without spawning a process.
pub fn root_by_stat(vcs: &dyn Vcs, path: &Path) -> Option<PathBuf> {
    canonical_with_missing_tail(path)
        .ancestors()
        .find(|dir| matches!(vcs.own_repository(dir), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)))
        .map(Path::to_path_buf)
}

/// Check the exact directory, without walking up from a missing or inaccessible store.
pub fn is_common_store(vcs: &dyn Vcs, dir: &Path) -> bool {
    vcs.shared_store(dir).is_ok_and(|store| canonical_path(&store) == canonical_path(dir))
}
