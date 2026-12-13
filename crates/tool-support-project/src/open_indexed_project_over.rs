//! `open_indexed_project_over`: a project opener for an indexed project over its base stack.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::server_core::projects::ProjectHandle;

use crate::indexed_project::IndexedProject;

/// Open the project at the canonical `root` over its base stack `bases`, top first (`IndexedProject::open_overlay`),
/// as the open-project table's handle, for a `ProjectOpener` closure that knows the root's stack; an empty stack
/// opens `root` as a plain index. The error is the answer to the call.
pub fn open_indexed_project_over(root: &Path, bases: &[PathBuf]) -> Result<Arc<dyn ProjectHandle>, String> {
    Ok(Arc::new(IndexedProject::open_overlay(root, bases)?))
}
