//! The pinned roots the registry lists (fork 4fdda779 pinned-open.ts:64-72).

use builder::registry::{list_registered_projects, PROJECT_FLAG_PINNED};
use std::path::{Path, PathBuf};

/// The root of every record under `state_dir` whose flags carry `PROJECT_FLAG_PINNED`, in the registry's order
/// (sorted by root). A registry that cannot be read lists none.
pub fn pinned_roots_from_registry(state_dir: &Path) -> Vec<PathBuf> {
    list_registered_projects(state_dir)
        .into_iter()
        .filter(|rec| rec.flags & PROJECT_FLAG_PINNED != 0)
        .map(|rec| PathBuf::from(rec.root))
        .collect()
}
