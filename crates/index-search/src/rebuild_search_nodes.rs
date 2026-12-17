//! `rebuild_search_nodes`: hand the search sidecar every node the store holds, without stamping it.

use crate::sink_warning::sink_warning;
use crate::store_nodes_with::store_nodes_with;
use search_sink_api::SearchSink;
use graph_api::IndexRead;

/// Reads every node from `store` (`store_nodes_with`: file by file in path order, each file's nodes in line order,
/// calling `on_file` after each file's read) and calls `search.rebuild_with_progress` with them and `on_file`, so
/// `on_file` also runs each time the sidecar reports progress from inside the rebuild. Stamps nothing: the caller
/// stamps the revision it wants (`stamp_batch`).
/// Returns the warning for the result when the read or the call failed, `None` when the sidecar took them.
pub(crate) fn rebuild_search_nodes(
    store: &dyn IndexRead,
    search: &mut dyn SearchSink,
    on_file: &mut dyn FnMut(),
) -> Option<String> {
    let nodes = match store_nodes_with(store, on_file) {
        Ok(nodes) => nodes,
        Err(err) => return Some(sink_warning("reading the nodes to rebuild from", &err.to_string())),
    };
    search.rebuild_with_progress(&nodes, on_file).err().map(|err| sink_warning("rebuild", &err))
}
