use std::time::Duration;

use super::client_rpc_with_progress::rpc_with_ceiling;
use super::{BuilderClient, FreshnessError};
use ::builder::{BuilderRequest, FreshnessCheck};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub(super) fn check_freshness_asked(
        &self,
        root: &str,
        folder: Option<&str>,
        timeout: Duration,
    ) -> Result<FreshnessCheck, FreshnessError> {
        let request = |id| BuilderRequest::CheckFreshness {
            id,
            root: root.to_string(),
            folder: folder.map(str::to_string),
        };
        let mut ceiling = None;
        let answer = rpc_with_ceiling(&self.shared, request, Some(timeout), None, &mut ceiling);
        if let Some(over) = ceiling {
            return Err(FreshnessError::OverCeiling(over));
        }
        answer
            .map_err(FreshnessError::Failed)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| {
                FreshnessError::Failed(WatchSyncError::Failed(
                    "the index builder answered checkFreshness without a check".into(),
                ))
            })
    }
}
