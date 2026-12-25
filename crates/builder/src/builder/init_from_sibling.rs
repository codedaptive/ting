use std::path::Path;
use std::time::Instant;

use super::await_registered_job::await_registered_job;
use super::copied_answer::copied_answer;
use super::detach_progress_request::detach_progress_request;
use super::hold_key::HoldKey;
use super::nearest_source::nearest_source;
use super::queue_places_due::queue_places_due;
use super::queue_seed::queue_seed;
use super::send_places_after_unlock::send_places_after_unlock;
use super::service_shared::ServiceShared;
use super::sibling_init::SiblingInit;
use crate::registry::copy_in_applies;
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn init_from_sibling(shared: &ServiceShared, root: &Path, key: &HoldKey, request: u64) -> SiblingInit {
    let started = Instant::now();
    let folder = key.folder.as_deref();
    if !copy_in_applies(&shared.options.state_dir, &default_vcs(), root) {
        return SiblingInit::NoSource;
    }
    let Some((_, source)) = nearest_source(root, folder) else { return SiblingInit::NoSource };
    let mut state = shared.lock();
    let id = match queue_seed(shared, &mut state, key, &source) {
        Ok(id) => id,
        Err(message) => {
            drop(state);
            shared.log(&format!("could not queue the seed of {} from {}: {message}", key.root, source.display()));
            return SiblingInit::NoSource;
        }
    };
    state.progress_requests.entry(id.clone()).or_default().push(request);
    *state.waiters.entry(id.clone()).or_default() += 1;
    let due = queue_places_due(&mut state);
    send_places_after_unlock(shared, state, due);
    let (mut state, outcome) = await_registered_job(shared, shared.lock(), &id, None, &|_| None);
    detach_progress_request(&mut state, &id, request);
    if let Err(error @ WatchSyncError::NotHeld(_)) = outcome {
        return SiblingInit::Answered(Err(error));
    }
    if outcome.is_err() {
        return if state.stopping {
            SiblingInit::Answered(Err(WatchSyncError::Failed("the index builder is stopping".into())))
        } else {
            SiblingInit::SeedFailed
        };
    }
    drop(state);
    SiblingInit::Answered(copied_answer(shared, root, key, started))
}
