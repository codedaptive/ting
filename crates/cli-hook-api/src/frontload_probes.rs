//! `FrontloadProbes`: the index questions `plan_frontload` asks of the filesystem.

use std::path::{Path, PathBuf};

/// The filesystem probes behind `plan_frontload`; `StoreProbes` answers them from the store.
pub trait FrontloadProbes {
    /// Whether `dir` holds an index.
    fn is_initialized(&self, dir: &Path) -> bool;
    /// Whether `dir` carries a workspace or project manifest.
    fn looks_like_project_root(&self, dir: &Path) -> bool;
    /// The indexed sub-project roots beneath `root`, in scan order.
    fn find_indexed_subproject_roots(&self, root: &Path) -> Vec<PathBuf>;
}
