use ::watch_sync::WatchSyncError;

pub(super) fn cancelled_by_overlay(root: &str) -> WatchSyncError {
    WatchSyncError::NotHeld(format!(
        "the build of {root} was cancelled: {root} was registered as an overlay, so its layer is built instead"
    ))
}
