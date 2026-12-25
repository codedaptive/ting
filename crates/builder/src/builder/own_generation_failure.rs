use std::path::Path;

use ::index::overlay::OverlayError;
use ::watch_sync::{classify_store_error, WatchSyncError};

pub(super) fn own_generation_failure(root: &Path, error: OverlayError) -> WatchSyncError {
    match error {
        OverlayError::Store(error) => classify_store_error(&error),
        other => WatchSyncError::Failed(format!("could not bring the own layer of {} up to date: {other:?}", root.display())),
    }
}
