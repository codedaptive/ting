use crate::FakeProject;
use root_memory::MemoryRoots;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tool_protocol::ProjectHandle;

/// Open any supplied root without accessing the file system.
pub fn open_fake_project() -> Arc<impl Fn(&Path) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync> {
    Arc::new(|root: &Path| Ok(Arc::new(FakeProject::new(root)) as Arc<dyn ProjectHandle>))
}

type Key = (PathBuf, Option<String>);

/// A project table that records both successful opens and refusals.
#[derive(Default)]
pub struct Table {
    names: BTreeSet<String>,
    entries: BTreeMap<Key, Arc<dyn ProjectHandle>>,
    pub roots: MemoryRoots,
    pub opens: Mutex<Vec<Key>>,
}

impl tool_protocol::ToolListing for Table {
    fn is_listed(&self, name: &str) -> bool { self.names.contains(name) }
}

impl Table {
    /// Include a tool in the session listing.
    pub fn list(&mut self, name: &str) { self.names.insert(name.into()); }

    /// Requested roots in order, including failed opens.
    pub fn roots(&self) -> Vec<PathBuf> {
        self.opens.lock().unwrap().iter().map(|(root, _)| root.clone()).collect()
    }

    /// Register the root in the default and alternate folders.
    pub fn at(root: &Path) -> Self {
        let mut table = Self::default();
        for folder in [None, Some("other")] {
            table.register(folder, Arc::new(FakeProject::new(root)));
        }
        table
    }

    /// Replace only the given root and folder, making the index discoverable.
    pub fn register(&mut self, folder: Option<&str>, project: Arc<dyn ProjectHandle>) {
        let key = (project.root().to_owned(), folder.map(str::to_owned));
        self.roots.indexes.insert(key.clone());
        self.entries.insert(key, project);
    }
}

impl tool_protocol::Projects for Table {
    fn root_probe(&self) -> &dyn root_api::RootProbe { &self.roots }

    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, None)
    }

    fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        let key = (root.to_owned(), folder.map(str::to_owned));
        self.opens.lock().unwrap().push(key.clone());
        self.entries.get(&key).cloned().ok_or_else(|| match folder {
            Some(name) => format!("unavailable: {name}"),
            None => format!("unregistered project {}", root.display()),
        })
    }
}
