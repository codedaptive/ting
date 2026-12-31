use ::index::IndexResult;
use ::index::ResolutionOutcome;
use super::build_failure::BuildFailure;
use ::watch_sync::WatchSyncError;

pub(super) fn build_outcome(built: Result<IndexResult, BuildFailure>) -> Result<(), WatchSyncError> {
    let failed = |why: String| WatchSyncError::Failed(format!("the cold build failed: {why}"));
    match built {
        Ok(result) if result.success => Ok(()),
        Ok(result) => Err(failed(match result.resolution {
            ResolutionOutcome::Failed { error } => format!("resolution stopped: {error}"),
            _ => "it did not run to the end".to_string(),
        })),
        Err(e) => Err(failed(e.message)),
    }
}
