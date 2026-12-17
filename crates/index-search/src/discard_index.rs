//! `discard_index`: delete an index and the search sidecar beside it.

use std::io;
use std::path::Path;

use crate::sink_warning::sink_warning;
use search_sink_api::SearchSink;

/// The builder's way to discard the index at `db_path` (a full re-index starts from nothing): the store's
/// `remove_database_files`, then `search.discard`. The index's removal is the one that must succeed, and its error
/// is returned before the sidecar is touched. The sidecar's failure is the returned warning (`None` when it was
/// discarded): a sidecar left behind is replaced by the rebuild that ends the full index (`index_repo`).
pub fn discard_index(
    db_path: &Path,
    search: &mut dyn SearchSink,
    remove_database_files: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<Option<String>> {
    remove_database_files(db_path)?;
    Ok(search.discard(db_path).err().map(|err| sink_warning("discard", &err)))
}
