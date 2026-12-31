use super::cold_start::ColdStart;
use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use ::watch_sync::WatchSyncError;

pub(super) fn start_without_build(
    shared: &ServiceShared,
    key: &HoldKey,
    decision: ColdStart,
) -> Result<Option<JobStart>, WatchSyncError> {
    match decision {
        ColdStart::OwnLayer => {
            request_layer_build(&mut shared.lock(), key).map_err(WatchSyncError::Failed)?;
            shared.notify();
        }
        ColdStart::AlreadyBuilt => {
            let root = &key.root;
            shared.log(&format!("The index of {root} finished before its cold build started; nothing was built."));
        }
        ColdStart::Build => return Ok(None),
    }
    Ok(Some(JobStart::AlreadyInitialized))
}
