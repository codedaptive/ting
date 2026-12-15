//! `check_search`: the startup check of a search sidecar against the store it follows.

use crate::rebuild_search::rebuild_search;
use crate::sink_warning::sink_warning;
use search_sink_api::SearchSink;
use graph_api::IndexRead;

/// Run when the builder opens the sidecar of `store`'s index: keeps it only when its stamp (`SearchSink::stamped`)
/// equals the store's content revision (`Store::content_revision`). A sidecar `created` by this open, one that keeps
/// no stamp, or one whose stamp is not the content revision (a write of index rows committed that it never got) is
/// rebuilt from the store (`rebuild_search`, which stamps it). Returns the warning for the result: the stamp or the
/// content revision that could not be read (the sidecar is then left as it is), or the failed rebuild.
pub fn check_search(store: &dyn IndexRead, search: &mut dyn SearchSink, created: bool) -> Option<String> {
    if !created {
        let stamped = match search.stamped() {
            Ok(stamped) => stamped,
            Err(err) => return Some(sink_warning("reading its stamp", &err)),
        };
        match store.content_revision() {
            Ok(revision) if stamped == Some(revision) => return None,
            Ok(_) => {}
            Err(err) => return Some(sink_warning("reading the store's content revision", &err.to_string())),
        }
    }
    rebuild_search(store, search)
}
