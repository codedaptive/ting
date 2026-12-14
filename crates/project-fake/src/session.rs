//! Session capabilities for tool tests.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tool_protocol::{FreshSync, FreshSyncError, ToolListing};

/// The tools available to this session.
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
    std::fs::remove_file(root.join("pending.rs")).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
    Ok(1)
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

/// Seed an indexed file and edit its source, so a sync can restore the original bytes.
pub fn pending_project(root: &Path) -> std::sync::Arc<crate::FakeProject> {
    let file = crate::test_graph::source_record("pending.rs", "", 0);
    let rows = graph_api::StoreBatch { files: &[file], ..Default::default() };
    let mut project = crate::FakeProject::with_rows(root, &rows).unwrap();
    project.sources.insert(root.join("pending.rs"), "fn pending() {}", 1);
    std::sync::Arc::new(project)
}
