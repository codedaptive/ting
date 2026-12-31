use std::sync::atomic::Ordering;

use super::layered_store::LayeredStore;

impl LayeredStore {
    pub(in crate::database) fn clear_caches_on_reconnect(&self) {
        let generation = self.overlay.memo_generation.load(Ordering::SeqCst);
        if self.cache_generation.load(Ordering::SeqCst) == generation {
            return;
        }
        self.shadow_cache.clear();
        self.hidden_edges_memo.clear();
        self.parsed_counts_memo.clear();
        self.cache_generation.store(generation, Ordering::SeqCst);
    }
}
