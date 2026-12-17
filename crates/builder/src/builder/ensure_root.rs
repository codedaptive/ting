
use std::path::{Path, PathBuf};

use super::cold_build_root::cold_build_root;
use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::root_key::root_key;
use super::seed_or_build::seed_or_build;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::project_layer_of;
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
        if sensitive_root(shared, &root) {
            return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
        }
        if is_rebuild_in_progress_in(&root, folder) {
            return EnsureOutcome::Building { root: key.root };
        }
        return seed_or_cold_build(shared, &root, key, false);
    }
    if abandoned(&root) {
        return ensure_abandoned(shared, &path, &root, key);
    }
    hold_indexed(shared, &root, key)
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
    seed_or_build(shared, root, key.folder.as_deref(), replace_abandoned)
        .unwrap_or_else(|| cold_build_root(shared, root, key, replace_abandoned, false))
}
