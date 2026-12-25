use std::path::Path;
use std::sync::Arc;

use ::server_core::projects::ProjectHandle;
use ::store::{LayeredStore, OverlayBase};

use super::indexed_project::IndexedProject;

pub fn open_indexed_project_over_own_layer(
    root: &Path,
    own: LayeredStore,
    root_graph: Box<dyn OverlayBase>,
    root_graph_file: &Path,
) -> Result<Arc<dyn ProjectHandle>, String> {
    Ok(Arc::new(IndexedProject::over_own_layer(root, own, root_graph, root_graph_file)))
}
