use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub fn relabel(self, branches: Vec<String>) -> Result<LayeredStore, StoreError> {
        if usize::try_from(self.depth) != Ok(branches.len()) {
            return Err(StoreError::Unreadable {
                path: self.overlay.path().to_path_buf(),
                reason: format!("{} branches for {} pinned layers", branches.len(), self.depth),
            });
        }
        self.base.set_layer_branches(&branches);
        Ok(self)
    }
}
