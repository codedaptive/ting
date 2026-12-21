use std::path::Path;

use store::Store;

use super::SeedError;

pub(super) fn fill_staged_search_counts(staged: &Path) -> Result<Option<(u64, u64)>, SeedError> {
    let store = Store::open_writer(staged)?;
    let before = store.content_revision()?;
    if !index::fill_pending_search_counts(&store)? {
        return Ok(None);
    }
    let after = store.content_revision()?;
    let _ = store.truncate_wal();
    Ok(Some((before, after)))
}
