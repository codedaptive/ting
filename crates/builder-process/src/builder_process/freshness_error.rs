use ::watch_sync::WatchSyncError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreshnessError {
    OverCeiling(super::OverCeiling),
    Failed(WatchSyncError),
}
