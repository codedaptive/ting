//! `open_hold_search`: a project's search writer opened with its startup check.

use std::path::Path;

use ::store::Store;
use index_search::check_search;
use index_search::sink_warning;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

/// Opens a search writer for the sidecar of `store` at `db_path` and checks its stamp (`check_search`). A missing
/// sidecar, an unstamped one, or one whose stamp is not the store's content revision is rebuilt from the store.
/// Returns the writer (`None` when opening it failed) and any open/check warning. Retained builder holds
/// (`take_hold_search`) and one-shot syncs use this when they have no writer to reuse.
pub fn open_hold_search(
    store: &Store,
    db_path: &Path,
) -> (Option<SearchWriter>, Option<String>) {
    let created = !search_sidecar_path(db_path).exists();
    let mut writer = match SearchWriter::open(db_path) {
        Ok(writer) => writer,
        Err(err) => return (None, Some(sink_warning("open", &err))),
    };
    let warning = check_search(store, &mut writer, created);
    (Some(writer), warning)
}
