use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use super::keyed_memo::KeyedMemo;
use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use super::shadow_cache::ShadowCache;
use crate::database::base::store::Store;

impl LayeredStore {
    pub(in crate::database) fn new_sharing(
        overlay: Store,
        base: Arc<dyn OverlayBase>,
        shadow_cache: Arc<ShadowCache>,
    ) -> LayeredStore {
        LayeredStore {
            cache_generation: AtomicU64::new(overlay.memo_generation.load(Ordering::SeqCst)),
            overlay,
            depth: base.layer_depth() + 1,
            base,
            shadow_cache,
            hidden_edges_memo: KeyedMemo::new(),
            parsed_counts_memo: KeyedMemo::new(),
            #[cfg(test)]
            shadow_builds: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}
