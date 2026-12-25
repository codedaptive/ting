use std::path::Path;
use std::sync::Arc;

use ::server_core::projects::ProjectHandle;
use ::store::{LayeredStore, OverlayBase};

use super::indexed_project::IndexedProject;

pub fn open_indexed_project_over_own_layer(
    root: &Path,
    own: LayeredStore,
    base: Box<dyn OverlayBase>,
) -> Result<Arc<dyn ProjectHandle>, String> {
    Ok(Arc::new(IndexedProject::over_own_layer(root, own, base)))
}
