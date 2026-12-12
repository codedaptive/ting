use super::rebuild_search::rebuild_search;
use super::sink_warning::sink_warning;
use ::search::search::SearchSink;
use ::store::Store;

pub(crate) fn check_search(store: &Store, search: &mut dyn SearchSink, created: bool) -> Option<String> {
    if !created && search.keeps_stamp() {
        let stamped = match search.stamped_content_revision() {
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
