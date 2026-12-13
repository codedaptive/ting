//! `compact_search`: fold a search sidecar delta into a new base once it has outgrown its bound.

use ::store::Store;
use index_search::sink_warning;
use index_search::stamp_batch;
use index_search::store_nodes;
use ::search::search::corpus::SearchWriter;

/// After a sync whose sidecar calls all succeeded, between batches: when `writer` says its delta has outgrown its bound
/// (`SearchWriter::needs_compact`), compacts it from every node `store` holds now (`store_nodes`), then stamps it with
/// the store's content revision (`stamp_batch`), since the compaction's rebuild clears the stamp and the next open's
/// startup check (`check_search`) would rebuild an unstamped sidecar whole. Called on the concrete
/// writer because `needs_compact` and `compact` are `SearchWriter`'s own methods, not `SearchSink`'s. A cold build
/// needs no call: it ends in a rebuild, which leaves no delta.
///
/// Returns the warning for the result (`sink_warning`, so the caller discards the sidecar as for any failed call):
/// the bound that could not be read, the nodes that could not be read, the refused compaction or the failed stamp;
/// `None` when the delta was within its bound or was compacted and stamped.
pub fn compact_search(store: &Store, writer: &mut SearchWriter) -> Option<String> {
    match writer.needs_compact() {
        Ok(true) => {}
        Ok(false) => return None,
        Err(err) => return Some(sink_warning("checking the delta's bound", &err)),
    };
    let nodes = match store_nodes(store) {
        Ok(nodes) => nodes,
        Err(err) => {
            return Some(sink_warning(
                "reading the nodes to compact from",
                &err.to_string(),
            ))
        }
    };
    if let Err(err) = writer.compact(&nodes) {
        return Some(sink_warning("compact", &err));
    }
    stamp_batch(store, writer)
}
