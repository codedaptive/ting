//! `StoreContext::forget_supertypes`.

use std::sync::atomic::Ordering;

use super::StoreContext;

impl StoreContext<'_> {
    /// Drops the remembered `get_supertype_nodes` and `get_unresolved_supertype_names` answers of each node in
    /// `node_ids`: the store driver calls it with the sources of the `extends`/`implements` edges it wrote and the
    /// from-nodes of the `extends`/`implements` rows it deleted, so the next read of those nodes goes to the store.
    /// Every call, with ids or none, also advances this context's `supertype_generation` by one. The store driver
    /// calls it after each batch's supertype edges are written, so the next batch reads under a new number. The fork
    /// advances its generation (`advanceSupertypeGeneration`, index.ts:436-443) at the entry of each batch
    /// (`resolveAll`, :1301; `resolveBatchYielding`, :2537; `resolveListForAdmission`, :2659) and on `clearCaches`
    /// (:753); advancing here, between batches, is where that per-batch advance takes effect for the next batch.
    pub fn forget_supertypes<'n>(&self, node_ids: impl IntoIterator<Item = &'n str>) {
        if let Ok(mut memo) = self.memo.lock() {
            for id in node_ids {
                memo.supertype_nodes.remove(id);
                memo.supertype_names.remove(id);
            }
        }
        self.supertype_generation.fetch_add(1, Ordering::Relaxed);
    }
}
