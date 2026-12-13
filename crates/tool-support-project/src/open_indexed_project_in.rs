//! `open_indexed_project_in`: the server's project opener for a request that carries its index folder.

use std::path::Path;
use std::sync::Arc;

use ::server_core::projects::ProjectHandle;

use crate::indexed_project::IndexedProject;

/// Open the project at the canonical `root` from the data folder `folder` the request carries (spec rule 39;
/// `IndexedProject::open_in`) as the open-project table's handle. None or blank is the store's default folder; the server process's
/// own data-folder variable is never read. The error is the answer to the call.
pub fn open_indexed_project_in(root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
    Ok(Arc::new(IndexedProject::open_in(root, folder)?))
}
