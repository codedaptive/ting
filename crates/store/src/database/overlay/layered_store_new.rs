use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use super::shadow_cache::ShadowCache;
use crate::database::base::store::Store;

impl LayeredStore {
    pub(in crate::database) fn new(overlay: Store, base: Arc<dyn OverlayBase>) -> LayeredStore {
        Self::new_sharing(overlay, base, Arc::new(ShadowCache::new()))
    }
}
