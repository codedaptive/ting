//! `rebuild_search`: hand the search sidecar every node the store holds and stamp it, on this thread.

use crate::rebuild_search_nodes::rebuild_search_nodes;
use crate::stamp_batch::stamp_batch;
use search_sink_api::SearchSink;
use graph_api::IndexRead;

/// Rebuilds `search` from every node `store` holds (`rebuild_search_nodes`) and, only when the sidecar took them,
/// stamps the store's content revision in a batch of its own (`stamp_batch`). Returns the warning for the result when
/// a read or a call failed, `None` when the sidecar took them.
pub fn rebuild_search(store: &dyn IndexRead, search: &mut dyn SearchSink) -> Option<String> {
    rebuild_search_nodes(store, search, &mut || {}).or_else(|| stamp_batch(store, search))
}
