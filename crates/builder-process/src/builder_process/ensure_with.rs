use super::build_ask::BuildAsk;
use super::client_rpc_with_progress::rpc_with_ceiling;
use super::client_shared::ClientShared;
use super::record_outcome::record_outcome;
use ::builder::BuilderRequest;
use ::builder::EnsureOutcome;
use ::watch_sync::WatchSyncError;

pub(super) fn ensure_with(shared: &ClientShared, ask: BuildAsk) -> EnsureOutcome {
    ensure_checked_with(shared, ask).unwrap_or(EnsureOutcome::NoIndex { worktree: None, unbuilt: None })
}

pub(super) fn ensure_checked_with(shared: &ClientShared, ask: BuildAsk) -> Result<EnsureOutcome, super::OverCeiling> {
    let request = |id| BuilderRequest::Ensure {
        id,
        project_path: ask.project_path.clone(),
        anchor_root: ask.anchor_root.clone(),
        folder: ask.folder.clone(),
    };
    let mut ceiling = None;
    let timeout = Some(shared.options.timings.ensure_timeout);
    let answer = rpc_with_ceiling(shared, request, timeout, None, &mut ceiling).and_then(|result| {
        serde_json::from_value::<EnsureOutcome>(result.unwrap_or_default())
            .map_err(|e| WatchSyncError::Failed(format!("an unreadable answer: {e}")))
    });
    match answer {
        Ok(outcome) => {
            record_outcome(&mut shared.lock(), &outcome, ask);
            Ok(outcome)
        }
        Err(e) => {
            shared.log(&format!("ensure of {} failed: {}", ask.project_path, e.message()));
            ceiling.map_or(Ok(EnsureOutcome::NoIndex { worktree: None, unbuilt: None }), Err)
        }
    }
}
