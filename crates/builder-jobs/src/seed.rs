use builder_holds::{HoldKey, ServiceShared};
use builder_queue::QueuedJob;
use builder_registry::{register_project_with, RegisterOptions};
use builder_seed::{discard_replaced_index, seed_from_sibling, SeedError, SeedMethod, SeedResult};
use vcs_worktree::common_dir;
use shared_git::default_vcs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use store_handle::Store;
use watch_sync_errors::WatchSyncError;

/// Seeds the job's root (the target) from the first of its `also_roots` (the source) with `seed_from_sibling`, both
/// in the job's index folder, then registers the target as seeded (a replaced index dropped in that folder), with its git common dir and the seed's nonce, in the project registry
/// under the service's state dir. Runs on the job runner only: `seed_from_sibling` relies on the runner being the
/// one thread of the builder that takes `writer.pid`.
///
/// The source's open store is passed only when this builder holds the source as its owner and the hold is not
/// being released: then this process has the source's `writer.pid`, which the seed could not take itself, and the
/// release of that hold waits for this job (`release_root`), so the store stays open for the whole copy. Otherwise the seed fences the source on its own.
///
/// Refuses before copying when the job names no source. Every
/// failure (a refusal, the seed's error, the registration's) is logged once, as "Could not seed {target} from
/// {source}: {message}" (with no source, the target and the message only), except a target that already has an
/// index (`SeedError::TargetTaken`), which the fork's caller does not log either (seed.ts:1080). That caller also
/// stays silent when the worktree has an index by the time the copy fails; this job logs that case. The job's
/// waiter logs nothing.
/// A failed seed is not remembered as a failed build. Whatever the outcome, the target stops counting as building.
pub(crate) fn seed_job(shared: &ServiceShared, job: &QueuedJob) -> Result<(), WatchSyncError> {
    let folder = job.folder.as_deref();
    seed_job_with(
        shared,
        job,
        |source, target, store| seed_from_sibling(target, source, store, folder),
        |target, options| {
            let discard = |root: &std::path::Path| discard_replaced_index(root, folder);
            register_project_with(&shared.options.state_dir, target, options, &discard).map(|_| ())
        },
        |target| common_dir(&default_vcs(), target),
    )
}

/// Runs the `seed` job as `seed_job` describes and returns its outcome; then the target (its root and the job's
/// folder) leaves `building` and the change is announced. `seed_job` passes the real seed, registration and common-dir lookup; tests pass fakes.
pub(crate) fn seed_job_with<S, R, C>(
    shared: &ServiceShared,
    job: &QueuedJob,
    seed: S,
    register: R,
    common_dir: C,
) -> Result<(), WatchSyncError>
where
    S: FnOnce(&Path, &Path, Option<&Store>) -> Result<SeedResult, SeedError>,
    R: FnOnce(&Path, &RegisterOptions) -> std::io::Result<()>,
    C: FnOnce(&Path) -> Option<PathBuf>,
{
    let outcome = seed_and_register(shared, job, seed, register, common_dir);
    shared.lock().building.remove(&HoldKey::of(Path::new(&job.root), job.folder.as_deref()));
    shared.notify();
    outcome
}

fn seed_and_register<S, R, C>(
    shared: &ServiceShared,
    job: &QueuedJob,
    seed: S,
    register: R,
    common_dir: C,
) -> Result<(), WatchSyncError>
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
    let seeded = seed(Path::new(source), target, store.as_deref()).map_err(|e| match e {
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
    Ok(())
}

/// Logs "Could not seed {what}: {message}" and gives the job's `Failed`.
fn failed(shared: &ServiceShared, what: &str, message: String) -> WatchSyncError {
    shared.log(&format!("Could not seed {what}: {message}"));
    WatchSyncError::Failed(message)
}

/// Under the service lock: the source's store when this builder owns an open hold of it (`source`: its root in the
/// job's folder).
fn source_store(shared: &ServiceShared, source: &HoldKey) -> Option<Arc<Store>> {
    shared.lock().holds.get(source).filter(|hold| hold.owner && !hold.closed).and_then(|hold| hold.store.clone())
}
