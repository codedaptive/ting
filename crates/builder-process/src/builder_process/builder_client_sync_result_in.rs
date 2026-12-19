use super::client_rpc::client_rpc;
use super::sync_answer_of::sync_answer_of;
use super::BuilderClient;
use ::builder::{BuilderRequest, SyncAnswer};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn sync_result_in(&self, root: &str, folder: Option<&str>) -> Result<Option<SyncAnswer>, WatchSyncError> {
        let request = |id| BuilderRequest::Sync { id, root: root.to_string(), folder: folder.map(str::to_string) };
        sync_answer_of(client_rpc(&self.shared, request, None)?)
    }
}
