use std::path::Path;
use std::time::Instant;

use super::await_registered_job::await_registered_job;
use super::caught_up::caught_up;
use super::detach_progress_request::detach_progress_request;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_key::HoldKey;
use super::hold_root::hold_root;
use super::nearest_source::nearest_source;
use super::queue_places_due::queue_places_due;
use super::queue_seed::queue_seed;
use super::seeded_build_answer::seeded_build_answer;
use super::service_shared::ServiceShared;
use super::sibling_init::SiblingInit;
use super::InitAnswer;
use crate::folder::index_folder;
use crate::registry::copy_in_applies;
use ::store::location::database_path_in;
use ::store::Store;
use ::watch_sync::WatchSyncError;

pub(super) fn init_from_sibling(shared: &ServiceShared, root: &Path, key: &HoldKey, request: u64) -> SiblingInit {
    let started = Instant::now();
    let folder = key.folder.as_deref();
    if !copy_in_applies(&shared.options.state_dir, root) {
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
    shared.send_places_after_unlock(state, due);
    let (mut state, outcome) = await_registered_job(shared, shared.lock(), &id, None, &|_| None);
    detach_progress_request(&mut state, &id, request);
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

fn copied_answer(shared: &ServiceShared, root: &Path, key: &HoldKey, started: Instant) -> Result<InitAnswer, WatchSyncError> {
    let folder = key.folder.as_deref();
    match hold_root(shared, root, folder) {
        HoldResult::Failed(message) => return Err(WatchSyncError::Failed(message)),
        HoldResult::Rebuilding => {
            return Err(WatchSyncError::Failed(format!("{} is being rebuilt by another process", key.root)));
        }
        HoldResult::Held | HoldResult::Opening => {}
    }
    caught_up(shared, &key.root, folder);
    check_catch_up(shared.lock().holds.get(key), &key.root)?;
    let counts = Store::open_reader(&database_path_in(root, index_folder(folder).as_deref()))
        .and_then(|store| store.counts())
        .map_err(|e| WatchSyncError::Failed(format!("could not read the copied index of {}: {e}", key.root)))?;
    Ok(InitAnswer::Built {
        build: seeded_build_answer(&counts, started.elapsed().as_secs_f64() * 1000.0),
        schemaless_rebuilt: false,
    })
}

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
        "the catch-up of the copied index of {root} did not finish; the next call retries it"
    )))
}
