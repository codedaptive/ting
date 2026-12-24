use std::path::Path;
use std::time::Instant;

use super::clear_layer_failure::clear_layer_failure;
use super::end_job_clock::end_job_clock;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::prior_build::prior_build;
use super::service_shared::ServiceShared;
use crate::folder::{is_rebuild_in_progress_in, try_acquire_writer_lock_in};
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;

pub(super) fn take_open_writer(
    shared: &ServiceShared,
    id: &str,
    root: &str,
    key: &HoldKey,
    generation: u64,
    overlay: bool,
) -> Result<bool, String> {
    let path = Path::new(root);
    let folder = key.folder.as_deref();
    let writer = if (overlay && prior_build(shared, key)) || is_rebuild_in_progress_in(path, folder) {
        Ok(None)
    } else {
        try_acquire_writer_lock_in(path, folder, "builder", WRITER_LOCK_FILE).map(Some)
    };
    match writer {
        Err(e) => Err(format!("could not take the writer lock of {root}: {e}")),
        Ok(None | Some(WriterAcquire::Taken { .. })) => {
            let next_try = Instant::now() + shared.options.timing.own_retry;
            let mut state = shared.lock();
            if let Some(hold) = state.hold_mut(key, generation) {
                hold.phase = HoldPhase::Foreign { next_try };
                hold.caught_up = true;
            }
            end_job_clock(&mut state, id, false);
            drop(state);
            shared.notify();
            Ok(false)
        }
        Ok(Some(WriterAcquire::Acquired { .. })) => {
            if overlay {
                clear_layer_failure(shared, key);
            }
            Ok(true)
        }
    }
}
