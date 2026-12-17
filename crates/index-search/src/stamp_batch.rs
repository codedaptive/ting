//! `stamp_batch`: stamp the search sidecar with the store's content revision in a batch of its own.

use crate::sink_warning::sink_warning;
use crate::stamp_search::stamp_search;
use search_sink_api::SearchSink;
use graph_api::IndexRead;

/// After a rebuild of `search` (which clears its stamp), or after a fold's sync (`fold_in`): `begin`, `stamp_search` with `store`'s content revision,
/// then `commit`, so the stamp is written inside a batch, as a sync's is, and the startup check (`check_search`) can
/// tell when the sidecar later misses a write of index rows. Returns the warning for the result when a call or the
/// content revision's read failed.
pub fn stamp_batch(store: &dyn IndexRead, search: &mut dyn SearchSink) -> Option<String> {
    if let Err(err) = search.begin() {
        return Some(sink_warning("begin", &err));
    }
    if let Some(warning) = stamp_search(store, search) {
        return Some(warning);
    }
    search.commit().err().map(|err| sink_warning("commit", &err))
}
