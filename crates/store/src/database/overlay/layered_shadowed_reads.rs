use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn shadowed_reads(&self) -> Result<Arc<ShadowedReads>, StoreError> {
        self.clear_caches_on_reconnect();
        self.require_current_pin()?;
        let key = (self.base.content_chain()?, self.overlay.content_revision()?);
        self.shadow_cache.get_or_build(key, || self.unpinned_shadow())
    }
}
