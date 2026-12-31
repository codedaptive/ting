use std::path::Path;

use super::{changes_since_index_report, ChangesSinceIndexOptions, PendingChangeCounts};
use ::store::{Store, StoreError};

pub fn changes_since_index(
    root: &Path,
    store: &Store,
    options: &ChangesSinceIndexOptions<'_>,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    Ok(changes_since_index_report(root, store, options)?
        .filter(|report| !report.sparse_unread)
        .map(|report| report.counts))
}
