//! `settle_search`: return a current sidecar writer or discard a sidecar that fell behind its store.

use std::path::Path;

use index_search::sink_warning;
use ::search::SearchSink;
use ::search::search::corpus::SearchWriter;

/// After a build or sync, discard and drop `writer` when `behind`: a sidecar call failed (`is_sink_warning`), or
/// the engine returned an error after possibly committing store writes. The next opened writer then rebuilds
/// from the store (`open_hold_search`). Otherwise return the writer; its caller retains or drops it according to
/// ownership. A failed discard is the warning, and can leave sidecar files behind. No writer means no discard.
pub fn settle_search(
    writer: Option<SearchWriter>,
    db_path: &Path,
    behind: bool,
) -> (Option<SearchWriter>, Option<String>) {
    let Some(mut writer) = writer else {
        return (None, None);
    };
    if !behind {
        return (Some(writer), None);
    }
    (
        None,
        SearchSink::discard(&mut writer, db_path)
            .err()
            .map(|err| sink_warning("discard", &err)),
    )
}
