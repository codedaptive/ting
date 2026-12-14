use crate::FakeProject;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tool_protocol::{ProjectHandle, Projects, ToolListing};

/// A project belongs to one root and data folder. A bare open uses the default folder.
#[derive(Default)]
pub struct Table {
    pub folder: Option<String>,
    pub worktrees: BTreeMap<PathBuf, PathBuf>,
    projects: BTreeMap<(PathBuf, Option<String>), Arc<dyn ProjectHandle>>,
    names: BTreeSet<String>,
    opened: Mutex<Vec<PathBuf>>,
}

impl Table {
    /// Register one empty project in the supplied folder.
    pub fn at(root: impl Into<PathBuf>, folder: Option<&str>) -> Self {
        let mut table = Self::default();
        table.insert(Arc::new(FakeProject::new(root)), folder);
        table
    }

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

impl Projects for Table {
    fn data_folder(&self) -> Option<String> { self.folder.clone() }

    fn select_index(&self, path: &Path, has_builder: bool) -> Option<PathBuf> {
        let limit = has_builder.then(|| self.worktrees.keys().filter(|p| path.starts_with(p)).max()).flatten();
        path.ancestors().take_while(|p| limit.is_none_or(|base| p.starts_with(base)))
            .find(|p| self.projects.contains_key(&(p.to_path_buf(), self.folder.clone()))).map(Path::to_path_buf)
    }

    fn admission(&self, anchor: &tool_protocol::RepoAnchor, root: &Path) -> Option<String> {
        let inside = match &anchor.common_dir {
            Some(common) => self.worktrees.iter().filter(|(dir, _)| root.starts_with(dir))
                .max().is_some_and(|(_, store)| store == common),
            None => root.starts_with(&anchor.root),
        };
        (!inside).then(|| format!("Outside session: {}", root.display()))
    }

    fn mismatch(&self, path: &Path, root: &Path) -> Option<graph_data::WorktreeIndexMismatch> {
        let store = self.worktrees.get(root)?;
        let (tree, other) = self.worktrees.iter().filter(|(p, _)| path.starts_with(p)).max()?;
        (tree != root && other == store).then(|| graph_data::WorktreeIndexMismatch {
            worktree_root: tree.clone(), index_root: root.to_owned(),
        })
    }

    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, self.folder.as_deref())
    }

    fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        self.opened.lock().unwrap().push(root.into());
        self.projects.get(&(root.into(), folder.map(str::to_owned))).cloned()
            .ok_or_else(|| match folder {
                Some(name) => format!("unavailable: {name}"),
                None => format!("No project at {}", root.display()),
            })
    }
}

impl ToolListing for Table {
    fn is_listed(&self, name: &str) -> bool {
        self.names.contains(name)
    }
}

/// Open any supplied root without accessing the file system.
pub fn open_fake_project() -> Arc<impl Fn(&Path) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync> {
    Arc::new(|root: &Path| Ok(Arc::new(FakeProject::new(root)) as Arc<dyn ProjectHandle>))
}
