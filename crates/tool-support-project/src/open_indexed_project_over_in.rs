//! `open_indexed_project_over_in`: a project opener for an indexed project over its base stack, from the index folder
//! a request carries.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::server_core::projects::ProjectHandle;

use crate::indexed_project::IndexedProject;

/// Open the project at the canonical `root` over its base stack `bases`, top first, with every layer's index in the
/// data folder `folder` the request carries (spec rule 39; `IndexedProject::open_overlay_in`), as the open-project
/// table's handle; an empty stack opens `root` as a plain index in that folder. A layer with no index in that folder
/// is refused as no index. The error is the answer to the call.
pub fn open_indexed_project_over_in(
    root: &Path,
    bases: &[PathBuf],
    folder: Option<&str>,
) -> Result<Arc<dyn ProjectHandle>, String> {
    Ok(Arc::new(IndexedProject::open_overlay_in(root, bases, folder)?))
}
