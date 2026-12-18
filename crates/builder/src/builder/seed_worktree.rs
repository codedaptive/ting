//! `seed_worktree`: the `seedWorktree` request, an explicit seed of a worktree from its nearest indexed sibling
//! worktree. The fork at pin 4fdda779 has no such request: an `ensure` there seeds through `seedOrBuild`
//! (`worktree-lifecycle/seed.ts:1044-1107`).

use std::path::Path;
use std::sync::MutexGuard;

use super::await_job_until::await_job_until;
use super::await_work_under_way::await_work_under_way;
use super::under_way_end::UnderWayEnd;
use super::hold_key::HoldKey;
use super::hold_root::hold_root;
use super::nearest_source::nearest_source;
use super::queue_seed::queue_seed;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::{SeedOutcome, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::copy_in_applies;
use ::repo_state::git_worktree_root;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::sensitive_path::validate_project_path_with_home;
use ::store::location::is_initialized_in;

/// Seeds the folder `path` names from its nearest indexed sibling worktree and answers how that went, all of it in
/// the index folder `folder` (None: the default folder): the root's key, its lock files, its index and the sibling's
/// (SPEC rule 39).
/// The root is the git worktree `path` is in (canonical), or the path itself outside git; a path that is not a
/// folder (a file, or nothing) is `NoSibling`. A root the project-path check refuses (a sensitive system directory
/// such as `/`, or a sensitive tree in the service's home such as `.ssh`) is `Failed` with the refusal, before any
/// wait (`4fdda779 seed.ts:1050`). A root whose seed, cold build or abandoned-index discard is already under way here
/// (`building`) is waited for by `await_under_way`, the lock released meanwhile. When the wait ends, a root with an
/// index is `AlreadyIndexed`; a root with no index is `Failed` with the message of the seed or cold build queued for
/// it, or that it ended with no index; a stop of the service, or nothing queued after the work under way, is `Failed`
/// too.
/// Otherwise a root a rebuild holds is `Failed` with `REBUILD_IN_PROGRESS_MESSAGE`, whether or not it has an index
/// (the rebuild is checked before the index). A root with an index is `AlreadyIndexed` and its index kept as it is,
/// including one a killed build left with its schema: an `ensure` holds it and its catch-up finishes it (SPEC rule 56). A root
/// with no index outside git, refused the copy-in path, or with no sibling `nearest_source` picks is `NoSibling`.
/// Else the `Seed` job is queued (`queue_seed`, its error logged and `Failed`) and waited for with no deadline: done
/// is `Seeded`; failed is `AlreadyIndexed` when the root has an index anyway (another process indexed it, the seed's
/// `TargetTaken`), else `Failed` with the job's message.
///
/// The request is explicit, so `CCTING_NO_AUTO_SEED` is not read and a cold build is never queued. A seeded root
/// is then held (`hold_root`), as an `ensure`'s seed is, so its catch-up follows (spec rule 9); the answer is `Seeded`
/// whatever the hold makes of it. It runs no cold-build admission: it never cold-builds, and the
/// fork's seed half has none (`4fdda779 seed.ts:1044-1092`). No lock is held across the git calls. The fork at pin
/// 4fdda779 has no `seedWorktree` request.
pub(super) fn seed_worktree(shared: &ServiceShared, path: &Path, folder: Option<&str>) -> SeedOutcome {
    let path = canonical_path(path);
    if !path.is_dir() {
        return SeedOutcome::NoSibling;
    }
    let worktree = git_worktree_root(&default_vcs(), &path);
    let root = worktree.clone().unwrap_or(path);
    if let Some(message) = validate_project_path_with_home(&root, shared.options.home.as_deref()) {
        return SeedOutcome::Failed { message };
    }
    let key = HoldKey::of(&root, folder);
    let state = shared.lock();
    if state.building.contains(&key) {
        return await_under_way(shared, state, &root, key);
    }
    let folder = key.folder.as_deref();
    if is_rebuild_in_progress_in(&root, folder) {
        return SeedOutcome::Failed { message: REBUILD_IN_PROGRESS_MESSAGE.into() };
    }
    drop(state);
    if initialized(&root, folder) {
        return SeedOutcome::AlreadyIndexed { root: key.root };
    }
    seed_with_sibling(shared, &root, key, worktree.is_some())
}

/// The seed of `root`, which has no index: `NoSibling` outside git (`in_git` false), when the copy-in path is
/// refused, or with no sibling `nearest_source` picks; else the seed is queued and waited for by `seed_from`.
fn seed_with_sibling(shared: &ServiceShared, root: &Path, key: HoldKey, in_git: bool) -> SeedOutcome {
    if !in_git || !copy_in_applies(&shared.options.state_dir, root) {
        return SeedOutcome::NoSibling;
    }
    let Some((_, source)) = nearest_source(root, key.folder.as_deref()) else {
        return SeedOutcome::NoSibling;
    };
    seed_from(shared, shared.lock(), root, key, &source)
}

/// Whether `root` has an index in the index folder `folder` (`is_initialized_in`).
fn initialized(root: &Path, folder: Option<&str>) -> bool {
    is_initialized_in(root, index_folder(folder).as_deref())
}

/// Under `state`, queues the seed of `root` from `source` and waits for it (a seed that ended ok is then held with
/// `hold_root`), unless a seed or cold build of `root` was queued while the lock was released: then that one is
/// waited for instead.
fn seed_from<'a>(
    shared: &'a ServiceShared,
    mut state: MutexGuard<'a, ServiceState>,
    root: &Path,
    key: HoldKey,
    source: &Path,
) -> SeedOutcome {
    if state.building.contains(&key) {
        return await_under_way(shared, state, root, key);
    }
    let id = match queue_seed(shared, &mut state, &key, source) {
        Ok(id) => id,
        Err(message) => {
            drop(state);
            shared.log(&format!("could not queue the seed of {} from {}: {message}", key.root, source.display()));
            return SeedOutcome::Failed { message };
        }
    };
    let (state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
    drop(state);
    let folder = key.folder.as_deref();
    match outcome {
        Ok(_) => {
            hold_root(shared, root, folder);
            SeedOutcome::Seeded { root: key.root }
        }
        Err(_) if initialized(root, folder) => SeedOutcome::AlreadyIndexed { root: key.root },
        Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
    }
}

/// Waits, the lock released meanwhile, for the work under way on `key` (`await_work_under_way`) and answers by the job
/// queued for it. A job of `key` that was waited for to its end: `AlreadyIndexed` when `root` then has an index, else
/// `Failed` with the job's message (or that it ended with no index); `builds` is left as it is, for an explicit build's
/// own waiter. Once `key` is not building and nothing is queued: `AlreadyIndexed` when `root` has an index, else
/// `Failed` saying nothing was queued. A stop meanwhile is `Failed`.
fn await_under_way(
    shared: &ServiceShared,
    state: MutexGuard<'_, ServiceState>,
    root: &Path,
    key: HoldKey,
) -> SeedOutcome {
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    match await_work_under_way(shared, state, &key) {
        UnderWayEnd::JobEnded { mut state, id, outcome } => {
            state.take_build(&id);
            drop(state);
            match outcome {
                _ if initialized(root, folder) => SeedOutcome::AlreadyIndexed { root: key.root },
                Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
                Ok(_) => {
                    SeedOutcome::Failed { message: format!("the seed or build of {} ended with no index", key.root) }
                }
            }
        }
        UnderWayEnd::NothingQueued if initialized(root, folder) => SeedOutcome::AlreadyIndexed { root: key.root },
        UnderWayEnd::NothingQueued => SeedOutcome::Failed {
            message: format!("no seed or build of {} was queued after the work under way", key.root),
        },
        UnderWayEnd::Stopping => SeedOutcome::Failed { message: "the index builder is stopping".into() },
    }
}
