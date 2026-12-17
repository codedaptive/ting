//! `synthesis_due`: whether a sync owes synthesis before it changes anything (fork 4fdda779, src/index.ts:1226-1227).

use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use graph_data::GraphError;
use graph_api::{ReferenceReads, SyncReads};

/// True when `SYNTHESIS_PENDING_KEY` is `"1"` or any reference is still pending (the fork counts
/// `status = 'pending'`, queries.ts:4607-4622): an interrupted index may have stored files whose synthesis never
/// ran. `run_sync` (`crates/index/src/engine/run_sync.rs`) calls it through `open_synthesis` before the sync writes
/// anything and sets the key to `"1"` when it returns true.
pub fn synthesis_due(store: &(impl ReferenceReads + SyncReads)) -> Result<bool, GraphError> {
    Ok(store.metadata(SYNTHESIS_PENDING_KEY)?.as_deref() == Some("1")
        || !store.pending_references_after(0, 1, None)?.is_empty())
}
