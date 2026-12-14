use crate::client::BuilderClient;
use crate::rpc::client_rpc;
use builder_protocol::{BuilderRequest, MaintenanceReport, SeedOutcome};
use builder_registry::RegisteredProject;
use index_data::ProjectKind;
use watch_sync_errors::WatchSyncError;

impl BuilderClient {
    /// Request the builder's queue cleanup seam, also used by the maintenance window's first step. The seam is a
    /// no-op because QueueKit's `purge_completed` is not wired in yet.
    /// Returns the number of removed rows; fails if the builder cannot answer or the reply has no valid count.
    /// `ensure_timeout` bounds the reply wait once the request is written, not the up wait before it.
    pub fn clean_up_queue(&self) -> Result<usize, WatchSyncError> {
        let result = client_rpc(
            &self.shared,
            |id| BuilderRequest::CleanUpQueue { id },
            Some(self.shared.options.timings.ensure_timeout),
        )?;
        result
            .as_ref()
            .and_then(|reply| reply.get("removed"))
            .and_then(serde_json::Value::as_u64)
            .and_then(|removed| usize::try_from(removed).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's clean-up reply has no removed count".into()))
    }
}

impl BuilderClient {
    /// Waits for the window's ordered report, including failed and unavailable steps. There is no reply deadline:
    /// a window waits behind syncs and cold builds. A builder exit or stop still ends the RPC wait.
    pub fn run_maintenance(&self) -> Result<MaintenanceReport, WatchSyncError> {
        client_rpc(&self.shared, |id| BuilderRequest::RunMaintenance { id }, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's maintenance reply has no report".into()))
    }
}

impl BuilderClient {
    /// `register_in` in the default index folder.
    pub fn register(&self, root: &str, base: &str, kind: ProjectKind) -> Result<RegisteredProject, WatchSyncError> {
        self.register_in(root, base, kind, None)
    }
}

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
        client_rpc(&self.shared, request, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder answered register without a record".into()))
    }
}

impl BuilderClient {
    /// Tessera's explicit seed (the fork has no `seedWorktree` request; this one follows `seedOrBuild`'s seed half,
    /// `4fdda779 seed.ts:1044-1092`): sends a `seedWorktree` request for `project_path` in the index folder `folder`
    /// (None: the default folder) and blocks until the builder answers or exits, with no timeout, since a seed copies
    /// a whole index. Never fails: the reply's result when it is a `SeedOutcome`; `Failed` saying the reply was not a
    /// seed outcome when it has no result or another one; and `Failed` with the client's message when the builder is
    /// down past the up wait, exits or is stopped first, or answers with a failure.
    pub fn seed_worktree_in(&self, project_path: &str, folder: Option<&str>) -> SeedOutcome {
        let request = |id| BuilderRequest::SeedWorktree {
            id,
            project_path: project_path.to_string(),
            folder: folder.map(str::to_string),
        };
        match client_rpc(&self.shared, request, None) {
            Ok(result) => result.and_then(|value| serde_json::from_value(value).ok()).unwrap_or_else(|| {
                SeedOutcome::Failed { message: "the index builder's seed reply is not a seed outcome".into() }
            }),
            Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
        }
    }
}
