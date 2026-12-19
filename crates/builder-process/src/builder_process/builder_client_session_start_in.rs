use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, SessionStartQueued};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn session_start_in(
        &self,
        project_path: &str,
        folder: Option<&str>,
    ) -> Result<SessionStartQueued, WatchSyncError> {
        client_rpc(
            &self.shared,
            |id| BuilderRequest::SessionStart {
                id,
                project_path: project_path.to_string(),
                folder: folder.map(str::to_string),
            },
            Some(self.shared.options.timings.ensure_timeout),
        )?
        .and_then(|result| serde_json::from_value(result).ok())
        .ok_or_else(|| WatchSyncError::Failed(format!("invalid session start reply for {project_path}")))
    }
}
