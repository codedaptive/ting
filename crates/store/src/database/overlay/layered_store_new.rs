//! `LayeredStore::new`: stack an opened overlay store over its base.

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use super::shadow_cache::ShadowCache;
use crate::database::base::store::Store;

impl LayeredStore {
    /// The layer of `overlay` over `base`: one deeper than the base, with no `ShadowedReads` built yet.
    /// `LayeredStore::create`, `LayeredStore::open` and `LayeredStore::open_reader` make or check the file before
    /// calling it.
    pub(in crate::database) fn new(overlay: Store, base: Box<dyn OverlayBase>) -> LayeredStore {
        LayeredStore {
            overlay,
            depth: base.layer_depth() + 1,
            base,
            shadow_cache: ShadowCache::new(),
            #[cfg(test)]
            shadow_builds: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}
