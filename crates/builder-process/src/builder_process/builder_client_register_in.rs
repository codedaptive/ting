use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn register_in(
        &self,
        root: &str,
        base: &str,
        kind: ProjectKind,
        folder: Option<&str>,
    ) -> Result<RegisteredProject, WatchSyncError> {
        let request = |id| BuilderRequest::Register {
            id,
            root: root.to_string(),
            base: base.to_string(),
            kind,
            folder: folder.map(str::to_string),
        };
        client_rpc(&self.shared, request, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder answered register without a record".into()))
    }
}
