use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::end_job_clock::end_job_clock;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::registry::RegisterOptions;
use crate::seed::{SeedError, SeedMethod, SeedResult};
use crate::QueuedJob;
use ::store::Store;
use ::watch_sync::WatchSyncError;

pub(super) fn seed_and_register<S, R, C>(
    shared: &ServiceShared,
    job: &QueuedJob,
    seed: S,
    register: R,
    common_dir: C,
) -> Result<bool, WatchSyncError>
where
    S: FnOnce(&Path, &Path, Option<&Store>) -> Result<SeedResult, SeedError>,
    R: FnOnce(&Path, &RegisterOptions) -> std::io::Result<()>,
    C: FnOnce(&Path) -> Option<PathBuf>,
{
    let Some(source) = job.also_roots.first() else {
        return Err(failed(shared, &job.root, "a seed job names no source".into()));
    };
    let target = Path::new(&job.root);
    let failed_from = |message: String| failed(shared, &format!("{} from {source}", job.root), message);
    let store = source_store(shared, &HoldKey::of(Path::new(source), job.folder.as_deref()));
    let seeded = seed(Path::new(source), target, store.as_deref());
    if end_job_clock(&mut shared.lock(), &job.id, false) {
        return Ok(false);
    }
    let seeded = seeded.map_err(|e| match e {
        SeedError::TargetTaken(_) => WatchSyncError::Failed(e.to_string()),
        e => failed_from(e.to_string()),
    })?;
    let options = RegisterOptions {
        seeded: true,
        common_dir: common_dir(target).map(|dir| dir.to_string_lossy().into_owned()),
        seed_nonce: Some(seeded.nonce),
        ..RegisterOptions::default()
    };
    register(target, &options)
        .map_err(|e| failed_from(format!("registering the seeded index of {}: {e}", job.root)))?;
    let method = match seeded.method {
        SeedMethod::Clone => "clone",
        SeedMethod::Copy => "copy",
    };
    shared.log(&format!("Seeded the index of {} from {source} ({method}).", job.root));
    Ok(true)
}

fn failed(shared: &ServiceShared, what: &str, message: String) -> WatchSyncError {
    shared.log(&format!("Could not seed {what}: {message}"));
    WatchSyncError::Failed(message)
}

fn source_store(shared: &ServiceShared, source: &HoldKey) -> Option<Arc<Store>> {
    shared
        .lock()
        .holds
        .get(source)
        .filter(|hold| hold.owner && !hold.closed)
        .and_then(|hold| hold.store.clone())
}
