//! Retrieve the synthesis graph's first read error for the write gate (fork 4fdda779).

use crate::store_synthesis_graph::StoreSynthesisGraph;
use ::store::StoreError;

impl StoreSynthesisGraph<'_> {
    /// Take the first read error since the last call, for the synthesis driver's write gate (4fdda779).
    pub fn take_error(&self) -> Option<StoreError> {
        self.error.lock().ok().and_then(|mut slot| slot.take())
    }
}
