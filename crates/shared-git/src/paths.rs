//! Resolve all three kinds of path with the same client.

use crate::{canonical_path, canonical_with_missing_tail, nearest_existing_directory, working_copy_root};
use ccvcslib::{OwnRepository, Vcs};
use repo_api::{Answer, RepositoryPaths, WorktreeLink};
use std::path::{Path, PathBuf};

/// Use the caller's environment and deadline for path discovery.
pub struct GitPaths<'a>(pub &'a dyn Vcs);

impl RepositoryPaths for GitPaths<'_> {
    fn worktree_link(&self, dir: &Path) -> Answer<WorktreeLink> {
        use ccvcslib::WorktreeLink as Link;
        Ok(match self.0.worktree_link(dir).map_err(crate::repo_error)? {
            Link::Absent => WorktreeLink::Absent,
            Link::Folder => WorktreeLink::Folder,
            Link::Unknown => WorktreeLink::Unknown,
            Link::Linked { admin, common } => WorktreeLink::Linked { admin, common },
        })
    }

    fn head_watch_paths(&self, dir: &Path) -> Answer<Vec<PathBuf>> {
        self.0.head_watch_paths(dir).map_err(crate::repo_error)
    }

    fn working_copy_root(&self, path: &Path) -> Option<PathBuf> {
        working_copy_root(self.0, path)
    }

    fn common_dir(&self, path: &Path) -> Option<PathBuf> {
        let cwd = nearest_existing_directory(path)?;
        let store = self.0.shared_store(&cwd).ok()?;
        Some(canonical_path(&store))
    }

    fn root_by_stat(&self, path: &Path) -> Option<PathBuf> {
        canonical_with_missing_tail(path)
            .ancestors()
            .find(|dir| {
                matches!(
                    self.0.own_repository(dir),
                    Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
                )
            })
            .map(Path::to_path_buf)
    }
}
