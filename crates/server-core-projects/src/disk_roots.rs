use repo_state_worktrees::{classify_nested_repository_vcs, NestedVerdict};
use root_api::RootProbe;
use shared_git::default_vcs;
use std::path::{Path, PathBuf};

/// Read repository and schema information without acquiring a project handle.
pub struct DiskRoots;

impl RootProbe for DiskRoots {
    fn canonical(&self, path: &Path) -> PathBuf {
        vcs_worktree::canonical_with_missing_tail(path)
    }

    fn common_dir(&self, path: &Path) -> Option<PathBuf> {
        vcs_worktree::common_dir(&default_vcs(), path)
    }

    fn worktree(&self, path: &Path) -> Option<PathBuf> {
        vcs_worktree::working_copy_root(&default_vcs(), path)
    }

    fn marker_root(&self, path: &Path) -> Option<PathBuf> {
        vcs_worktree::root_by_stat(&default_vcs(), path)
    }

    fn not_nested(&self, path: &Path, ancestor: &Path) -> bool {
        matches!(classify_nested_repository_vcs(&default_vcs(), path, ancestor), NestedVerdict::NotNested)
    }

    fn initialized(&self, root: &Path, folder: Option<&str>) -> bool {
        store_location::is_initialized_in(root, folder)
    }
}
