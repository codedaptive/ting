use std::path::Path;

use super::cold_start::ColdStart;
use super::hold_key::HoldKey;
use super::job_start::JobStart;
use super::queue_cold_build::enqueue_cold_build;
use super::request_layer_build::request_layer_build;
use super::seed_now::seed_now;
use super::service_shared::ServiceShared;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

pub(super) fn start_without_build(
    shared: &ServiceShared,
    id: &str,
    key: &HoldKey,
    explicit: bool,
    plain: bool,
    decision: ColdStart,
) -> Result<Option<JobStart>, WatchSyncError> {
    let root = &key.root;
    let source = match decision {
        ColdStart::OwnLayer => {
            request_layer_build(&mut shared.lock(), key).map_err(WatchSyncError::Failed)?;
            shared.notify();
            return Ok(Some(JobStart::AlreadyInitialized));
        }
        ColdStart::AlreadyBuilt => {
            shared.log(&format!("The index of {root} finished before its cold build started; nothing was built."));
            return Ok(Some(JobStart::AlreadyInitialized));
        }
        ColdStart::Build => return Ok(None),
        ColdStart::Seed(source) => source.to_string_lossy().into_owned(),
    };
    let seed = shared.lock().queue.start_seed(id, &source);
    let Some(seed) = seed else { return Ok(None) };
    shared.notify();
    let path = Path::new(root);
    let folder = key.folder.as_deref();
    if explicit {
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
    }
    let seeded = seed_now(shared, &seed);
    if matches!(seeded, Ok(false)) {
        return Ok(None);
    }
    let retaken = if explicit { super::take_writer_in::take_writer_in(path, folder, "init") } else { Ok(()) };
    match (seeded, retaken) {
        (Ok(_), Ok(())) => Ok(Some(JobStart::Seeded)),
        (Ok(_), Err(e)) => {
            shared.log(&format!("Could not retake writer.pid after seeding {root}: {}", e.message()));
            Ok(Some(JobStart::Seeded))
        }
        (Err(_), Err(e)) => Err(WatchSyncError::LockUnavailable(e.message().to_owned())),
        (Err(e), Ok(())) => {
            shared.log(&format!(
                "The seed of {root} from {source} at job start failed: {}; building it cold.",
                e.message()
            ));
            let mut state = shared.lock();
            if state.cancelled(id) {
                return Ok(None);
            }
            let next = enqueue_cold_build(&mut state, key, plain)?;
            state.seed_fallbacks.insert(next.clone());
            Ok(Some(JobStart::Handed(next)))
        }
    }
}
