//! `stamp_search`: tell the search sidecar which store content revision it now holds.

use crate::sink_warning::sink_warning;
use search_sink_api::SearchSink;
use graph_api::IndexRead;

/// Inside an open batch, after the store's commits: reads `Store::content_revision` and hands it to `search.stamp`,
/// so the startup check (`check_search`) can tell a sidecar that missed a write of index rows. Returns the warning for
/// the result when the read or the call failed.
pub(super) fn stamp_search(store: &dyn IndexRead, search: &mut dyn SearchSink) -> Option<String> {
    let revision = match store.content_revision() {
        Ok(revision) => revision,
        Err(err) => return Some(sink_warning("reading the store's content revision", &err.to_string())),
    };
    search.stamp(revision).err().map(|err| sink_warning("stamp", &err))
}
