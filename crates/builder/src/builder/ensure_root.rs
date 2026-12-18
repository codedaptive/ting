
use std::path::{Path, PathBuf};

use super::cold_build_root::cold_build_root;
use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::request_layer_build::request_layer_build;
use super::root_key::root_key;
use super::seed_or_build::seed_or_build;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::{project_layer_of, ProjectKind};
use crate::JobKind;
use crate::seed::is_abandoned_index;
use ::repo_state::git_worktree_root;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::sensitive_path::validate_project_path_with_home;
use ::store::location::database_path_in;

pub(super) fn ensure_root(shared: &ServiceShared, project_path: &str, folder: Option<&str>) -> EnsureOutcome {
    let path = canonical_path(Path::new(project_path));
    if !path.is_dir() {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    let data_folder = index_folder(folder);
    let has_index = |dir: &Path| database_path_in(dir, data_folder.as_deref()).is_file();
    let state_dir = &shared.options.state_dir;
    let root: PathBuf = path
        .ancestors()
        .find(|dir| has_index(dir) || project_layer_of(state_dir, dir).is_some())
        .unwrap_or(path.as_path())
        .to_path_buf();
    let indexed = has_index(&root).then(|| root.clone());
    let key = HoldKey::of(&root, folder);
    if project_layer_of(state_dir, &root).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
        return ensure_layer(shared, &root, key);
    }
    let folder = key.folder.clone();
    let folder = folder.as_deref();
    if indexed.is_some() && ::store::Store::needs_rebuild(&database_path_in(&root, data_folder.as_deref())) {
        return cold_build_root(shared, &root, key, false, false);
    }
    let abandoned = |root: &Path| is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    if (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1") {
        return match indexed {
            Some(root) if !abandoned(&root) => hold_indexed(shared, &root, key),
            _ => EnsureOutcome::NoIndex { worktree: None, unbuilt: None },
        };
    }
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    if indexed.is_none() {
        return ensure_unindexed(shared, &root, key);
    }
    if abandoned(&root) {
        return ensure_abandoned(shared, &path, &root, key);
    }
    hold_indexed(shared, &root, key)
}

fn ensure_layer(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    let dir = &shared.options.state_dir;
    let finished = super::layer_finished::layer_finished(dir, root, key.folder.as_deref());
    let mut state = shared.lock();
    let mut current = key.clone();
    while let Some(base) = state.base_requests.remove(&current) {
        current = base;
    }
    if finished && !state.layer_failures.contains_key(&key) {
        drop(state);
        return hold_indexed(shared, root, key);
    }
    let queued = state.queue.find_queued(|job| {
        super::opens_hold::opens_hold(job, &key)
            && !state.cancelled(&job.id)
            && (job.kind != JobKind::Open || state.holds.get(&key).is_some_and(|hold| !hold.closed))
    }).is_some();
    if !queued {
        let requested = request_layer_build(&mut state, &key);
        drop(state);
        if let Err(error) = requested {
            shared.log(&format!("could not queue the open of {}: {error}", key.root));
        }
    }
    shared.notify();
    EnsureOutcome::Building { root: key.root }
}

fn ensure_unindexed(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    if sensitive_root(shared, root) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    if is_rebuild_in_progress_in(root, key.folder.as_deref()) {
        return EnsureOutcome::Building { root: key.root };
    }
    seed_or_cold_build(shared, root, key, false)
}

fn ensure_abandoned(shared: &ServiceShared, path: &Path, root: &Path, key: HoldKey) -> EnsureOutcome {
    let own = git_worktree_root(&default_vcs(), path).is_some_and(|worktree| root_key(&worktree) == key.root);
    if !own || sensitive_root(shared, root) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    seed_or_cold_build(shared, root, key, true)
}

fn sensitive_root(shared: &ServiceShared, root: &Path) -> bool {
    validate_project_path_with_home(root, shared.options.home.as_deref()).is_some()
}

fn seed_or_cold_build(shared: &ServiceShared, root: &Path, key: HoldKey, replace_abandoned: bool) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    if let Some(outcome) = seed_or_build(shared, root, folder, replace_abandoned) {
        return outcome;
    }
    if !replace_abandoned && database_path_in(root, index_folder(folder).as_deref()).parent().is_some_and(Path::is_dir) {
        shared.lock().failed_builds.remove(&key);
    }
    cold_build_root(shared, root, key, replace_abandoned, false)
}
