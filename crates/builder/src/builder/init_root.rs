use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;

use super::await_explicit_build::await_explicit_build;
use super::await_work_under_way::await_work_under_way;
use super::under_way_end::UnderWayEnd;
use super::claim_init_root::claim_init_root;
use super::detach_progress_request::detach_progress_request;
use super::hold_key::HoldKey;
use super::init_claim::InitClaim;
use super::init_from_sibling::init_from_sibling;
use super::sibling_init::SiblingInit;
use super::queue_places_due::queue_places_due;
use super::send_queue_places::send_queue_places;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::take_writer_in::take_writer_in;
use super::{InitAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, release_writer_lock_in};
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::index::discard_project_index;
use ::shared::git::canonical_path;
use ::store::location::{create_directory_in, database_path_in, has_schemaless_db_in, is_initialized_in};
use ::watch_sync::WatchSyncError;

pub(super) fn init_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
    request: u64,
) -> Result<InitAnswer, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let mut try_seed = true;
    loop {
        if initialized(&root, &key) {
            return Ok(InitAnswer::AlreadyInitialized { root: key.root });
        }
        match claim_init_root(shared, &root, &key) {
            InitClaim::UnderWay => return await_under_way(shared, shared.lock(), &root, key, request),
            InitClaim::RebuildHeld => return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into())),
            InitClaim::Claimed => {}
        }
        if !try_seed || database_path_in(&root, index_folder(key.folder.as_deref()).as_deref()).exists() {
            break;
        }
        match init_from_sibling(shared, &root, &key, request) {
            SiblingInit::NoSource => break,
            SiblingInit::Seeded(answer) => return Ok(answer),
            SiblingInit::SeedFailed => try_seed = false,
        }
    }
    cold_init(shared, &root, key, request)
}

fn cold_init(shared: &ServiceShared, root: &Path, key: HoldKey, request: u64) -> Result<InitAnswer, WatchSyncError> {
    if let Err(answer) = check_init_database(root, &key) {
        return unclaim(shared, &key, answer);
    }
    if let Err(refusal) = take_writer_in(root, key.folder.as_deref(), "init") {
        return unclaim(shared, &key, Err(refusal));
    }
    let schemaless_rebuilt = match ready_root(shared, root, &key) {
        Ok(discarded) => discarded,
        Err(answer) => {
            release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
            return unclaim(shared, &key, answer);
        }
    };
    let result = await_explicit_build(shared, root, key, false, false, request)?;
    Ok(InitAnswer::Built { build: (&result).into(), schemaless_rebuilt })
}

fn unclaim(
    shared: &ServiceShared,
    key: &HoldKey,
    answer: Result<InitAnswer, WatchSyncError>,
) -> Result<InitAnswer, WatchSyncError> {
    shared.lock().building.remove(key);
    shared.notify();
    answer
}

fn check_init_database(root: &Path, key: &HoldKey) -> Result<PathBuf, Result<InitAnswer, WatchSyncError>> {
    let already = || Err(Ok(InitAnswer::AlreadyInitialized { root: key.root.clone() }));
    if initialized(root, key) {
        return already();
    }
    let data_folder = index_folder(key.folder.as_deref());
    let data_folder = data_folder.as_deref();
    let db_path = database_path_in(root, data_folder);
    if db_path.is_file() && !has_schemaless_db_in(root, data_folder) {
        if initialized(root, key) {
            return already();
        }
        return Err(Err(WatchSyncError::Failed(format!(
            "{} is not a Ting index; init left it untouched",
            db_path.display()
        ))));
    }
    Ok(db_path)
}

fn ready_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<bool, Result<InitAnswer, WatchSyncError>> {
    let db_path = check_init_database(root, key)?;
    let data_folder = index_folder(key.folder.as_deref());
    let key = &key.root;
    match create_directory_in(root, data_folder.as_deref()) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(Ok(InitAnswer::AlreadyInitialized { root: key.clone() })),
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not create the index folder of {key}: {e}")))),
        Ok(()) => {}
    }
    if !db_path.is_file() {
        return Ok(false);
    }
    match discard_project_index(&db_path) {
        Ok(Some(warning)) => shared.log(&format!("{key}: {warning}")),
        Ok(None) => {}
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not discard the database of {key}: {e}")))),
    }
    Ok(true)
}

fn await_under_way(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    root: &Path,
    key: HoldKey,
    request: u64,
) -> Result<InitAnswer, WatchSyncError> {
    let attached = attach_to_explicit_build(shared, &mut state, &key, request);
    let detach = |state: &mut ServiceState| {
        if let Some(job) = &attached {
            detach_progress_request(state, job, request);
        }
    };
    let failure = match await_work_under_way(shared, state, &key) {
        UnderWayEnd::JobEnded { mut state, id, outcome } => {
            detach(&mut state);
            if !state.waiters.contains_key(&id) {
                state.builds.remove(&id);
            }
            outcome.err().map(|e| e.message().to_string())
        }
        UnderWayEnd::NothingQueued => {
            detach(&mut shared.lock());
            None
        }
        UnderWayEnd::Stopping => {
            detach(&mut shared.lock());
            return Err(WatchSyncError::Failed("the index builder is stopping".into()));
        }
    };
    if initialized(root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    Err(WatchSyncError::Failed(failure.unwrap_or_else(|| "the build under way ended with no index".into())))
}

fn attach_to_explicit_build(shared: &ServiceShared, state: &mut ServiceState, key: &HoldKey, request: u64) -> Option<String> {
    let id = queued_job(state, key)?;
    state.progress_requests.get_mut(&id)?.push(request);
    state.queue_places.remove(&id);
    send_queue_places(shared, queue_places_due(state));
    Some(id)
}

fn initialized(root: &Path, key: &HoldKey) -> bool {
    is_initialized_in(root, index_folder(key.folder.as_deref()).as_deref())
}
