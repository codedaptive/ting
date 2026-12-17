use super::build_ask::BuildAsk;
use super::client_rpc::client_rpc;
use super::client_shared::ClientShared;
use super::record_outcome::record_outcome;
use ::builder::BuilderRequest;
use ::builder::EnsureOutcome;
use ::watch_sync::WatchSyncError;

pub(super) fn ensure_with(shared: &ClientShared, ask: BuildAsk) -> EnsureOutcome {
    let request = |id| BuilderRequest::Ensure {
        id,
        project_path: ask.project_path.clone(),
        anchor_root: ask.anchor_root.clone(),
        folder: ask.folder.clone(),
        open: ask.open,
    };
    let answer = client_rpc(shared, request, Some(shared.options.timings.ensure_timeout)).and_then(|result| {
        serde_json::from_value::<EnsureOutcome>(result.unwrap_or_default())
            .map_err(|e| WatchSyncError::Failed(format!("an unreadable answer: {e}")))
    });
    match answer {
        Ok(outcome) => {
            record_outcome(&mut shared.lock(), &outcome, ask);
            outcome
        }
        Err(e) => {
            shared.log(&format!("ensure of {} failed: {}", ask.project_path, e.message()));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}
