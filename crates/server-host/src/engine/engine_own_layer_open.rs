use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn own_layer_open(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<::store::LayeredStore, ::store::StoreError>> {
        self.state_dir.as_deref().and_then(|state| ::builder::open_own_layer(state, root, folder))
    }
}
