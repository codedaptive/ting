//! Construct the store-backed synthesis read view (fork 4fdda779, callback-synthesizer.ts).

use crate::store_synthesis_graph::StoreSynthesisGraph;
use graph_api::IndexRead;

impl<'a> StoreSynthesisGraph<'a> {
    /// A read view over the store used by the synthesis passes (4fdda779).
    pub fn new(store: &'a dyn IndexRead) -> Self {
        Self {
            store,
            errors: Default::default(),
        }
    }
}
