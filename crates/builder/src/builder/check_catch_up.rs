use super::hold::Hold;
use super::hold_phase::HoldPhase;
use ::watch_sync::WatchSyncError;

pub(super) fn check_catch_up(hold: Option<&Hold>, root: &str) -> Result<(), WatchSyncError> {
    if let Some(hold) = hold {
        if let HoldPhase::Failed(message) = &hold.phase {
            return Err(WatchSyncError::Failed(message.clone()));
        }
        if hold.caught_up && !hold.closed && !hold.catch_up_owed {
            return Ok(());
        }
    }
    Err(WatchSyncError::Failed(format!(
        "the catch-up of the copied index of {root} did not finish; the next ensure of it retries the catch-up"
    )))
}
