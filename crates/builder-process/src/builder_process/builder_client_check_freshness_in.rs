use super::{BuilderClient, FreshnessError};
use ::builder::FreshnessCheck;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn check_freshness_in(&self, root: &str, folder: Option<&str>) -> Result<FreshnessCheck, WatchSyncError> {
        self.check_freshness_checked_in(root, folder).map_err(|error| match error {
            FreshnessError::OverCeiling(over) => WatchSyncError::Failed(over.message()),
            FreshnessError::Failed(error) => error,
        })
    }
}
