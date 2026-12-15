use crate::discard::{discard_abandoned_root, refused_discard_outcome};
use builder_admission::{admit_cold_build, ColdBuildRefusal};
use builder_folder::is_rebuild_in_progress_in;
use builder_holds::{HoldKey, ServiceShared, ServiceState};
use builder_protocol::{EnsureOutcome, UnbuiltDirectory};
use builder_queue::JobKind;
use vcs_worktree::working_copy_root;
use shared_git::default_vcs;
use std::path::Path;
use std::sync::MutexGuard;

/// Queues the cold build of `root`'s index in `key`'s folder (its key `key`; every lock file and index below is that
/// folder's) and answers `building`, after the fork's checks in their order
/// (`plain` when `root` is in no git worktree). A root whose cold build failed in this builder answers `none` and is
/// not built again, by the shape of `refused` with no refusal: a worktree's before the admission (`4fdda779
/// seed.ts:1097`, `1060`), a plain root's after it (`1025-1029`). The admission (`admit_cold_build` with the service's
/// home: the root's key still resolving to itself, no git for a `plain` root, not the filesystem root, the home
/// directory or a parent of it, an existing directory that is not sensitive) refuses with nothing written or queued
/// (`refused`, with the refusal: a bare `none` for a plain root now inside git). Then a root a rebuild holds
/// (`is_rebuild_in_progress_in`: another live process's `rebuild.pid`) answers `building` with nothing queued. With
/// `replace_abandoned` (`root` holds its own abandoned index), the index is discarded only now, right before the build
/// that replaces it (`discard_abandoned_root`), and the build is queued under the lock the discard answers; a refused
/// discard answers `refused_discard_outcome`. With `held`, the caller already holds `key` in `building` (the marker
/// is the caller's): the build is queued even though `key` is in `building`, and the cold-build job removes it at its
/// end; where nothing is queued (a rebuild holds the root, or the answer is `none`) the caller's marker stays its
/// own. The job runs the admission again when it starts (`cold_build_job`).
pub(crate) fn cold_build_root(
    shared: &ServiceShared,
    root: &Path,
    key: HoldKey,
    replace_abandoned: bool,
    held: bool,
) -> EnsureOutcome {
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    let vcs = default_vcs();
    let plain = working_copy_root(&vcs, root).is_none();
    let failed = || shared.lock().failed_builds.contains(&key);
    if !plain && failed() {
        return refused(key, None, replace_abandoned, plain);
    }
    if let Err(refusal) = admit_cold_build(&vcs, root, plain, shared.options.home.as_deref()) {
        return refused(key, Some(refusal), replace_abandoned, plain);
    }
    if plain && failed() {
        return refused(key, None, replace_abandoned, plain);
    }
    let state = shared.lock();
    if is_rebuild_in_progress_in(root, folder) {
        return EnsureOutcome::Building { root: key.root };
    }
    if !replace_abandoned {
        return queue_cold_build(shared, state, key, plain, held);
    }
    // The discard reads lock files and opens the database: no lock is held across it.
    drop(state);
    match discard_abandoned_root(shared, root, folder) {
        Some(state) => queue_cold_build(shared, state, key, plain, held),
        None => refused_discard_outcome(shared, root, key),
    }
}

/// The answer when the root of `key` is not built: its build failed (`refusal` none) or the admission refused it. With
/// an abandoned index, which is kept, `none` with no not-indexed guidance (`4fdda779 seed.ts:1060`), as is a plain
/// root refused for being inside git now (`ColdBuildRefusal::git`, seed.ts:1027: it is the worktree rule's to
/// build); else a root in a git worktree (not `plain`) answers `none` naming it (the not-indexed guidance), and a
/// plain directory `none` with the root and why it was refused, if it was.
fn refused(key: HoldKey, refusal: Option<ColdBuildRefusal>, replace_abandoned: bool, plain: bool) -> EnsureOutcome {
    let key = key.root;
    if replace_abandoned || refusal.as_ref().is_some_and(|refusal| refusal.git) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    if !plain {
        return EnsureOutcome::NoIndex { worktree: Some(key), unbuilt: None };
    }
    EnsureOutcome::NoIndex {
        worktree: None,
        unbuilt: Some(UnbuiltDirectory { root: key, unsafe_reason: refusal.map(|refusal| refusal.reason) }),
    }
}

/// Under `state`, queues the cold build of `key`, unless its seed or cold build was queued while the lock was
/// released (`building`; not checked when the caller `held` the marker); a `plain` one is also noted in
/// `plain_cold_builds` for the job's admission. A queue error is logged and answers `none`.
fn queue_cold_build(
    shared: &ServiceShared,
    mut state: MutexGuard<'_, ServiceState>,
    key: HoldKey,
    plain: bool,
    held: bool,
) -> EnsureOutcome {
    if !held && state.building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    match state.queue.enqueue(JobKind::ColdBuild, &key.root, key.folder.as_deref(), &[]) {
        Ok(_) => {
            if plain {
                state.plain_cold_builds.insert(key.clone());
            }
            state.building.insert(key.clone());
            shared.notify();
            EnsureOutcome::Building { root: key.root }
        }
        Err(e) => {
            drop(state);
            shared.log(&format!("could not queue the cold build of {}: {e}", key.root));
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        }
    }
}
