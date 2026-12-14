use std::path::{Path, PathBuf};
use crate::{Table, FakeProject};
use std::sync::{Arc, Mutex};
use tool_protocol::ToolListing;

/// Exact tool names accepted by the fixture session.
#[derive(Default)]
pub struct Listing(pub &'static [&'static str]);

impl ToolListing for Listing {
    fn is_listed(&self, name: &str) -> bool {
        self.0.contains(&name)
    }
}

/// Undo the pending source edit and record which root the caller supplied.
#[derive(Default)]
pub struct RevertEdit(pub Mutex<Vec<PathBuf>>);

impl tool_protocol::FreshSync for RevertEdit {
    fn sync_now(&self, root: &Path) -> Result<usize, tool_protocol::FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        match std::fs::remove_file(root.join("pending.rs")) {
            Ok(()) => Ok(1),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
            Err(error) => Err(tool_protocol::FreshSyncError::Failed(error.to_string())),
        }
    }
}

/// Register a clean index and add a single pending source in its working tree.
pub fn pending_call(root: &Path, args: serde_json::Value) -> tool_protocol::ToolCall {
    let mut table = Table::default();
    let project = FakeProject::with_rows(root, &Default::default()).unwrap();
    table.register(None, Arc::new(project));
    std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
    tool_protocol::ToolCall {
        project_path: root.into(),
        focus: vec![],
        args: args.as_object().unwrap().clone(),
        anchor: root_api::RepoAnchor { launch_dir: root.into(), root: root.into(), common_dir: None },
        projects: Arc::new(table),
    }
}
