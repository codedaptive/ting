use super::sync_frameworks::SyncFrameworks;
use crate::index::framework_warnings;

pub(super) fn sync_frameworks_warnings(frameworks: &SyncFrameworks) -> Vec<String> {
    match frameworks {
        SyncFrameworks::Recorded(_) => framework_warnings(true),
        SyncFrameworks::Detected(_) | SyncFrameworks::NotDetected => framework_warnings(false),
    }
}
