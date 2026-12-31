use std::path::Path;

use super::{count_pending_changes_report, PendingChangeCounts};
use ::source_files::ScanConfig;
use ::store::StoreError;

pub fn count_pending_changes(
    root: &Path,
    reader: &::store::Store,
    scan: &ScanConfig,
    watched: Option<&[String]>,
) -> Result<PendingChangeCounts, StoreError> {
    Ok(count_pending_changes_report(root, reader, scan, watched)?.counts)
}
