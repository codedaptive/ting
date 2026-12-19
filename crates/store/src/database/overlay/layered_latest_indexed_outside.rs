use super::latest_indexed_outside::LatestIndexedOutside;
use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use crate::database::base::store_error::StoreError;

impl LatestIndexedOutside for LayeredStore {
    fn latest_indexed_at_outside(&self, hidden: &dyn Fn(&str) -> bool) -> Result<Option<i64>, StoreError> {
        self.require_current_pin()?;
        let shadowed = shadowed_paths(&self.overlay)?;
        let overlay = self.overlay.latest_indexed_at_outside(hidden)?;
        let base = self.base.latest_indexed_at_outside(&|path| hidden(path) || shadowed.contains(path))?;
        Ok(base.max(overlay))
    }
}
