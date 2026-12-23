use crate::SyncResult;
use std::sync::atomic::AtomicBool;
use ::shared::stop_requested;

pub(super) fn layer_finish_due(result: &SyncResult, cancel: Option<&AtomicBool>) -> bool {
    result.success && !result.cancelled && !stop_requested(cancel)
}
