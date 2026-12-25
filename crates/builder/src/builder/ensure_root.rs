
use std::path::Path;

use super::cold_build_root::cold_build_root;
use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::nearest_root::nearest_root;
use super::queue_layer_build::queue_layer_build;
use super::root_key::root_key;
use super::seed_or_build::seed_or_build;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::{own_layer_folder, project_layer_of, ProjectKind};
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
    let state_dir = &shared.options.state_dir;
    let root = nearest_root(state_dir, &path, folder);
    let key = HoldKey::of(&root, folder);
    if own_layer_folder(&default_vcs(), &root) {
        if shared.lock().building.contains(&key) {
            return EnsureOutcome::Building { root: key.root };
        }
        return ensure_layer(shared, &root, key);
    }
    if project_layer_of(state_dir, &root).is_some_and(|layer| layer.kind == ProjectKind::Overlay) {
        return ensure_layer(shared, &root, key);
    }
    ensure_plain(shared, &path, &root, key)
}

fn ensure_plain(shared: &ServiceShared, path: &Path, root: &Path, key: HoldKey) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    let db = database_path_in(root, index_folder(folder).as_deref());
    let indexed = db.is_file();
    if indexed && ::store::Store::needs_rebuild(&db) {
        return cold_build_root(shared, root, key, false, false);
    }
    let abandoned = |root: &Path| is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    if (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1") {
        return if indexed && !abandoned(root) {
            hold_indexed(shared, root, key)
        } else {
            EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
        };
    }
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    if !indexed {
        return ensure_unindexed(shared, root, key);
    }
    if abandoned(root) {
        return ensure_abandoned(shared, path, root, key);
    }
    hold_indexed(shared, root, key)
}

fn ensure_layer(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    if !queue_layer_build(shared, root, &key) {
        return hold_indexed(shared, root, key);
    }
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
