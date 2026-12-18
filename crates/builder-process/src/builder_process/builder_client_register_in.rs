//! `BuilderClient::register_in`: register a root over a base through the builder, for the indexes in a folder.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Registers `root` over `base` as a `kind` layer in the builder, working on the indexes in the folder `folder`
    /// (None: the default folder; the root's and the base's alike, SPEC rule 39). The builder drops the index the
    /// registration replaces (closing the root's hold first and opening it again afterwards only when the root has an
    /// index and no layer yet), opens or rebuilds the root, and answers the record written. Waits with no timeout, as
    /// `sync_result_in` does: the reply comes after the overlay's build. Fails with the builder's failure, its message
    /// kept (the registry's reason for a refused registration); `Failed` when the reply carries no readable record, or
    /// when the builder is down past the up wait, exits or is stopped first.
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
        let record: RegisteredProject = client_rpc(&self.shared, request, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder answered register without a record".into()))?;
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
