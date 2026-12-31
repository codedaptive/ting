use super::sink_warning::sink_warning;
use ::search::search::SearchSink;
use ::store::Store;

pub(super) fn stamp_search(store: &Store, search: &mut dyn SearchSink) -> Option<String> {
    let revision = match store.content_revision() {
        Ok(revision) => revision,
        Err(err) => return Some(sink_warning("reading the store's content revision", &err.to_string())),
    };
    search.stamp_content_revision(revision).err().map(|err| sink_warning("stamp", &err))
}
