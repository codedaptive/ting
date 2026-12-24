use super::Engine;
use ::store::StoreError;
use std::path::Path;

impl Engine {
    pub(crate) fn own_layer_built(&self, root: &Path, folder: Option<&str>) -> Option<bool> {
        let state = self.state_dir.as_deref()?;
        ::builder::open_own_layer(state, root, folder)
            .map(|opened| !matches!(opened, Err(StoreError::NoIndex { .. })))
    }
}
