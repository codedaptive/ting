use super::Engine;
use ::builder::layer_finished;
use ::builder::registry::{project_layer_of, ProjectKind};
use std::path::Path;

impl Engine {
    pub(crate) fn overlay_built_on_disk(&self, root: &Path, folder: Option<&str>) -> Option<bool> {
        let state = self.state_dir.as_deref()?;
        project_layer_of(state, root).filter(|layer| layer.kind == ProjectKind::Overlay)?;
        Some(layer_finished(state, root, folder))
    }
}
