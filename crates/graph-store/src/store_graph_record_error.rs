//! `StoreGraph::record_error`: retain a read failure from a lookup outside `GraphReader`.

use super::store_graph::StoreGraph;
use ::store_kit::StoreError;

impl StoreGraph {
    /// Keep `error` until `take_error` reports it, without replacing an earlier failure. Symbol lookup also
    /// reads the search index and Nix prefixes directly; those failures belong to the same tool call.
    pub fn record_error(&self, error: StoreError) {
        self.settle(Err::<(), _>(error), ());
    }
}
