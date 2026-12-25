use std::path::Path;

use super::await_job_until::await_job_until;
use super::await_work_under_way::await_work_under_way;
use super::under_way_end::UnderWayEnd;
use super::hold_key::HoldKey;
use super::hold_root::hold_root;
use super::nearest_source::nearest_source;
use super::queue_seed::queue_seed;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::{SeedOutcome, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::copy_in_applies;
use ::repo_state::git_worktree_root;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::sensitive_path::validate_project_path_with_home;
use ::store::location::is_initialized_in;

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

fn seed_with_sibling(shared: &ServiceShared, root: &Path, key: HoldKey, in_git: bool) -> SeedOutcome {
    if !in_git || !copy_in_applies(&shared.options.state_dir, &default_vcs(), root) {
        return SeedOutcome::NoSibling;
    }
    let Some((_, source)) = nearest_source(root, key.folder.as_deref()) else {
        return SeedOutcome::NoSibling;
    };
    seed_from(shared, shared.lock(), root, key, &source)
}

fn initialized(root: &Path, folder: Option<&str>) -> bool {
    is_initialized_in(root, index_folder(folder).as_deref())
}

fn seed_from<'a>(
    shared: &'a ServiceShared,
    mut state: StateGuard<'a>,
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

fn await_under_way(
    shared: &ServiceShared,
    state: StateGuard<'_>,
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
