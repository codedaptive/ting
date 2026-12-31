use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn layered_index_health(&self) -> Result<::shared::IndexHealth, StoreError> {
        self.require_current_pin()?;
        let hidden = shadowed_paths(&self.overlay)?;
        let mut health = self.base.index_health()?;
        let overlay = self.overlay.index_health()?;
        health.needs_reindex.retain(|path| !hidden.contains(path));
        health.parse_errors.retain(|path| !hidden.contains(path));
        health.needs_reindex.extend(overlay.needs_reindex);
        health.parse_errors.extend(overlay.parse_errors);
        health.needs_reindex.sort_unstable();
        health.parse_errors.sort_unstable();
        Ok(health)
    }
}
