//! The stand-in project handle.

use std::path::{Path, PathBuf};
use tool_protocol::ProjectHandle;

/// A project handle that holds nothing but its root, so the table's open, idle close and release run end to end
/// without a database: what the server's tests open (`open_fake_project`). `serve` opens the tools lane's
/// `IndexedProject` instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeProject {
    pub root: PathBuf,
}

impl ProjectHandle for FakeProject {
    fn root(&self) -> &Path {
        &self.root
    }
}
