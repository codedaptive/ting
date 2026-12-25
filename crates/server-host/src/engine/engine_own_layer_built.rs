use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn own_layer_built(&self, root: &Path, folder: Option<&str>) -> Option<bool> {
        self.state_dir.as_deref().and_then(|state| ::server_core::anchor::own_layer_built_in(state, root, folder))
    }
}
