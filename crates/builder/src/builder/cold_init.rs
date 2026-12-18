use std::path::Path;
use std::time::Instant;

use super::await_explicit_build::await_explicit_build;
use super::copied_answer::copied_answer;
use super::explicit_build::ExplicitBuild;
use super::hold_key::HoldKey;
use super::ready_root::ready_root;
use super::service_shared::ServiceShared;
use super::take_writer_in::take_writer_in;
use super::InitAnswer;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

pub(super) fn cold_init(shared: &ServiceShared, root: &Path, key: HoldKey, request: u64) -> Result<InitAnswer, WatchSyncError> {
    let started = Instant::now();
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
    match await_explicit_build(shared, root, key.clone(), false, false, request)? {
        ExplicitBuild::Built(result) => Ok(InitAnswer::Built { build: (&result).into(), schemaless_rebuilt }),
        ExplicitBuild::AlreadyInitialized => Ok(InitAnswer::AlreadyInitialized { root: key.root }),
        ExplicitBuild::Seeded => copied_answer(shared, root, &key, started),
    }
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
