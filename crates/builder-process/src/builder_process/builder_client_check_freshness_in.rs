use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, FreshnessCheck};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn check_freshness_in(&self, root: &str, folder: Option<&str>) -> Result<FreshnessCheck, WatchSyncError> {
        let request = |id| BuilderRequest::CheckFreshness {
            id,
            root: root.to_string(),
            folder: folder.map(str::to_string),
        };
        client_rpc(&self.shared, request, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder answered checkFreshness without a check".into()))
    }
}
