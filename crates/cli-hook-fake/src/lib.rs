//! Workspace and project fixtures for the prompt hook.

use cli_hook_api::FrontloadProbes;
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod engine;
pub use engine::{Engine, State};

/// Workspace manifests, initialized roots and ordered scan results.
#[derive(Default)]
pub struct Probes {
    pub initialized: HashSet<PathBuf>,
    pub workspaces: HashSet<PathBuf>,
    pub subs: Vec<PathBuf>,
    pub calls: RefCell<Vec<(&'static str, PathBuf)>>,
}

impl FrontloadProbes for Probes {
    fn is_initialized(&self, dir: &Path) -> bool {
        self.calls.borrow_mut().push(("initialized", dir.to_path_buf()));
        self.initialized.contains(dir)
    }

    fn looks_like_project_root(&self, dir: &Path) -> bool {
        self.calls.borrow_mut().push(("workspace", dir.to_path_buf()));
        self.workspaces.contains(dir)
    }

    fn find_indexed_subproject_roots(&self, root: &Path) -> Vec<PathBuf> {
        self.calls.borrow_mut().push(("scan", root.to_path_buf()));
        self.subs.iter().filter(|p| p.starts_with(root) && *p != root).cloned().collect()
    }
}

