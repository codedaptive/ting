//! Session capabilities for tool tests.
use std::path::{Path, PathBuf};
use crate::{FakeProject, Table};
use std::sync::{Arc, Mutex};
use tool_protocol::{FreshSync, FreshSyncError, ToolListing};

/// The tools available to this session.
#[derive(Default)]
pub struct Listing<'a>(pub &'a [&'a str]);

impl ToolListing for Listing<'_> {
    fn is_listed(&self, name: &str) -> bool {
        self.0.contains(&name)
    }
}

/// Record each root before applying its edit, including edits that fail.
pub struct RecordingSync<F> {
    pub roots: Mutex<Vec<PathBuf>>,
    edit: F,
}

impl<F: Fn(&Path) -> Result<usize, FreshSyncError> + Send + Sync> RecordingSync<F> {
    /// Start with an empty history and a caller-supplied edit.
    pub fn new(edit: F) -> Self {
        Self { roots: Mutex::default(), edit }
    }
}

impl<F: Fn(&Path) -> Result<usize, FreshSyncError> + Send + Sync> FreshSync for RecordingSync<F> {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_owned());
        (self.edit)(root)
    }
}

/// Clear the pending change in a checkpoint fixture.
pub fn remove_pending(root: &Path) -> Result<usize, FreshSyncError> {
    remove_edit(root, false)
}

/// Clear an edit if it still exists, counting a repeated sync as unchanged.
pub fn revert_edit(root: &Path) -> Result<usize, FreshSyncError> {
    remove_edit(root, true)
}

fn remove_edit(root: &Path, absent_ok: bool) -> Result<usize, FreshSyncError> {
    match std::fs::remove_file(root.join("pending.rs")) {
        Ok(()) => Ok(1),
        Err(e) if absent_ok && e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(FreshSyncError::Failed(e.to_string())),
    }
}

/// Process one change, optionally restoring its indexed text.
pub fn restore_source<'a>(
    path: &'a str,
    indexed: &'a str,
    catches_up: bool,
) -> impl Fn(&Path) -> Result<usize, FreshSyncError> + 'a {
    move |root| {
        if catches_up {
            std::fs::write(root.join(path), indexed).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        }
        Ok(1)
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
