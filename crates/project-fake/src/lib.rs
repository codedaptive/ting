//! The stand-in project handle.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use tool_protocol::ProjectHandle;

/// A handle that remembers its root without opening a database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeProject {
    pub root: PathBuf,
}

impl ProjectHandle for FakeProject {
    fn root(&self) -> &Path {
        &self.root
    }
}

/// Open any supplied root without accessing the file system.
pub fn open_fake_project() -> Arc<impl Fn(&Path) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync> {
    Arc::new(|root: &Path| Ok(Arc::new(FakeProject { root: root.to_owned() }) as Arc<dyn ProjectHandle>))
}

/// A test table with a process folder, an alternate folder and predictable opener failures.
pub struct Table;

impl tool_protocol::Projects for Table {
    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, Some("process"))
    }

    fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        if root.ends_with("closed") {
            return Err("closed".into());
        }
        match folder {
            None | Some("process" | "other") => open_fake_project()(root),
            Some(name) => Err(format!("unavailable: {name}")),
        }
    }
}
