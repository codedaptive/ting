//! Construct the store-backed synthesis read view (fork 4fdda779, callback-synthesizer.ts).

use std::sync::Mutex;

use crate::store_synthesis_graph::StoreSynthesisGraph;
use ::store::Store;

impl<'a> StoreSynthesisGraph<'a> {
    /// A read view over the store used by the synthesis passes (4fdda779).
    pub fn new(store: &'a Store) -> Self {
        Self {
            store,
            error: Mutex::new(None),
        }
    }
}
