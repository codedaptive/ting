use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn catch_up_start_in(&self, root: &str, folder: Option<&str>) -> Result<(), WatchSyncError> {
        client_rpc(
            &self.shared,
            |id| BuilderRequest::CatchUpStart {
                id,
                root: root.to_string(),
                folder: folder.map(str::to_string),
            },
            None,
        )?;
        Ok(())
    }
}
