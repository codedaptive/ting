//! `open_indexed_project`: the server's project opener for indexed projects.

use std::path::Path;
use std::sync::Arc;

use ::server_core::projects::ProjectHandle;

use crate::indexed_project::IndexedProject;

/// Open the project at the canonical `root` the server's open-project table passes (`IndexedProject::open`) as the
/// table's handle: `Arc::new(open_indexed_project)` is a `server::projects::ProjectOpener`. Which root a call is
/// answered from is the caller's decision; this opens the one it is given. The error is the answer to the call.
pub fn open_indexed_project(root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
    Ok(Arc::new(IndexedProject::open(root)?))
}
