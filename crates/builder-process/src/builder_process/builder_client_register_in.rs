use std::path::Path;

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::registry::{register_over_deferred, ProjectKind, RegisteredProject};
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
        let record: RegisteredProject = match client_rpc(&self.shared, request, None) {
            Ok(answer) => answer
                .and_then(|result| serde_json::from_value(result).ok())
                .ok_or_else(|| WatchSyncError::Failed("the index builder answered register without a record".into()))?,
            Err(error) if self.shared.lock().stopping => {
                let state = self.shared.options.envs.iter().rev().find(|(name, _)| {
                    name == "CCTING_STATE_DIR"
                        || (cfg!(feature = "test-support") && name == "CCTING_BUILDER_PROCESS_TEST_STATE")
                });
                let (_, dir) = state.ok_or(error)?;
                register_over_deferred(Path::new(dir), Path::new(root), base, kind, folder)
                    .map_err(|e| WatchSyncError::Failed(e.to_string()))?
            }
            Err(error) => return Err(error),
        };
        if kind == ProjectKind::Overlay {
            let key = super::client_key::client_key(&record.root, folder);
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(other, _)| other != &key);
            state.fresh.remove(&key);
        }
        Ok(record)
    }
}
