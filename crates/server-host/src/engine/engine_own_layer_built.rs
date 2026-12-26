use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn own_layer_built(&self, root: &Path, folder: Option<&str>) -> Option<bool> {
        ::server_core::anchor::own_layer_built_of(&self.own_layer_open(root, folder))
    }
}
