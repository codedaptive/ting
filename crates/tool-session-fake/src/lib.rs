//! A session holding caller-supplied projects and tool names in memory.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tool_protocol::{ProjectHandle, Projects, ToolListing};

/// A project belongs to one root and data folder. A bare open uses the default folder.
#[derive(Default)]
pub struct Session {
    projects: BTreeMap<(PathBuf, Option<String>), Arc<dyn ProjectHandle>>,
    names: BTreeSet<String>,
    opened: Mutex<Vec<PathBuf>>,
}

impl Session {
    /// Register a handle, replacing any prior handle for this root and folder.
    pub fn insert(&mut self, project: Arc<dyn ProjectHandle>, folder: Option<&str>) {
        self.projects.insert((project.root().into(), folder.map(str::to_owned)), project);
    }

    /// Include the exact supplied name in this session's listing.
    pub fn list(&mut self, name: &str) {
        self.names.insert(name.into());
    }

    /// Return requested roots in order, including failed opens.
    pub fn roots(&self) -> Vec<PathBuf> {
        self.opened.lock().unwrap().clone()
    }
}

impl Projects for Session {
    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, None)
    }

    fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        self.opened.lock().unwrap().push(root.into());
        self.projects.get(&(root.into(), folder.map(str::to_owned))).cloned()
            .ok_or_else(|| format!("No project at {} in folder {folder:?}", root.display()))
    }
}

impl ToolListing for Session {
    fn is_listed(&self, name: &str) -> bool {
        self.names.contains(name)
    }
}
