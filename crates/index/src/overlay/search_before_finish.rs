use crate::project_index::settle_search;
use ::search::search::corpus::SearchWriter;
use ::store::Store;

pub(super) fn search_before_finish(
    store: &Store,
    search: &mut Option<SearchWriter>,
    resumed: bool,
    warnings: &mut Vec<String>,
) {
    let Some(warning) = search.as_mut().and_then(|writer| {
        if resumed {
            crate::rebuild_search(store, writer)
        } else {
            crate::stamp_batch(store, writer)
        }
    }) else {
        return;
    };
    warnings.push(warning);
    warnings.extend(settle_search(search.take(), store.path(), true).1);
}
